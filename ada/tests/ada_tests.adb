with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Combustion;
with Ricemath_Combustion.Single;
with Ricemath_Combustion.Double;

procedure Ada_Tests is
   use AUnit.Assertions;
   use Ricemath_Combustion;
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   procedure Version_Matches_Cargo (Test : in out Fixture);
   procedure Error_Text_Matches_Rust (Test : in out Fixture);
   procedure Constants_Match_Rust (Test : in out Fixture);

   procedure Version_Matches_Cargo (Test : in out Fixture) is
      pragma Unreferenced (Test);
      File : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then the values match.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version must equal Cargo.toml");
   end Version_Matches_Cargo;

   procedure Error_Text_Matches_Rust (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      --  Given each Error, when formatted, then it has the Rust Display text.
      Assert (Message ((Invalid_Input, 1, 1, "t", "x")) =
                "invalid input t: x", "InvalidInput");
      Assert (Message ((Out_Of_Range, 1, 0, "t", "")) =
                "t is outside the temperature range of the species data",
              "OutOfRange");
      Assert (Message ((No_Solution, 0, 1, "", "r")) =
                "no solution: r", "NoSolution");
      Assert (Message ((No_Convergence, 0, 0, "", "", 3)) =
                "no convergence after 3 iterations", "NoConvergence");
      Assert (Message ((No_Convergence, 0, 0, "", "", 0)) =
                "no convergence after 0 iterations", "zero iterations");
      Assert (Message ((No_Convergence, 0, 0, "", "", Iteration_Count'Last)) =
                "no convergence after 4294967295 iterations", "u32 limit");
      Assert (Message ((Singular, 0, 0, "", "")) =
                "the linear system is singular", "Singular");
      Assert (Message ((Success, 0, 0, "", "")) = "", "success");
      Assert (Message ((Invalid_Input, 0, 0, "", "")) =
                "invalid input : ", "empty fields");
   end Error_Text_Matches_Rust;

   procedure Constants_Match_Rust (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package S renames Ricemath_Combustion.Single;
      package D renames Ricemath_Combustion.Double;
      C64 : constant Long_Float := 8.314_462_618_153_24;
   begin
      --  Given both instances, when constants are read, then Rust values match.
      Assert (S.Gas_Constant = Float (C64), "f32 gas constant");
      Assert (D.Gas_Constant = C64, "f64 gas constant");
      Assert (S.Zero = 0.0 and S.One = 1.0 and S.Two = 2.0
              and S.Half = 0.5, "f32 exact constants");
      Assert (D.Zero = 0.0 and D.One = 1.0 and D.Two = 2.0
              and D.Half = 0.5, "f64 exact constants");
      Assert (S.Epsilon = 2.0 ** (-23) and S.Mantissa_Digits = 24,
              "f32 epsilon and precision");
      Assert (D.Epsilon = 2.0 ** (-52) and D.Mantissa_Digits = 53,
              "f64 epsilon and precision");
      Assert (S.Max = Float'Last and D.Max = Long_Float'Last, "max");
      Assert (S.Min_Positive = 2.0 ** (-126), "f32 min normal");
      Assert (D.Min_Positive = 2.0 ** (-1022), "f64 min normal");
      Assert (S.Is_Nan (S.NaN) and D.Is_Nan (D.NaN), "quiet NaN");
   end Constants_Match_Rust;

   package Caller is new AUnit.Test_Caller (Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Version", Version_Matches_Cargo'Access));
      Result.Add_Test (Caller.Create ("Errors", Error_Text_Matches_Rust'Access));
      Result.Add_Test (Caller.Create ("Constants", Constants_Match_Rust'Access));
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Ada_Tests;

with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Combustion;

procedure Ada_Tests is
   use AUnit.Assertions;
   use type AUnit.Status;
   use Ricemath_Combustion;
   package Fixtures is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

      procedure Version_Matches_Cargo (Test : in out Fixture);
      procedure Error_Text_Matches_Rust (Test : in out Fixture);
      procedure Constants_Match_Rust (Test : in out Fixture);

   end Fixtures;

   package body Fixtures is
      procedure Version_Matches_Cargo (Test : in out Fixture) is
         pragma Unreferenced (Test);
         File  : Ada.Text_IO.File_Type;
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
         T : constant Text := new String'("t");
         X : constant Text := new String'("x");
         R : constant Text := new String'("r");
         E : constant Text := Empty_Text'Access;
      begin
         --  Given each Error, when formatted, then the Rust text matches.
         Assert
           (Message ((Invalid_Input, T, X)) = "invalid input t: x",
            "InvalidInput");
         Assert
           (Message ((Out_Of_Range, T, E))
            = "t is outside the temperature range of the species data",
            "OutOfRange");
         Assert
           (Message ((No_Solution, E, R)) = "no solution: r", "NoSolution");
         Assert
           (Message ((No_Convergence, E, E, 3))
            = "no convergence after 3 iterations",
            "NoConvergence");
         Assert
           (Message ((No_Convergence, E, E, 0))
            = "no convergence after 0 iterations",
            "zero iterations");
         Assert
           (Message ((No_Convergence, E, E, Iteration_Count'Last))
            = "no convergence after 4294967295 iterations",
            "u32 limit");
         Assert
           (Message ((Singular, E, E)) = "the linear system is singular",
            "Singular");
         Assert (Message ((Success, E, E)) = "", "success");
         Assert
           (Message ((Invalid_Input, E, E)) = "invalid input : ",
            "empty fields");
      end Error_Text_Matches_Rust;

      generic
         type Real is digits <>;
         with package N is new Numerics (Real);
      procedure Check_Constants;

      procedure Check_Constants is
         function Equal (Left, Right : Real) return Boolean
         is (Left = Right);
         C64 : constant Long_Float := 8.314_462_618_153_24;
      begin
         Assert (Equal (N.Gas_Constant, Real (C64)), "gas constant");
         Assert
           (Equal (N.Zero, 0.0)
            and Equal (N.One, 1.0)
            and Equal (N.Two, 2.0)
            and Equal (N.Half, 0.5),
            "exact constants");
         Assert
           (Equal (N.Epsilon, 2.0**(1 - Real'Machine_Mantissa)), "epsilon");
         Assert (N.Mantissa_Digits = Real'Machine_Mantissa, "precision");
         Assert (Equal (N.Max, Real'Last), "max");
         Assert
           (Equal (N.Min_Positive, 2.0**(Real'Machine_Emin - 1)),
            "min normal");
         Assert (N.Is_Nan (N.NaN), "quiet NaN");
      end Check_Constants;

      procedure Constants_Match_Rust (Test : in out Fixture) is
         pragma Unreferenced (Test);
         procedure Check_Single is new Check_Constants (Float, Single);
         procedure Check_Double is new Check_Constants (Long_Float, Double);
      begin
         --  Given both types, when constants are read, then Rust values match.
         Check_Single;
         Check_Double;
      end Constants_Match_Rust;

   end Fixtures;
   use Fixtures;
   package Caller is new AUnit.Test_Caller (Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Version", Version_Matches_Cargo'Access));
      Result.Add_Test
        (Caller.Create ("Errors", Error_Text_Matches_Rust'Access));
      Result.Add_Test
        (Caller.Create ("Constants", Constants_Match_Rust'Access));
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Ada_Tests;

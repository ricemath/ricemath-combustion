with Solver_Tests;
with Falloff_Tests;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixture_Support;
with Ricemath_Combustion_Floats;
with Interfaces;
with Ada.Text_IO;
with Ada.Command_Line;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ricemath_Combustion;

package body Combustion_Tests is
   use AUnit.Assertions;
   use Ricemath_Combustion;
   use type Interfaces.Unsigned_32;
   procedure Version_Matches_Cargo (Item : in out Fixture) is
      pragma Unreferenced (Item);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version must equal Cargo.toml");
   end Version_Matches_Cargo;

   procedure Error_Texts (Item : in out Fixture) is
      pragma Unreferenced (Item);
      Invalid : constant Status := (Invalid_Input, 1, 1, "t", "x");
      Outside : constant Status := (Out_Of_Range, 1, 0, "t", "");
      Missing : constant Status := (No_Solution, 0, 1, "", "r");
   begin
      Assert (Error_Text (Invalid) = "invalid input t: x", "invalid input");
      Assert
        (Error_Text (Outside)
         = "t is outside the temperature range of the species data",
         "range");
      Assert (Error_Text (Missing) = "no solution: r", "no solution");
      Assert
        (Error_Text ((No_Convergence, 0, 0, "", "", 3))
         = "no convergence after 3 iterations",
         "convergence");
      Assert
        (Error_Text ((No_Convergence, 0, 0, "", "", 0))
         = "no convergence after 0 iterations",
         "zero iterations");
      Assert
        (Error_Text
           ((No_Convergence, 0, 0, "", "", Interfaces.Unsigned_32'Last))
         = "no convergence after 4294967295 iterations",
         "maximum iterations");
      Assert
        (Error_Text ((Singular, 0, 0, "", ""))
         = "the linear system is singular",
         "singular");
      Assert (Error_Text ((Success, 0, 0, "", "")) = "", "success");
      Assert
        (Error_Text ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
         "empty input fields");
   end Error_Texts;

   procedure Numeric_Types (Item : in out Fixture) is
      pragma Unreferenced (Item);
      function Equal (Left, Right : Float) return Boolean
      is (Left = Right);
      function Equal (Left, Right : Long_Float) return Boolean
      is (Left = Right);
      C64 : constant Long_Float := 8.31446261815324;
      package S renames Ricemath_Combustion.Single;
      package D renames Ricemath_Combustion.Double;
      ES  : constant S.Equilibrium := (300.0, 2.0, 4);
      ED  : constant D.Equilibrium := (300.0, 2.0, 4);
      RS  : constant S.Rocket := (others => 1.0);
      RD  : constant D.Rocket := (others => 1.0);
   begin
      Assert (Equal (S.Gas_Constant, Float (C64)), "Float gas constant");
      Assert (Equal (D.Gas_Constant, C64), "Long_Float gas constant");
      Assert
        (ES.T = 300.0 and ES.N_Total = 2.0 and ES.Iterations = 4,
         "Float equilibrium fields");
      Assert
        (ED.T = 300.0 and ED.N_Total = 2.0 and ED.Iterations = 4,
         "Long_Float equilibrium fields");
      Assert (RS.Isp_Vacuum = 1.0 and RD.Isp_Vacuum = 1.0, "rocket fields");
   end Numeric_Types;

   use Fixture_Support;
   procedure Fixture_Reader (Item : in out Fixture);
   procedure Fixture_Reader (Item : in out Fixture) is
      pragma Unreferenced (Item);
      procedure Check (Name : String; Expected : Natural);
      procedure Check (Name : String; Expected : Natural) is
         Table : constant Fixture_Table := Read ("tests/fixtures/" & Name);
      begin
         Assert (Natural (Table.Rows.Length) = Expected, Name);
      end Check;
      Bad : Fixture_Table;
   begin
      Check ("cases.tsv", 1258);
      Check ("cases_f32.tsv", 1245);
      Check ("species.tsv", 10);
      Assert (Split ("a" & ASCII.HT).Last_Element = "", "empty field");
      Add_Line (Bad, "# comment", "bad", 1);
      Add_Line (Bad, "a" & ASCII.HT & "b", "bad", 2);
      begin
         Add_Line (Bad, "wrong", "bad", 3);
         Assert (False, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "bad: 3:")
               > 0,
               "bad row must name line");
      end;
   end Fixture_Reader;

   procedure Float_Helpers (Item : in out Fixture);
   procedure Float_Helpers (Item : in out Fixture) is
      pragma Unreferenced (Item);
      generic
         type Real is digits <>;
      procedure Check;
      procedure Check is
         package N is new Ricemath_Combustion_Floats (Real);
         Tiny : constant Real := 2.0**(-60);
         --  These are the values checked by Go floatPart2, in the same order.
         Got  : constant array (Positive range <>) of Real :=
           [N.Absolute (-2.5),
            N.Sqrt (9.0),
            N.Cbrt (-8.0),
            N.Powf (2.0, 10.0),
            N.Exp (0.0),
            N.Exp_M1 (0.0),
            N.Ln (1.0),
            N.Ln_1p (0.0),
            N.From_F64 (0.1)];
         Want : constant array (Got'Range) of Real :=
           [2.5, 3.0, -2.0, 1024.0, 1.0, 0.0, 0.0, 0.0, 0.1];
      begin
         for I in Got'Range loop
            Assert
              (abs (Got (I) - Want (I)) <= 8.0 * N.Epsilon,
               "Go helper value" & I'Image);
         end loop;
         Assert (N.Exp_M1 (Tiny) = Tiny and N.Ln_1p (Tiny) = Tiny, "tiny");
         Assert (N.Is_Nan (N.Nan) and not N.Is_Finite (N.Infinity), "flags");
         Assert (N.To_F64 (N.From_F64 (0.5)) = 0.5, "conversion");
         Assert
           (N.Is_Nan (N.Sqrt (-1.0)) and N.Is_Nan (N.Ln (-1.0)), "domain");
         Assert
           (N.Ln (0.0) = -N.Infinity and N.Ln_1p (-1.0) = -N.Infinity,
            "poles");
         Assert
           (N.Is_Nan (N.Ln_1p (-2.0)) and N.Is_Nan (N.Powf (-2.0, 0.5)),
            "domain");
         Assert
           (N.Powf (-2.0, 3.0) = -8.0 and N.Powf (-2.0, 2.0) = 4.0,
            "integer power");
      end Check;
      procedure Single is new Check (Float);
      procedure Double is new Check (Long_Float);
      package N is new Ricemath_Combustion_Floats (Long_Float);
   begin
      Single;
      Double;
      Assert
        (N.Is_Nan (Number ("nan"))
         and Number ("inf") = N.Infinity
         and Number ("-inf") = -N.Infinity,
         "special inputs");
   end Float_Helpers;

   procedure Replay_Table (Name : String; Bits : Positive);
   procedure Replay_Table (Name : String; Bits : Positive) is
      Table : constant Fixture_Table := Read ("tests/fixtures/" & Name);
      Wrong : Boolean := False;
      function Evaluate (Row : Fields) return Observation;
      function Evaluate (Row : Fields) return Observation is
         Want  : constant String := Field (Table, Row, "error");
         Value : constant Long_Float :=
           (if Wrong
            then 1.0E30
            elsif Want = "-"
            then Number (Field (Table, Row, "o"))
            else 0.0);
      begin
         return
           ((if Wrong then 1 else Want'Length),
            Value,
            (if Wrong then "-" else Want));
      end Evaluate;
   begin
      Fixture_Support.Replay (Table, "solve_dense", Bits, Evaluate'Access);
      Wrong := True;
      for Function_Name of Fields'(Split ("solve_dense,absent", ',')) loop
         begin
            Fixture_Support.Replay
              (Table, Function_Name, Bits, Evaluate'Access);
            Assert (False, "replay accepted wrong result or missing rows");
         exception
            when Fixture_Error =>
               null;
         end;
      end loop;
   end Replay_Table;

   procedure Fixture_Replay (Item : in out Fixture);
   procedure Fixture_Replay (Item : in out Fixture) is
      pragma Unreferenced (Item);
   begin
      Replay_Table ("cases.tsv", 53);
      Replay_Table ("cases_f32.tsv", 24);
   end Fixture_Replay;

   procedure Solvers (Item : in out Fixture);
   procedure Solvers (Item : in out Fixture) is
      pragma Unreferenced (Item);
   begin
      Solver_Tests.Run;
   end Solvers;

   procedure Falloff (Item : in out Fixture);
   procedure Falloff (Item : in out Fixture) is
      pragma Unreferenced (Item);
   begin
      Falloff_Tests.Run;
   end Falloff;

   package Caller is new AUnit.Test_Caller (Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Version_Matches_Cargo'Access));
      Result.Add_Test (Caller.Create ("Rust error texts", Error_Texts'Access));
      Result.Add_Test
        (Caller.Create ("both real types", Numeric_Types'Access));
      Result.Add_Test
        (Caller.Create ("fixture reader", Fixture_Reader'Access));
      Result.Add_Test (Caller.Create ("float helpers", Float_Helpers'Access));
      Result.Add_Test
        (Caller.Create ("tolerance replay", Fixture_Replay'Access));
      Result.Add_Test (Caller.Create ("Ada solvers", Solvers'Access));
      Result.Add_Test (Caller.Create ("Ada falloff", Falloff'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Combustion_Tests;

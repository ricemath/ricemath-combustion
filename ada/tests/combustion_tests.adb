with Interfaces;
with Ada.Text_IO;
with Ada.Command_Line;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Combustion;

procedure Combustion_Tests is
   package Cases is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches_Cargo (Item : in out Fixture);
      procedure Error_Texts (Item : in out Fixture);
      procedure Numeric_Types (Item : in out Fixture);
   end Cases;
   package body Cases is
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

   end Cases;
   use Cases;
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

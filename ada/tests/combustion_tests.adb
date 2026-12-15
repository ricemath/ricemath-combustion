with Interfaces;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Combustion;
with Ricemath_Combustion.Single;
with Ricemath_Combustion.Double;

package body Combustion_Tests is
   use AUnit.Assertions;
   use Ricemath_Combustion;
   use type Interfaces.Unsigned_32;

   procedure Version_Matches_Cargo
     (Item : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Error_Texts (Item : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Numeric_Types (Item : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Version_Matches_Cargo
     (Item : in out AUnit.Test_Cases.Test_Case'Class)
   is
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

   procedure Error_Texts (Item : in out AUnit.Test_Cases.Test_Case'Class) is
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

   procedure Numeric_Types (Item : in out AUnit.Test_Cases.Test_Case'Class) is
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

   overriding
   function Name (Item : Test) return AUnit.Message_String is
      pragma Unreferenced (Item);
   begin
      return AUnit.Format ("Ada crate errors and public types");
   end Name;

   overriding
   procedure Register_Tests (Item : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (Item, Version_Matches_Cargo'Access, "version");
      Register_Routine (Item, Error_Texts'Access, "Rust error texts");
      Register_Routine (Item, Numeric_Types'Access, "both real types");
   end Register_Tests;
end Combustion_Tests;

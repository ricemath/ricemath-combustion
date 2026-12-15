with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion_Floats;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   procedure Reader (Item : in out Fixture) is
      pragma Unreferenced (Item);
      procedure Check (Name : String; Expected : Natural);
      procedure Check (Name : String; Expected : Natural) is
         Table : constant Fixture_Table := Read ("tests/fixtures/" & Name);
      begin
         Assert (Natural (Table.Rows.Length) = Expected, Name);
      end Check;
      Failed : Boolean := False;
   begin
      Check ("cases.tsv", 1258);
      Check ("cases_f32.tsv", 1245);
      Check ("species.tsv", 10);
      Assert (Split ("a" & ASCII.HT & "").Last_Element = "", "empty field");
      begin
         declare
            Bad : constant Fixture_Table :=
              Parse ("a" & ASCII.HT & "b" & ASCII.LF & "wrong");
         begin
            Assert (Bad.Rows.Is_Empty, "bad row accepted");
         end;
      exception
         when E : Fixture_Error =>
            Failed :=
              Ada.Strings.Fixed.Index
                (Ada.Exceptions.Exception_Message (E), ":2:")
              > 0;
      end;
      Assert (Failed, "bad row must name line 2");
   end Reader;

   procedure Helpers (Item : in out Fixture) is
      pragma Unreferenced (Item);
      generic
         type Real is digits <>;
      procedure Check;
      procedure Check is
         package N is new Ricemath_Combustion_Floats (Real);
         Tiny : constant Real := 2.0**(-60);
      begin
         Assert (N.Exp_M1 (Tiny) = Tiny, "tiny expm1");
         Assert (N.Ln_1p (Tiny) = Tiny, "tiny log1p");
         Assert (N.Sqrt (9.0) = 3.0, "sqrt");
         Assert (abs (N.Cbrt (-8.0) + 2.0) <= 8.0 * N.Epsilon, "cbrt");
         Assert (N.Powf (2.0, 10.0) = 1024.0, "pow");
         Assert (N.Exp (0.0) = 1.0 and N.Exp_M1 (0.0) = 0.0, "exp");
         Assert (N.Ln (1.0) = 0.0 and N.Ln_1p (0.0) = 0.0, "log");
         Assert (N.Absolute (-2.5) = 2.5, "abs");
         Assert (N.Is_Nan (N.Nan) and not N.Is_Finite (N.Infinity), "flags");
         Assert (N.From_F64 (0.1) = 0.1, "conversion");
      end Check;
      procedure Single is new Check (Float);
      procedure Double is new Check (Long_Float);
   begin
      Single;
      Double;
   end Helpers;

   procedure Replay (Item : in out Fixture) is
      pragma Unreferenced (Item);
      Table : constant Fixture_Table := Read ("tests/fixtures/cases.tsv");
      Row   : constant Fields := Table.Rows.First_Element;
   begin
      Assert
        (Matches (Table, Row, Number (Field (Table, Row, "o")), 53),
         "oracle replay");
      Assert (not Matches (Table, Row, 1.0E30, 53), "wrong result");
   end Replay;
end Fixture_Tests;

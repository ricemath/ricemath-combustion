with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion_Floats;
with Ricemath_Combustion;

--  Tests exercise floating point values outside SPARK.

package body Fixture_Tests
  with SPARK_Mode => Off
is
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
      declare
         package N is new Ricemath_Combustion_Floats (Long_Float);
      begin
         Assert (N.Is_Nan (Number ("nan")), "NaN input");
         Assert (Number ("inf") = N.Infinity, "positive infinity");
         Assert (Number ("-inf") = -N.Infinity, "negative infinity");
         Assert (Numbers ("")'Length = 0, "empty list");
         Assert (Numbers ("-")'Length = 0, "absent list");
         Assert (Numbers ("1,-2,3") (2) = -2.0, "numeric list");
      end;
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
         Assert (N.To_F64 (N.From_F64 (0.5)) = 0.5, "round trip");
         Assert (N.Cbrt (0.0) = 0.0, "zero cube root");
         Assert (N.Is_Nan (N.Sqrt (-1.0)), "negative square root");
         Assert (N.Is_Nan (N.Ln (-1.0)), "negative log");
         Assert (N.Ln (0.0) = -N.Infinity, "zero log");
         Assert (N.Ln_1p (-1.0) = -N.Infinity, "log1p pole");
         Assert (N.Is_Nan (N.Ln_1p (-2.0)), "log1p domain");
         Assert (N.Is_Nan (N.Powf (-2.0, 0.5)), "power domain");
         Assert (N.Powf (-2.0, 3.0) = -8.0, "odd power");
         Assert (N.Powf (-2.0, 2.0) = 4.0, "even power");
         Assert
           (N.Is_Finite (N.Min_Positive)
            and N.Is_Finite (N.Max_Value)
            and not N.Is_Finite (N.Nan),
            "finite limits");
         Assert
           (abs (N.Ln_1p (-0.25) - N.Ln (0.75)) <= 8.0 * N.Epsilon,
            "negative log1p");
         Assert
           (abs (N.Exp_M1 (-0.25) - (N.Exp (-0.25) - 1.0)) <= 8.0 * N.Epsilon,
            "negative expm1");
      end Check;
      procedure Single is new Check (Float);
      procedure Double is new Check (Long_Float);
   begin
      Single;
      Double;
   end Helpers;

   procedure Replay_Table (Name : String; Bits : Positive);
   procedure Replay_Table (Name : String; Bits : Positive) is
      use Ricemath_Combustion;
      Table  : constant Fixture_Table := Read ("tests/fixtures/" & Name);
      function Evaluate (Row : Fields; Index : String) return Observation;
      function Evaluate (Row : Fields; Index : String) return Observation is
         pragma Unreferenced (Index);
         Want : constant String := Field (Table, Row, "error");
      begin
         if Want = "-" then
            return
              (Success,
               0,
               0,
               Number (Field (Table, Row, "o")),
               (Success, 0, 0, "", ""));
         elsif Want = "Singular" then
            return (Singular, 0, 0, 0.0, (Singular, 0, 0, "", ""));
         elsif Want'Length > 13
           and then Want (Want'First .. Want'First + 12) = "InvalidInput:"
         then
            declare
               Name : constant String := Want (Want'First + 13 .. Want'Last);
            begin
               return
                 (Invalid_Input,
                  Name'Length,
                  0,
                  0.0,
                  (Invalid_Input, Name'Length, 0, Name, ""));
            end;
         else
            raise Fixture_Error with "unexpected dense error: " & Want;
         end if;
      end Evaluate;
      Report : Replay_Report;
   begin
      Fixture_Support.Replay
        (Table, "solve_dense", Bits, Evaluate'Access, Report);
      Assert
        (Report.Rows > 0 and Report.Error_Rows > 0 and Report.X_Rows > 0,
         "all replay routes");
      for Row of Table.Rows loop
         if Field (Table, Row, "error") = "-" then
            Assert
              (Matches (Table, Row, Number (Field (Table, Row, "o")), Bits),
               "oracle replay");
            Assert (not Matches (Table, Row, 1.0E30, Bits), "wrong value");
            Assert
              (not Matches (Table, Row, 0.0, Bits, "Singular"),
               "unexpected error");
         else
            Assert
              (Matches (Table, Row, 0.0, Bits, Field (Table, Row, "error")),
               "expected error");
            Assert (not Matches (Table, Row, 0.0, Bits), "missing error");
         end if;
      end loop;
   end Replay_Table;

   procedure Replay (Item : in out Fixture) is
      pragma Unreferenced (Item);
   begin
      Replay_Table ("cases.tsv", 53);
      Replay_Table ("cases_f32.tsv", 24);
   end Replay;
   procedure Replay_Guards (Item : in out Fixture) is
      pragma Unreferenced (Item);
      Table    : constant Fixture_Table := Read ("tests/fixtures/cases.tsv");
      function Wrong (Row : Fields; Index : String) return Observation;
      function Wrong (Row : Fields; Index : String) return Observation is
         pragma Unreferenced (Row, Index);
         use Ricemath_Combustion;
      begin
         return (Success, 0, 0, 1.0E30, (Success, 0, 0, "", ""));
      end Wrong;
      Report   : Replay_Report;
      Rejected : Boolean := False;
   begin
      begin
         Fixture_Support.Replay
           (Table, "solve_dense", 53, Wrong'Access, Report);
      exception
         when Fixture_Error =>
            Rejected := True;
      end;
      Assert (Rejected, "replay must reject wrong callback results");
      Rejected := False;
      begin
         Fixture_Support.Replay (Table, "absent", 53, Wrong'Access, Report);
      exception
         when Fixture_Error =>
            Rejected := True;
      end;
      Assert (Rejected, "replay must reject missing function rows");
      Assert
        (Input (Table, Table.Rows.First_Element, "species") = "X2",
         "named input");
   end Replay_Guards;
end Fixture_Tests;

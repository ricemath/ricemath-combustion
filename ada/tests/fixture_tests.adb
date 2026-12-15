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
                 (Ada.Exceptions.Exception_Message (E), "bad:3:")
               > 0,
               "bad row must name line");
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
      Assert
        (Numbers ("")'Length = 0
         and Numbers ("-")'Length = 0
         and Numbers ("1,-2,3") (2) = -2.0,
         "lists");
   end Helpers;

   procedure Replay_Table (Name : String; Bits : Positive);
   procedure Replay_Table (Name : String; Bits : Positive) is
      use Ricemath_Combustion;
      Table  : constant Fixture_Table := Read ("tests/fixtures/" & Name);
      Wrong  : Boolean := False;
      function Evaluate (Row : Fields; Index : String) return Observation;
      function Evaluate (Row : Fields; Index : String) return Observation is
         pragma Unreferenced (Index);
         Want : constant String := Field (Table, Row, "error");
      begin
         if Wrong then
            return (Success, 0, 1.0E30, "");
         elsif Want = "-" then
            return (Success, 0, Number (Field (Table, Row, "o")), "");
         elsif Want = "Singular" then
            return (Singular, 0, 0.0, "");
         else
            return
              (Invalid_Input,
               Want'Length - 13,
               0.0,
               Want (Want'First + 13 .. Want'Last));
         end if;
      end Evaluate;
      Report : Replay_Report;
   begin
      Fixture_Support.Replay
        (Table, "solve_dense", Bits, Evaluate'Access, Report);
      Assert
        (Report.Rows > 0 and Report.Error_Rows > 0 and Report.X_Rows > 0,
         "all replay routes");
      Assert
        (Input (Table, Table.Rows.First_Element, "species") = "X2", "input");
      Wrong := True;
      for Function_Name of Fields'(Split ("solve_dense,absent", ',')) loop
         begin
            Fixture_Support.Replay
              (Table, Function_Name, Bits, Evaluate'Access, Report);
            Assert (False, "replay accepted wrong result or missing rows");
         exception
            when Fixture_Error =>
               null;
         end;
      end loop;
   end Replay_Table;

   procedure Replay (Item : in out Fixture) is
      pragma Unreferenced (Item);
   begin
      Replay_Table ("cases.tsv", 53);
      Replay_Table ("cases_f32.tsv", 24);
   end Replay;
end Fixture_Tests;

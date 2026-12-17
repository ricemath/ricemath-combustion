with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Falloff;

package body Falloff_Tests is
   --  Every call writes V; the input checks read only the status.
   pragma Warnings (Off, "*useless assignment*");
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Combustion;

   --  Each row of the Rust table, at the tolerance of tests/falloff.rs.
   generic
      type Real is digits <>;
   procedure Replay_Falloff (Tolerance : Long_Float);

   procedure Replay_Falloff (Tolerance : Long_Float) is
      package F is new Ricemath_Combustion_Falloff (Real);
      Table : constant Fixture_Table := Read ("tests/data/falloff.tsv");

      function Evaluate (Row : Fields; Value : out Real) return Status;
      function Evaluate (Row : Fields; Value : out Real) return Status is
         function Get (Name : String) return Real
         is (Real (Number (Field (Table, Row, Name))));
         Name  : constant String := Field (Table, Row, "name");
         Text  : constant String := Field (Table, Row, "params");
         K0    : constant Real := Get ("k0");
         Kinf  : constant Real := Get ("kinf");
         M     : constant Real := Get ("m");
         T     : constant Real := Get ("t");
         P     : array (1 .. 5) of Real := [others => 0.0];
         Count : Natural := 0;
      begin
         if Text /= "-" then
            for Part of Fields'(Split (Text, ',')) loop
               Count := Count + 1;
               P (Count) := Real (Number (Part));
            end loop;
         end if;
         if Name = "falloff_rate_lindemann" then
            return F.Falloff_Rate_Lindemann (K0, Kinf, M, Value);
         elsif Name = "falloff_rate_troe" then
            return
              F.Falloff_Rate_Troe
                (K0,
                 Kinf,
                 M,
                 T,
                 [P (1), P (2), P (3)],
                 Value,
                 Count = 4,
                 P (4));
         end if;
         Assert (Name = "falloff_rate_sri", "unknown method " & Name);
         return
           F.Falloff_Rate_Sri
             (K0, Kinf, M, T, [P (1), P (2), P (3), P (4), P (5)], Value);
      end Evaluate;
   begin
      Assert (Natural (Table.Rows.Length) = 10, "falloff row count");
      for Row of Table.Rows loop
         declare
            Value : Real;
            S     : constant Status := Evaluate (Row, Value);
         begin
            Assert (S.Kind = Success, Field (Table, Row, "name"));
            for Column of Fields'(Split ("k,k_x", ',')) loop
               declare
                  Want : constant Long_Float :=
                    Number (Field (Table, Row, Column));
               begin
                  Assert
                    (abs (Long_Float (Value) - Want) <= Tolerance * abs Want,
                     Field (Table, Row, "name") & Value'Image);
               end;
            end loop;
         end;
      end loop;
   end Replay_Falloff;

   package F is new Ricemath_Combustion_Falloff (Long_Float);

   procedure Expect (S : Status; Name : String);
   procedure Expect (S : Status; Name : String) is
   begin
      Assert
        (S.Kind = Invalid_Input and then S.Name = Name, "expected " & Name);
   end Expect;

   --  The same bad inputs and names as tests/falloff.rs.
   procedure Bad_Inputs;
   procedure Bad_Inputs is
      P   : constant F.Troe_Parameters := [0.6, 100.0, 2000.0];
      S   : constant F.Sri_Parameters := [0.5, 200.0, 1000.0, 1.0, 0.0];
      Nan : constant Long_Float := Number ("nan");
      V   : Long_Float;
   begin
      for Bad of Fields'(Split ("0,-1,nan,inf", ',')) loop
         declare
            X : constant Long_Float := Number (Bad);
         begin
            Expect (F.Falloff_Rate_Lindemann (X, 1.0, 1.0, V), "k0");
            Expect (F.Falloff_Rate_Lindemann (1.0, X, 1.0, V), "kinf");
            Expect (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, X, P, V), "t");
            Expect (F.Falloff_Rate_Sri (1.0, 1.0, 1.0, X, S, V), "t");
            Expect
              (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, 900.0, [0.5, X, 1.0], V),
               "t3");
            Expect
              (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, 900.0, [0.5, 1.0, X], V),
               "t1");
            Expect
              (F.Falloff_Rate_Sri
                 (1.0, 1.0, 1.0, 900.0, [1.0, 1.0, X, 1.0, 0.0], V),
               "c");
            Expect
              (F.Falloff_Rate_Sri
                 (1.0, 1.0, 1.0, 900.0, [1.0, 1.0, 1.0, X, 0.0], V),
               "d");
         end;
      end loop;
      for Bad of Fields'(Split ("-1,nan,inf", ',')) loop
         Expect (F.Falloff_Rate_Lindemann (1.0, 1.0, Number (Bad), V), "m");
      end loop;
      Expect
        (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, 900.0, [Nan, 1.0, 1.0], V), "a");
      Expect
        (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, 900.0, P, V, True, Nan), "t2");
      Expect
        (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, 900.0, [9.0, 1.0E4, 1.0], V),
         "f_cent");
   end Bad_Inputs;

   procedure Sri_Errors_And_Limits;
   procedure Sri_Errors_And_Limits is
      P   : constant F.Troe_Parameters := [0.6, 100.0, 2000.0];
      S   : constant F.Sri_Parameters := [0.5, 200.0, 1000.0, 1.0, 0.0];
      Nan : constant Long_Float := Number ("nan");
      V   : Long_Float;
      procedure Check (Q : F.Sri_Parameters; Name : String);
      procedure Check (Q : F.Sri_Parameters; Name : String) is
      begin
         Expect (F.Falloff_Rate_Sri (1.0, 1.0, 1.0, 900.0, Q, V), Name);
         Assert (V = 0.0, "value on error");
      end Check;
   begin
      Check ([Nan, 1.0, 1.0, 1.0, 0.0], "a");
      Check ([1.0, Nan, 1.0, 1.0, 0.0], "b");
      Check ([1.0, 1.0, 1.0, 1.0, Nan], "e");
      Check ([-9.0, 0.0, 1.0, 1.0, 0.0], "base");
      Check ([1.0, 1.0, 1000.0, 1.0, 1000.0], "result");
      Assert
        (F.Falloff_Rate_Lindemann (2.0, 3.0, 0.0, V).Kind = Success
         and then V = 0.0,
         "Lindemann at m = 0");
      Assert
        (F.Falloff_Rate_Troe (2.0, 3.0, 0.0, 1000.0, P, V).Kind = Success
         and then V = 0.0,
         "Troe at m = 0");
      Assert
        (F.Falloff_Rate_Sri (2.0, 3.0, 0.0, 1000.0, S, V).Kind = Success
         and then V = 0.0,
         "SRI at m = 0");
      Assert
        (F.Falloff_Rate_Lindemann (1.0E300, 7.0, 1.0E300, V).Kind = Success
         and then abs (V - 7.0) < 1.0E-12,
         "high pressure limit");
   end Sri_Errors_And_Limits;

   procedure Run is
      procedure Single is new Replay_Falloff (Float);
      procedure Double is new Replay_Falloff (Long_Float);
   begin
      Single (5.0E-5);
      Double (1.0E-13);
      Bad_Inputs;
      Sri_Errors_And_Limits;
   end Run;
end Falloff_Tests;

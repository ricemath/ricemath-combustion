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
   procedure Replay_Falloff (Tol : Long_Float);

   procedure Replay_Falloff (Tol : Long_Float) is
      package F is new Ricemath_Combustion_Falloff (Real);
      Table : constant Fixture_Table := Read ("tests/data/falloff.tsv");
   begin
      Assert (Natural (Table.Rows.Length) = 10, "falloff row count");
      for Row of Table.Rows loop
         declare
            function Text (Name : String) return String
            is (Field (Table, Row, Name));
            function Get (Name : String) return Real
            is (Real (Number (Text (Name))));
            P     : array (1 .. 5) of Real := [others => 0.0];
            Count : Natural := 0;
            V     : Real;
         begin
            if Text ("params") /= "-" then
               for Part of Fields'(Split (Text ("params"), ',')) loop
                  Count := Count + 1;
                  P (Count) := Real (Number (Part));
               end loop;
            end if;
            declare
               N : constant String := Text ("name");
               K : constant Real := Get ("k0");
               H : constant Real := Get ("kinf");
               M : constant Real := Get ("m");
               T : constant Real := Get ("t");
               Q : constant F.Troe_Parameters := [P (1), P (2), P (3)];
               R : constant F.Sri_Parameters :=
                 [P (1), P (2), P (3), P (4), P (5)];
               S : constant Status :=
                 (if N = "falloff_rate_lindemann"
                  then F.Falloff_Rate_Lindemann (K, H, M, V)
                  elsif N = "falloff_rate_troe"
                  then F.Falloff_Rate_Troe (K, H, M, T, Q, V, Count = 4, P (4))
                  else F.Falloff_Rate_Sri (K, H, M, T, R, V));
            begin
               Assert (S.Kind = Success, N);
            end;
            for Column of Fields'(Split ("k,k_x", ',')) loop
               Assert
                 (abs (Long_Float (V) - Number (Text (Column)))
                  <= Tol * abs Number (Text (Column)),
                  Text ("name") & V'Image);
            end loop;
         end;
      end loop;
   end Replay_Falloff;

   --  The same bad inputs and names as tests/falloff.rs.
   procedure Bad_Inputs;
   procedure Bad_Inputs is
      package F is new Ricemath_Combustion_Falloff (Long_Float);
      N : constant Long_Float := Number ("nan");
      V : Long_Float;
      procedure Expect (S : Status; Name : String);
      procedure Expect (S : Status; Name : String) is
      begin
         Assert
           (S.Kind = Invalid_Input and then S.Name = Name and then V = 0.0,
            "expected " & Name);
      end Expect;
      procedure Troe (Q : F.Troe_Parameters; Name : String; T : Long_Float);
      procedure Troe (Q : F.Troe_Parameters; Name : String; T : Long_Float) is
      begin
         Expect (F.Falloff_Rate_Troe (1.0, 1.0, 1.0, T, Q, V), Name);
      end Troe;
      procedure Sri (Q : F.Sri_Parameters; Name : String);
      procedure Sri (Q : F.Sri_Parameters; Name : String) is
      begin
         Expect (F.Falloff_Rate_Sri (1.0, 1.0, 1.0, 900.0, Q, V), Name);
      end Sri;
   begin
      Expect (F.Falloff_Rate_Lindemann (0.0, 1.0, 1.0, V), "k0");
      Expect (F.Falloff_Rate_Lindemann (1.0, N, 1.0, V), "kinf");
      Expect (F.Falloff_Rate_Lindemann (1.0, 1.0, -1.0, V), "m");
      Troe ([0.5, 1.0, 1.0], "t", 0.0);
      Troe ([N, 1.0, 1.0], "a", 900.0);
      Troe ([0.5, 0.0, 1.0], "t3", 900.0);
      Troe ([0.5, 1.0, N], "t1", 900.0);
      Troe ([9.0, 1.0E4, 1.0], "f_cent", 900.0);
      Expect
        (F.Falloff_Rate_Troe
           (1.0, 1.0, 1.0, 900.0, [0.6, 1.0, 1.0], V, True, N),
         "t2");
      Sri ([N, 1.0, 1.0, 1.0, 0.0], "a");
      Sri ([1.0, N, 1.0, 1.0, 0.0], "b");
      Sri ([1.0, 1.0, 0.0, 1.0, 0.0], "c");
      Sri ([1.0, 1.0, 1.0, 0.0, 0.0], "d");
      Sri ([1.0, 1.0, 1.0, 1.0, N], "e");
      Sri ([-9.0, 0.0, 1.0, 1.0, 0.0], "base");
      Sri ([1.0, 1.0, 1000.0, 1.0, 1000.0], "result");
      Assert
        (F.Falloff_Rate_Lindemann (2.0, 3.0, 0.0, V).Kind = Success
         and then V = 0.0,
         "m = 0");
      Assert
        (F.Falloff_Rate_Lindemann (1.0E300, 7.0, 1.0E300, V).Kind = Success
         and then abs (V - 7.0) < 1.0E-12,
         "high pressure limit");
   end Bad_Inputs;

   procedure Run is
      procedure Single is new Replay_Falloff (Float);
      procedure Double is new Replay_Falloff (Long_Float);
   begin
      Single (5.0E-5);
      Double (1.0E-13);
      Bad_Inputs;
   end Run;
end Falloff_Tests;

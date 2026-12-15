with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_HS;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Equilibrium_TP;

package body Solver_Tests is
   use AUnit.Assertions;
   use type Ricemath_Combustion.Iteration_Count;
   use Fixture_Support;
   use Ricemath_Combustion;
   generic
      type Real is digits <>;
      File_Name : String;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package D is new Numerics (Real);
      package F is new Ricemath_Combustion_Floats (Real);
      package L is new Ricemath_Combustion_Linalg (Real, D);
      use D;
      Table         : constant Fixture_Table := Read (File_Name);
      Species_Table : constant Fixture_Table :=
        Read ("tests/fixtures/species.tsv");
      type Species_Data is new Thermo with record
         Bounds    : Real_Array (0 .. 2);
         Low, High : Real_Array (1 .. 7);
      end record;
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Real);
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Real) is
      begin
         Lo := Species_Data (S).Bounds (0);
         Hi := Species_Data (S).Bounds (2);
      end Bounds;
      function Gibbs
        (S : Thermo'Class; T : Real; Value : out Real) return Status;
      function Gibbs
        (S : Thermo'Class; T : Real; Value : out Real) return Status
      is
         Sp : constant Species_Data := Species_Data (S);
         A  : constant Real_Array :=
           (if T <= Sp.Bounds (1) then Sp.Low else Sp.High);
      begin
         Value :=
           A (1)
           * (1.0 - F.Ln (T))
           - T
             * (A (2)
                / 2.0
                + T * (A (3) / 6.0 + T * (A (4) / 12.0 + T * (A (5) / 20.0))))
           + A (6) / T
           - A (7);
         return (Success, 0, 0, "", "");
      end Gibbs;
      function Property
        (S : Thermo'Class; T : Real; Value : out Real; Kind : Natural)
         return Status;
      function Property
        (S : Thermo'Class; T : Real; Value : out Real; Kind : Natural)
         return Status
      is
         Sp : constant Species_Data := Species_Data (S);
         A  : constant Real_Array :=
           (if T <= Sp.Bounds (1) then Sp.Low else Sp.High);
      begin
         Value := 0.0;
         if T < Sp.Bounds (0) or else T > Sp.Bounds (2) then
            return (Out_Of_Range, 1, 0, "t", "");
         end if;
         Value :=
           (if Kind = 0
            then A (1) + T * (A (2) + T * (A (3) + T * (A (4) + T * A (5))))
            elsif Kind = 1
            then
              A (1)
              + T
                * (A (2)
                   / 2.0
                   + T * (A (3) / 3.0 + T * (A (4) / 4.0 + T * (A (5) / 5.0))))
              + A (6) / T
            else
              A (1)
              * F.Ln (T)
              + T
                * (A (2)
                   + T * (A (3) / 2.0 + T * (A (4) / 3.0 + T * (A (5) / 4.0))))
              + A (7));
         return (Success, 0, 0, "", "");
      end Property;
      function Cp (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 0));
      function H (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 1));
      function Entropy (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 2));
      package M is new
        Ricemath_Combustion_Mixture (Real, D, Bounds, Cp, H, Entropy);
      package HS is new
        Ricemath_Combustion_Equilibrium_HS
          (Real,
           D,
           Bounds,
           Gibbs,
           H,
           Entropy);
      package E is new
        Ricemath_Combustion_Equilibrium_TP (Real, D, Bounds, Gibbs);
      function List (Text : String) return Real_Array;
      function List (Text : String) return Real_Array is
         Parts  : constant Fields := Split (Text, ',');
         Values : Real_Array (0 .. Natural (Parts.Length) - 1);
      begin
         if Text = "" then
            return Real_Array'(1 .. 0 => 0.0);
         end if;
         for I in Values'Range loop
            Values (I) := Real (Number (Parts.Element (I + 1)));
         end loop;
         return Values;
      end List;
      function Input (Row : Fields; Key : String) return String;
      function Input (Row : Fields; Key : String) return String is
      begin
         for Pair of Split (Field (Table, Row, "inputs"), ';') loop
            declare
               Parts : constant Fields := Split (Pair, '=');
            begin
               if Parts.First_Element = Key then
                  return Parts.Last_Element;
               end if;
            end;
         end loop;
         raise Fixture_Error with "missing input " & Key;
      end Input;
      function Num (Row : Fields; Key : String) return Real
      is (Real (Number (Input (Row, Key))));
      function Error_Name (S : Status) return String
      is (case S.Kind is
            when Success        => "-",
            when Invalid_Input  => "InvalidInput:" & S.Name,
            when Out_Of_Range   => "OutOfRange:" & S.Name,
            when No_Solution    => "NoSolution",
            when No_Convergence => "NoConvergence",
            when Singular       => "Singular");
      function Observe (S : Status; Value : Real) return Observation;
      function Observe (S : Status; Value : Real) return Observation is
         Name : constant String := Error_Name (S);
      begin
         return (Name'Length, Long_Float (Value), Name);
      end Observe;
      function Load (Name : String) return Species_Data;
      function Load (Name : String) return Species_Data is
         Object : Species_Data;
      begin
         for Raw of Species_Table.Rows loop
            if Field (Species_Table, Raw, "name") = Name then
               Object.Bounds := List (Field (Species_Table, Raw, "t"));
               declare
                  Coef : constant Fields :=
                    Split (Field (Species_Table, Raw, "coef"), '|');
               begin
                  Object.Low := List (Coef.First_Element);
                  Object.High := List (Coef.Last_Element);
               end;
               return Object;
            end if;
         end loop;
         raise Fixture_Error with "missing species " & Name;
      end Load;
      procedure Fill_Formula
        (Names, Elements : Fields; Formula : out Real_Array);
      procedure Fill_Formula
        (Names, Elements : Fields; Formula : out Real_Array)
      is
         Count : constant Natural := Natural (Names.Length);
      begin
         Formula := [others => 0.0];
         for J in 0 .. Count - 1 loop
            for Raw of Species_Table.Rows loop
               if Field (Species_Table, Raw, "name") = Names.Element (J + 1)
               then
                  for Atom of
                    Split (Field (Species_Table, Raw, "formula"), ',')
                  loop
                     declare
                        Pair : constant Fields := Split (Atom, ':');
                     begin
                        for K in 1 .. Natural (Elements.Length) loop
                           if Pair.First_Element = Elements.Element (K) then
                              Formula ((K - 1) * Count + J) :=
                                Real (Number (Pair.Last_Element));
                           end if;
                        end loop;
                     end;
                  end loop;
               end if;
            end loop;
         end loop;
      end Fill_Formula;
      procedure Verify (S : D.System; T : Real; Cold : Real_Array);
      procedure Verify (S : D.System; T : Real; Cold : Real_Array) is
         N      : Real_Array := Cold;
         Work   :
           Real_Array (0 .. E.Equilibrium_Work_Len (S.B'Length, N'Length) - 1);
         Result : Equilibrium;
         O      : constant Options := (F.Sqrt (F.Epsilon), 200);
         Bound  : constant Real :=
           (if Real'Machine_Mantissa = 24 then 0.002 else 1.0E-9);
         Sp     : aliased Thermo_Array := S.Species.all;
         A      : aliased Real_Array := S.Formula.all;
         Sum    : Real;
         procedure Solve (Sys : D.System);
         procedure Solve (Sys : D.System) is
            Error : constant Status :=
              E.Equilibrium_TP (Sys, T, 1.0, O, N, Work, Result);
         begin
            Assert (Error.Kind = Success, Error_Text (Error));
         end Solve;
      begin
         for K in 0 .. S.B'Length - 1 loop
            Sum := 0.0;
            for J in Cold'Range loop
               Sum := Sum + A (A'First + K * N'Length + J) * Cold (J);
            end loop;
            Assert
              (abs (Sum - S.B (S.B'First + K)) < Bound, "element balance");
         end loop;
         for Start in 1 .. 3 loop
            if Start = 2 then
               N := [others => 1.0];
            elsif Start = 3 then
               N := [others => 0.0];
               for J in N'Range loop
                  Sp (J) := S.Species (S.Species'Last - J);
                  for K in 0 .. S.B'Length - 1 loop
                     A (K * N'Length + J) :=
                       S.Formula (K * N'Length + N'Last - J);
                  end loop;
               end loop;
            end if;
            Solve ((Sp'Unchecked_Access, A'Unchecked_Access, S.B));
            Assert
              (Real'Machine_Mantissa = 24
               or else Start /= 1
               or else Result.Iterations <= 3,
               "warm start");
            for J in N'Range loop
               Sum := Cold ((if Start = 3 then N'Last - J else J));
               Assert
                 (abs (N (J) - Sum)
                  <= Bound * abs Sum + Bound * Result.N_Total * 0.001,
                  "start and order");
            end loop;
         end loop;
      end Verify;
      procedure Mixture_Properties
        (Sp : Thermo_Array; N : Real_Array; T : Real);
      procedure Mixture_Properties
        (Sp : Thermo_Array; N : Real_Array; T : Real)
      is
         V, Twice, Back, Ent, Press, Total : Real := 0.0;
         Doubled                           : Real_Array := N;
         Bound                             : constant Real :=
           256.0 * F.Epsilon;
         procedure Good (Error : Status);
         procedure Good (Error : Status) is
         begin
            Assert (Error.Kind = Success, Error_Text (Error));
         end Good;
      begin
         for J in N'Range loop
            Doubled (J) := N (J) * 2.0;
            Total := Total + N (J);
         end loop;
         Good (M.Mixture_H_R (Sp, N, T, V));
         Good (M.Mixture_H_R (Sp, Doubled, T, Twice));
         Assert
           (abs (Twice - 2.0 * V) <= Bound * Real'Max (1.0, abs V),
            "enthalpy scaling");
         Good (M.Temperature_From_Enthalpy (Sp, N, V, Back));
         Assert (abs (Back - T) <= Bound * T, "enthalpy inverse");
         Good (M.Mixture_S_R (Sp, N, T, 1.0, Ent));
         Good (M.Mixture_S_R (Sp, N, T, 10.0, Press));
         Assert
           (abs (Ent - Press - Total * F.Ln (10.0))
            <= Bound * Real'Max (1.0, abs Ent),
            "entropy pressure");
         Good (M.Temperature_From_Entropy (Sp, N, Ent, 1.0, Back));
         Assert (abs (Back - T) <= Bound * T, "entropy inverse");
      end Mixture_Properties;
      function Mixture_Row
        (Row : Fields; Sp : Thermo_Array; N : Real_Array) return Observation;
      function Mixture_Row
        (Row : Fields; Sp : Thermo_Array; N : Real_Array) return Observation
      is
         Fn    : constant String := Field (Table, Row, "function");
         V     : Real := 0.0;
         Error : constant Status :=
           (if Fn = "mixture_cp_r"
            then M.Mixture_Cp_R (Sp, N, Num (Row, "t"), V)
            elsif Fn = "mixture_h_r"
            then M.Mixture_H_R (Sp, N, Num (Row, "t"), V)
            elsif Fn = "mixture_s_r"
            then M.Mixture_S_R (Sp, N, Num (Row, "t"), Num (Row, "p_ratio"), V)
            elsif Fn = "temperature_from_enthalpy"
            then M.
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 10335 bytes)

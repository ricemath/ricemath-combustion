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
         if not F.Is_Finite (T) or else T <= 0.0 then
            return
              (Invalid_Input, 1, 33, "t", "must be finite and greater than 0");
         elsif T < Sp.Bounds (0) or else T > Sp.Bounds (2) then
            return (Out_Of_Range, 1, 0, "t", "");
         end if;
         case Kind is
            when 0      =>
               Value :=
                 A (1) + T * (A (2) + T * (A (3) + T * (A (4) + T * A (5))));

            when 1      =>
               Value :=
                 A (1)
                 + T
                   * (A (2)
                      / 2.0
                      + T
                        * (A (3) / 3.0 + T * (A (4) / 4.0 + T * A (5) / 5.0)))
                 + A (6) / T;

            when others =>
               Value :=
                 A (1)
                 * F.Ln (T)
                 + T
                   * (A (2)
                      + T
                        * (A (3) / 2.0 + T * (A (4) / 3.0 + T * A (5) / 4.0)))
                 + A (7);
         end case;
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
      function Mixture_Row (Row : Fields) return Observation;
      function Mixture_Row (Row : Fields) return Observation is
         Names   : constant Fields := Split (Input (Row, "species"), ',');
         type Objects_Array is
           array (Natural range <>) of aliased Species_Data;
         Objects : Objects_Array (0 .. Natural (Names.Length) - 1);
         Sp      : Thermo_Array (Objects'Range);
         N       : constant Real_Array := List (Input (Row, "n"));
         Fn      : constant String := Field (Table, Row, "function");
         V       : Real := 0.0;
         function Call return Status;
         function Call return Status is
         begin
            if Fn = "mixture_cp_r" then
               return
                 M.Mixture_Cp_R (Sp, N, Real (Number (Input (Row, "t"))), V);
            elsif Fn = "mixture_h_r" then
               return
                 M.Mixture_H_R (Sp, N, Real (Number (Input (Row, "t"))), V);
            elsif Fn = "mixture_s_r" then
               return
                 M.Mixture_S_R
                   (Sp,
                    N,
                    Real (Number (Input (Row, "t"))),
                    Real (Number (Input (Row, "p_ratio"))),
                    V);
            elsif Fn = "temperature_from_enthalpy" then
               return
                 M.Temperature_From_Enthalpy
                   (Sp, N, Real (Number (Input (Row, "h_r"))), V);
            else
               return
                 M.Temperature_From_Entropy
                   (Sp,
                    N,
                    Real (Number (Input (Row, "s_r"))),
                    Real (Number (Input (Row, "p_ratio"))),
                    V);
            end if;
         end Call;
      begin
         for J in Objects'Range loop
            Objects (J) := Load (Names.Element (J + 1));
            Sp (J) := Objects (J)'Unchecked_Access;
         end loop;
         declare
            Error : constant Status := Call;
         begin
            if Error.Kind = Success and then Fn = "mixture_cp_r" then
               Mixture_Properties (Sp, N, Real (Number (Input (Row, "t"))));
            end if;
            return Observe (Error, V);
         end;
      end Mixture_Row;
      function TP_Row (Row : Fields) return Observation;
      function TP_Row (Row : Fields) return Observation is
         Names    : constant Fields := Split (Input (Row, "species"), ',');
         Elements : constant Fields := Split (Input (Row, "elements"), ',');
         Count    : constant Natural := Natural (Names.Length);
         type Species_Array is
           array (Natural range <>) of aliased Species_Data;
         Objects  : Species_Array (0 .. Count - 1);
         Sp       : aliased Thermo_Array := [0 .. Count - 1 => null];
         B        : aliased constant Real_Array := List (Input (Row, "b"));
         Formula  : aliased Real_Array :=
           [0 .. Count * Natural (Elements.Length) - 1 => 0.0];
         N        : Real_Array (Objects'Range) := [others => 0.0];
         Work     :
           Real_Array (0 .. E.Equilibrium_Work_Len (B'Length, Count) - 1);
         O        : Options := (F.Sqrt (F.Epsilon), 200);
         Result   : Equilibrium;
         Variant  : constant String := Field (Table, Row, "variant");
         Index    : constant String := Field (Table, Row, "index");
      begin
         for J in Objects'Range loop
            Objects (J) := Load (Names.Element (J + 1));
            Sp (J) := Objects (J)'Unchecked_Access;
         end loop;
         Fill_Formula (Names, Elements, Formula);
         --  System::new rejects bad setup before the Rust TP call.
         if (for some V of B => not F.Is_Finite (V) or else V < 0.0)
           or else (for all V of B => V = 0.0)
         then
            return Observe ((Invalid_Input, 1, 0, "b", ""), 0.0);
         end if;
         if Variant = "short_formula" then
            return Observe ((Invalid_Input, 7, 0, "formula", ""), 0.0);
         end if;
         if Variant = "max_iter_1" then
            O.Max_Iter := 1;
         end if;
         declare
            S     : constant D.System :=
              (Sp'Unchecked_Access,
               Formula'Unchecked_Access,
               B'Unchecked_Access);
            function Call return Status;
            function Call return Status is
               Fn : constant String := Field (Table, Row, "function");
               NN : Real_Array renames
                 N (0 .. N'Last - Boolean'Pos (Variant = "short_n"));
               WW : Real_Array renames
                 Work (0 .. Work'Last - Boolean'Pos (Variant = "short_work"));
               P  : constant Real := Real (Number (Input (Row, "p_ratio")));
            begin
               if Fn = "equilibrium_hp" then
                  return
                    HS.Equilibrium_HP
                      (S,
                       Real (Number (Input (Row, "h_r"))),
                       P,
                       O,
                       NN,
                       WW,
                       Result);
               elsif Fn = "equilibrium_sp" then
                  return
                    HS.Equilibrium_SP
                      (S,
                       Real (Number (Input (Row, "s_r"))),
                       P,
                       O,
                       NN,
                       WW,
                       Result);
               else
                  return
                    E.Equilibrium_TP
                      (S,
                       Real (Number (Input (Row, "t"))),
                       P,
                       O,
                       NN,
                       WW,
                       Result);
               end if;
            end Call;
            Error : constant Status := Call;
         begin
            if Error.Kind /= Success then
               return Observe (Error, 0.0);
            elsif Index = "t" then
               declare
                  V       : Real;
                  Ent     : constant Boolean :=
                    Field (Table, Row, "function") = "equilibrium_sp";
                  Target  : constant Real :=
                    Real
                      (Number (Input (Row, (if Ent then "s_r" else "h_r"))));
                  Checked : constant Status :=
                    (if Ent
                     then
                       M.Mixture_S_R
                         (Sp,
                          N,
                          Result.T,
                          Real (Number (Input (Row, "p_ratio"))),
                          V)
                     else M.Mixture_H_R (Sp, N, Result.T, V));
               begin
                  Assert (Checked.Kind = Success, "equilibrium target call");
                  Assert
                    (abs (V - Target)
                     <= 512.0 * F.Epsilon * Real'Max (100000.0, abs Target),
                     "equilibrium target");
               end;
               return Observe (Error, Result.T);
            elsif Index = "n_total" then
               if Input (Row, "p_ratio") = "1.0"
                 and then Field (Table, Row, "function") = "equilibrium_tp"
                 and then Input (Row, "b") = "2.0,1.0"
                 and then Real (Number (Input (Row, "t")))
                          in 1500.0 | 3000.0 | 5000.0
               then
                  Verify (S, Real (Number (Input (Row, "t"))), N);
               end if;
               return Observe (Error, Result.N_Total);
            else
               return
                 Observe
                   (Error,
                    N
                      (Names.Find_Index (Index (Index'First + 2 .. Index'Last))
                       - 1));
            end if;
         end;
      end TP_Row;
      function Evaluate (Row : Fields) return Observation;
      function Evaluate (Row : Fields) return Observation is
         Fn    : constant String := Field (Table, Row, "function");
         Index : constant String := Field (Table, Row, "index");
      begin
         if Fn = "equilibrium_work_len" then
            return
              (1,
               Long_Float
                 (E.Equilibrium_Work_Len
                    (Natural'Value (Input (Row, "n_elements")),
                     Natural'Value (Input (Row, "n_species")))),
               "-");
         elsif Fn = "solve_dense" then
            declare
               A : Real_Array := List (Input (Row, "a"));
               B : Real_Array := List (Input (Row, "b"));
               S : constant Status :=
                 L.Solve_Dense (Natural'Value (Input (Row, "size")), A, B);
            begin
               return
                 Observe
                   (S,
                    (if S.Kind = Success
                     then
                       B
                         (Natural'Value
                            (Index (Index'First + 2 .. Index'Last)))
                     else 0.0));
            end;
         end if;
         if Fn = "equilibrium_tp"
           or Fn = "equilibrium_hp"
           or Fn = "equilibrium_sp"
         then
            return TP_Row (Row);
         end if;
         return Mixture_Row (Row);
      end Evaluate;
      procedure Dense_Properties;
      procedure Dense_Properties is
         A0  : constant Real_Array :=
           [4.0, 1.0, 0.5, 1.0, 5.0, 1.0, 0.5, 1.0, 6.0];
         B0  : constant Real_Array := [1.0, 2.0, 3.0];
         A   : Real_Array := A0;
         B   : Real_Array := B0;
         P   : Real_Array := [0.5, 1.0, 6.0, 4.0, 1.0, 0.5, 1.0, 5.0, 1.0];
         Y   : Real_Array := [3.0, 1.0, 2.0];
         S   : constant Status := L.Solve_Dense (3, A, B);
         R   : constant Status := L.Solve_Dense (3, P, Y);
         Sum : Real;
      begin
         Assert (S.Kind = Success and R.Kind = Success, "dense solve");
         for I in B'Range loop
            Sum := 0.0;
            for J in B'Range loop
               Sum := Sum + A0 (I * 3 + J) * B (J);
            end loop;
            Assert (abs (Sum - B0 (I)) < 64.0 * F.Epsilon, "residual");
            Assert (abs (B (I) - Y (I)) < 8.0 * F.Epsilon, "row permutation");
         end loop;
      end Dense_Properties;
      procedure Finishing_Limit;
      procedure Finishing_Limit is
         Object : aliased Species_Data := Load ("X2");
         Sp     : aliased Thermo_Array := [0 => Object'Unchecked_Access];
         Atoms  : aliased Real_Array := [0 => 2.0];
         S      : constant D.System :=
           (Sp'Unchecked_Access,
            Atoms'Unchecked_Access,
            Atoms'Unchecked_Access);
         N      : Real_Array := [0 => 1.0];
         W      : Real_Array (0 .. E.Equilibrium_Work_Len (1, 1) - 1);
         Result : Equilibrium;
      begin
         for Limit in Iteration_Count range 1 .. 2 loop
            N := [0 => 1.0];
            declare
               Error : constant Status :=
                 E.Equilibrium_TP
                   (S, 1500.0, 1.0, (F.Sqrt (F.Epsilon), Limit), N, W, Result);
            begin
               if Limit = 1 then
                  Assert
                    (Error.Kind = No_Convergence and then Error.Iterations = 1,
                     "finishing limit");
               else
                  Assert
                    (Error.Kind = Success
                     and Result.Iterations = 2
                     and Result.N_Total = 1.0
                     and N (0) = 1.0,
                     "extra iteration");
               end if;
            end;
         end loop;
      end Finishing_Limit;
      procedure Weighted_Trace;
      procedure Weighted_Trace is
         Object    : aliased Species_Data :=
           ([0.5, 1.0, 2.0],
            [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
         Sp        : aliased Thermo_Array :=
           [0 .. 1 => Object'Unchecked_Access];
         Trace_C64 : constant Long_Float := 1.0E-8;
         Trace     : constant Real := F.Exp (F.Ln (Real (Trace_C64)) - 1.0);
         B         : aliased Real_Array := [2.0 * Trace, 1.0 - 2.0 * Trace];
         A         : aliased Real_Array := [1.0, 0.0, 0.0, 1.0];
         N         : Real_Array := [Trace, 1.0 - Trace];
         W         : Real_Array (0 .. 15);
         Result    : Equilibrium;
         Error     : constant Status :=
           E.Equilibrium_TP
             ((Sp'Unchecked_Access, A'Unchecked_Access, B'Unchecked_Access),
              1.0,
              1.0,
              (0.000001, 2),
              N,
              W,
              Result);
      begin
         Assert
           (Error.Kind = Success and Result.Iterations = 2, "weighted trace");
      end Weighted_Trace;
      procedure Run is
      begin
         Weighted_Trace;
         Dense_Properties;
         Finishing_Limit;
         for Name of
           Split
             ("solve_dense,equilibrium_work_len,equilibrium_tp,"
              & "mixture_cp_r,mixture_h_r,mixture_s_r,"
              & "temperature_from_enthalpy,temperature_from_entropy,"
              & "equilibrium_hp,equilibrium_sp",
              ',')
         loop
            Replay (Table, Name, Real'Machine_Mantissa, Evaluate'Access);
         end loop;
      end Run;
   end Checks;
   package Single is new Checks (Float, "tests/fixtures/cases_f32.tsv");
   package Double is new Checks (Long_Float, "tests/fixtures/cases.tsv");
   procedure Run is
   begin
      Double.Run;
      Single.Run;
   end Run;
end Solver_Tests;

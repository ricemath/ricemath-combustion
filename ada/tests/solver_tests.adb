with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Rocket_Gamma;
with Ricemath_Combustion_Rocket_Frozen;
with Ricemath_Combustion_Rocket_Shifting;
with Ricemath_Combustion_Flame;
with Ricemath_Combustion_Reaction;
with Ricemath_Combustion_Equilibrium_HS;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Equilibrium_TP;
with Ricemath_Combustion_Equilibrium_Derivatives;
with Ricemath_Combustion_Equilibrium_Newton;
with Ricemath_Combustion_Equilibrium_Condensed;

package body Solver_Tests is
   use AUnit.Assertions;
   use type Ricemath_Combustion.Iteration_Count;
   use Fixture_Support;
   use Ricemath_Combustion;
   generic
      type Real is digits <>;
      File_Name : String;
      Names : String;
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
         function Term (I : Positive) return Real
         is (A (I)
             / Real
                 (case Kind is
                    when 0      => 1,
                    when 1      => I,
                    when 2      => I - 1,
                    when others => I * (I - 1)));
      begin
         Value := 0.0;
         if T < Sp.Bounds (0) or else T > Sp.Bounds (2) then
            return (Out_Of_Range, 1, 0, "t", "");
         end if;
         Value := Term (5);
         for I in reverse 2 .. 4 loop
            Value := Term (I) + T * Value;
         end loop;
         Value :=
           (case Kind is
              when 0      => A (1) + T * Value,
              when 1      => A (1) + T * Value + A (6) / T,
              when 2      => A (1) * F.Ln (T) + T * Value + A (7),
              when others =>
                A (1) * (1.0 - F.Ln (T)) - T * Value + A (6) / T - A (7));
         return (Success, 0, 0, "", "");
      end Property;
      function Gibbs (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 3));
      function Cp (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 0));
      function H (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 1));
      function Entropy (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 2));
      package M is new
        Ricemath_Combustion_Mixture (Real, D, Bounds, Cp, H, Entropy);
      package FL is new
        Ricemath_Combustion_Flame (Real, D, Bounds, M.Mixture_H_R);
      package RX is new
        Ricemath_Combustion_Reaction (Real, D, H, Gibbs, Entropy, Cp);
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
      package DV is new
        Ricemath_Combustion_Equilibrium_Derivatives
          (Real,
           D,
           Bounds,
           Gibbs,
           H,
           Cp);
      package NW is new
        Ricemath_Combustion_Equilibrium_Newton (Real, D, Bounds, Gibbs, H, Cp);
      package RG is new Ricemath_Combustion_Rocket_Gamma (Real);
      package RF is new
        Ricemath_Combustion_Rocket_Frozen (Real, D, Bounds, Cp, H, Entropy);
      package RS is new
        Ricemath_Combustion_Rocket_Shifting
          (Real,
           D,
           Bounds,
           Gibbs,
           H,
           Entropy);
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
      function Frozen_Row
        (Row : Fields; Sp : Thermo_Array; N : Real_Array) return Observation;
      function Frozen_Row
        (Row : Fields; Sp : Thermo_Array; N : Real_Array) return Observation
      is
         Fn    : constant String := Field (Table, Row, "function");
         Index : constant String := Field (Table, Row, "index");
         V     : Real := 0.0;
         Rock  : Rocket;
         Mass  : constant Real_Array :=
           (if Fn = "frozen_gamma"
            then Real_Array'(1 .. 0 => 0.0)
            else List (Input (Row, "molar_mass")));
      begin
         if Fn = "frozen_gamma" then
            return Observe (RF.Frozen_Gamma (Sp, N, Num (Row, "t"), V), V);
         elsif Fn = "frozen_sound_speed" then
            return
              Observe
                (RF.Frozen_Sound_Speed (Sp, N, Mass, Num (Row, "t"), V), V);
         end if;
         declare
            Error : constant Status :=
              RF.Rocket_Frozen
                (Sp, N, Mass, Num (Row, "t_c"), Num (Row, "pc_pe"), Rock);
         begin
            return
              Observe
                (Error,
                 (if Index = "t_chamber"
                  then Rock.T_Chamber
                  elsif Index = "t_throat"
                  then Rock.T_Throat
                  elsif Index = "pt_pc"
                  then Rock.Pt_Pc
                  elsif Index = "t_exit"
                  then Rock.T_Exit
                  elsif Index = "velocity_exit"
                  then Rock.Velocity_Exit
                  elsif Index = "area_ratio"
                  then Rock.Area_Ratio
                  elsif Index = "cstar"
                  then Rock.Cstar
                  elsif Index = "cf"
                  then Rock.Cf
                  else Rock.Isp_Vacuum));
         end;
      end Frozen_Row;
      function Shifting_Row
        (Row : Fields; S : D.System; N, Work : in out Real_Array)
         return Observation;
      function Shifting_Row
        (Row : Fields; S : D.System; N, Work : in out Real_Array)
         return Observation
      is
         Index : constant String := Field (Table, Row, "index");
         Rock  : Rocket;
         Error : constant Status :=
           RS.Rocket_Shifting
             (S,
              List (Input (Row, "molar_mass")),
              Num (Row, "h_r"),
              Num (Row, "pc_ratio"),
              Num (Row, "pc_pe"),
              (F.Sqrt (F.Epsilon), 200),
              N,
              Work,
              Rock);
      begin
         return
           Observe
             (Error,
              (if Index = "t_chamber"
               then Rock.T_Chamber
               elsif Index = "t_throat"
               then Rock.T_Throat
               elsif Index = "pt_pc"
               then Rock.Pt_Pc
               elsif Index = "t_exit"
               then Rock.T_Exit
               elsif Index = "velocity_exit"
               then Rock.Velocity_Exit
               elsif Index = "area_ratio"
               then Rock.Area_Ratio
               elsif Index = "cstar"
               then Rock.Cstar
               elsif Index = "cf"
               then Rock.Cf
               else Rock.Isp_Vacuum));
      end Shifting_Row;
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
            then M.Temperature_From_Enthalpy (Sp, N, Num (Row, "h_r"), V)
            else
              M.Temperature_From_Entropy
                (Sp, N, Num (Row, "s_r"), Num (Row, "p_ratio"), V));
      begin
         if Error.Kind = Success and then Fn = "mixture_cp_r" then
            Mixture_Properties (Sp, N, Num (Row, "t"));
         end if;
         return Observe (Error, V);
      end Mixture_Row;
      --  Invalid input: bad t, p_ratio, h_r, n length and a short work array.
      procedure Newton_Invalid
        (S : D.System; N, Work : in out Real_Array; O : Options);
      procedure Newton_Invalid
        (S : D.System; N, Work : in out Real_Array; O : Options)
      is
         R     : Equilibrium;
         Short : Real_Array (0 .. Work'Length - 2) := [others => 0.0];
         Cold  : constant Real_Array := N;
         E1    : constant Status :=
           NW.Equilibrium_Newton_TP (S, F.Nan, 1.0, O, N, Work, R);
         E2    : constant Status :=
           NW.Equilibrium_Newton_TP (S, 1.0E9, 1.0, O, N, Work, R);
         E3    : constant Status :=
           NW.Equilibrium_Newton_TP (S, 1500.0, 0.0, O, N, Work, R);
         E4    : constant Status :=
           NW.Equilibrium_Newton_HP (S, F.Nan, 1.0, 1500.0, O, N, Work, R);
         E5    : constant Status :=
           NW.Equilibrium_Newton_SP (S, 1.0, 1.0, 1.0, O, N, Work, R);
         E6    : constant Status :=
           NW.Equilibrium_Newton_TP (S, 1500.0, 1.0, O, N, Short, R);
      begin
         Assert (E1.Kind = Invalid_Input and then E1.Name = "t", "newton t");
         Assert
           (E2.Kind = Out_Of_Range and then E2.Name = "t", "newton range");
         Assert
           (E3.Kind = Invalid_Input and then E3.Name = "p_ratio",
            "newton p_ratio");
         Assert
           (E4.Kind = Invalid_Input and then E4.Name = "h_r", "newton h_r");
         Assert
           (E5.Kind = Out_Of_Range and then E5.Name = "t_start",
            "newton t_start");
         Assert
           (E6.Kind = Invalid_Input and then E6.Name = "work", "newton work");
         N := Cold;
      end Newton_Invalid;
      function Equilibrium_Row
        (Row : Fields; S : D.System; N, Work : in out Real_Array)
         return Observation;
      function Equilibrium_Row
        (Row : Fields; S : D.System; N, Work : in out Real_Array)
         return Observation
      is
         Variant : constant String := Field (Table, Row, "variant");
         Index   : constant String := Field (Table, Row, "index");
         Fn      : constant String := Field (Table, Row, "function");
         O       : constant Options :=
           (F.Sqrt (F.Epsilon), (if Variant = "max_iter_1" then 1 else 200));
         Result  : Equilibrium;
         P       : constant Real := Num (Row, "p_ratio");
         NN      : Real_Array renames
           N (0 .. N'Last - Boolean'Pos (Variant = "short_n"));
         WW      : Real_Array renames
           Work (0 .. Work'Last - Boolean'Pos (Variant = "short_work"));
      begin
         if (for some V of S.B.all => not F.Is_Finite (V) or else V < 0.0)
           or else (for all V of S.B.all => V = 0.0)
         then
            return Observe ((Invalid_Input, 1, 0, "b", ""), 0.0);
         elsif Variant = "short_formula" then
            return Observe ((Invalid_Input, 7, 0, "formula", ""), 0.0);
         end if;
         declare
            Error : constant Status :=
              (if Fn = "equilibrium_hp"
               then
                 HS.Equilibrium_HP (S, Num (Row, "h_r"), P, O, NN, WW, Result)
               elsif Fn = "equilibrium_sp"
               then
                 HS.Equilibrium_SP (S, Num (Row, "s_r"), P, O, NN, WW, Result)
               elsif Fn = "equilibrium_newton_hp"
               then
                 NW.Equilibrium_Newton_HP
                   (S,
                    Num (Row, "h_r"),
                    P,
                    Num (Row, "t_start"),
                    O,
                    NN,
                    WW,
                    Result)
               elsif Fn = "equilibrium_newton_sp"
               then
                 NW.Equilibrium_Newton_SP
                   (S,
                    Num (Row, "s_r"),
                    P,
                    Num (Row, "t_start"),
                    O,
                    NN,
                    WW,
                    Result)
               elsif Fn = "equilibrium_newton_tp"
               then
                 NW.Equilibrium_Newton_TP
                   (S, Num (Row, "t"), P, O, NN, WW, Result)
               else
                 E.Equilibrium_TP (S, Num (Row, "t"), P, O, NN, WW, Result));
         begin
            if Fn = "equilibrium_newton_tp" and then Index = "t" then
               Newton_Invalid (S, N, Work, O);
            end if;
            if Error.Kind /= Success then
               return Observe (Error, 0.0);
            elsif Index = "t" then
               return Observe (Error, Result.T);
            elsif Index = "n_total" then
               if Input (Row, "p_ratio") = "1.0"
                 and then Field (Table, Row, "function") = "equilibrium_tp"
                 and then Input (Row, "b") = "2.0,1.0"
                 and then Num (Row, "t") in 1500.0 | 3000.0 | 5000.0
               then
                  Verify (S, Num (Row, "t"), N);
               end if;
               return Observe (Error, Result.N_Total);
            else
               return
                 Observe
                   (Error,
                    N
                      (Split (Input (Row, "species"), ',').Find_Index
                         (Index (Index'First + 2 .. Index'Last))
                       - 1));
            end if;
         end;
      end Equilibrium_Row;
      function Derivative_Row
        (Row : Fields; S : D.System; N, Work : in out Real_Array)
         return Observation;
      function Derivative_Row
        (Row : Fields; S : D.System; N, Work : in out Real_Array)
         return Observation
      is
         Index  : constant String := Field (Table, Row, "index");
         Names  : constant Fields := Split (Input (Row, "species"), ',');
         O      : constant Options := (F.Sqrt (F.Epsilon), 200);
         P      : constant Real := Num (Row, "p_ratio");
         T      : constant Real := Num (Row, "t");
         Masses : Real_Array (0 .. Natural (Names.Length) - 1);
         Result : DV.Derivatives;
         Speed  : Real;
         Cold   : constant Real_Array := N;
      begin
         for J in Masses'Range loop
            for Raw of Species_Table.Rows loop
               if Field (Species_Table, Raw, "name") = Names.Element (J + 1)
               then
                  Masses (J) :=
                    Real (Number (Field (Species_Table, Raw, "molar_mass")));
               end if;
            end loop;
         end loop;
         --  Invalid input: a short work array and a bad molar mass list.
         declare
            Short : Real_Array (0 .. Work'Length - 2) := [others => 0.0];
            Bad   : constant Real_Array :=
              [for J in Masses'Range => (if J = 0 then 0.0 else 1.0)];
            E1    : constant Status :=
              DV.Equilibrium_Derivatives (S, T, P, O, N, Short, Result);
            E2    : constant Status :=
              DV.Equilibrium_Sound_Speed (S, T, P, Bad, O, N, Work, Speed);
         begin
            Assert
              (E1.Kind = Invalid_Input and then E1.Name = "work",
               "derivatives: short work");
            Assert
              (E2.Kind = Invalid_Input and then E2.Name = "molar_mass",
               "sound speed: bad molar mass");
            N := Cold;
         end;
         if Index = "sound_speed" then
            declare
               Error : constant Status :=
                 DV.Equilibrium_Sound_Speed
                   (S, T, P, Masses, O, N, Work, Speed);
            begin
               return Observe (Error, Speed);
            end;
         end if;
         declare
            Error : constant Status :=
              DV.Equilibrium_Derivatives (S, T, P, O, N, Work, Result);
         begin
            return
              Observe
                (Error,
                 (if Index = "cp_r"
                  then Result.Cp_R
                  elsif Index = "cv_r"
                  then Result.Cv_R
                  elsif Index = "dlnv_dlnt"
                  then Result.Dlnv_Dlnt
                  elsif Index = "dlnv_dlnp"
                  then Result.Dlnv_Dlnp
                  elsif Index = "gamma_s"
                  then Result.Gamma_S
                  else Result.Gamma));
         end;
      end Derivative_Row;
      function Flame_Row (Row : Fields; Sp : Thermo_Array) return Observation;
      function TP_Row (Row : Fields) return Observation;
      function TP_Row (Row : Fields) return Observation is
         Names      : constant Fields := Split (Input (Row, "species"), ',');
         Fn         : constant String := Field (Table, Row, "function");
         Is_Mixture : constant Boolean :=
           Fn (Fn'First) /= 'e' and then Fn /= "rocket_shifting";
         Is_Flame   : constant Boolean :=
           Fn
           in "mixture_u_r"
            | "flame_temperature_hp"
            | "flame_temperature_uv"
            | "flame_temperature_hp_loss"
            | "preheat_temperature_hp";
         Elements   : constant Fields :=
           Split ((if Is_Mixture then "X" else Input (Row, "elements")), ',');
         Count      : constant Natural := Natural (Names.Length);
         type Species_Array is
           array (Natural range <>) of aliased Species_Data;
         Objects    : Species_Array (0 .. Count - 1);
         Sp         : aliased Thermo_Array := [0 .. Count - 1 => null];
         B          : aliased constant Real_Array :=
           (if Is_Mixture then [0 => 1.0] else List (Input (Row, "b")));
         Formula    : aliased Real_Array :=
           [0 .. Count * Natural (Elements.Length) - 1 => 0.0];
         N          : Real_Array :=
           (if Is_Mixture and then not Is_Flame
            then List (Input (Row, "n"))
            else Real_Array'[Objects'Range => 0.0]);
         Work       :
           Real_Array
             (0
              .. (if Fn = "equilibrium_derivatives"
                  then DV.Equilibrium_Derivatives_Work_Len (B'Length, Count)
                  elsif Fn
                        in "equilibrium_newton_tp"
                         | "equilibrium_newton_hp"
                         | "equilibrium_newton_sp"
                  then NW.Equilibrium_Newton_Work_Len (B'Length, Count)
                  else E.Equilibrium_Work_Len (B'Length, Count))
                 - 1);
      begin
         for J in Objects'Range loop
            Objects (J) := Load (Names.Element (J + 1));
            Sp (J) := Objects (J)'Unchecked_Access;
         end loop;
         if Is_Flame then
            return Flame_Row (Row, Sp);
         elsif Fn in "frozen_gamma" | "frozen_sound_speed" | "rocket_frozen"
         then
            return Frozen_Row (Row, Sp, N);
         elsif Is_Mixture then
            return Mixture_Row (Row, Sp, N);
         end if;
         Fill_Formula (Names, Elements, Formula);
         if Fn = "rocket_shifting" then
            return
              Shifting_Row
                (Row,
                 (Sp'Unchecked_Access,
                  Formula'Unchecked_Access,
                  B'Unchecked_Access),
                 N,
                 Work);
         end if;
         if Fn = "equilibrium_derivatives" then
            return
              Derivative_Row
                (Row,
                 (Sp'Unchecked_Access,
                  Formula'Unchecked_Access,
                  B'Unchecked_Access),
                 N,
                 Work);
         end if;
         return
           Equilibrium_Row
             (Row,
              (Sp'Unchecked_Access,
               Formula'Unchecked_Access,
               B'Unchecked_Access),
              N,
              Work);
      end TP_Row;
      function Flame_Row (Row : Fields; Sp : Thermo_Array) return Observation
      is
         Fn : constant String := Field (Table, Row, "function");
         V  : Real;
         function Get (Key : String) return Real_Array
         is (List (Input (Row, Key)));
         S  : constant Status :=
           (if Fn = "mixture_u_r"
            then FL.Mixture_U_R (Sp, Get ("n"), Num (Row, "t"), V)
            elsif Fn = "flame_temperature_hp_loss"
            then
              FL.Flame_Temperature_HP_Loss
                (Sp,
                 Get ("reactants"),
                 Num (Row, "t_reactants"),
                 Get ("products"),
                 Num (Row, "heat_loss_r"),
                 V)
            elsif Fn = "preheat_temperature_hp"
            then
              FL.Preheat_Temperature_HP
                (Sp,
                 Get ("reactants"),
                 Get ("products"),
                 Num (Row, "t_flame"),
                 V)
            elsif Fn = "flame_temperature_uv"
            then
              FL.Flame_Temperature_UV
                (Sp,
                 Get ("reactants"),
                 Num (Row, "t_reactants"),
                 Get ("products"),
                 V)
            else
              FL.Flame_Temperature_HP
                (Sp,
                 Get ("reactants"),
                 Num (Row, "t_reactants"),
                 Get ("products"),
                 V));
      begin
         return Observe (S, V);
      end Flame_Row;
      procedure Flame_Properties;
      procedure Flame_Properties is
         X2                                   : aliased Species_Data :=
           Load ("X2");
         Y2                                   : aliased Species_Data :=
           Load ("Y2");
         X2Y                                  : aliased Species_Data :=
           Load ("X2Y");
         Sp                                   : constant Thermo_Array :=
           [X2'Unchecked_Access, Y2'Unchecked_Access, X2Y'Unchecked_Access];
         N, P                                 : Real_Array (0 .. 2);
         V, U, H0, Hp, U0, Up, Last_H, Last_U : Real;
         Bound                                : constant Real :=
           256.0 * F.Epsilon;
         procedure Good (S : Status);
         procedure Good (S : Status) is
         begin
            Assert (S.Kind = Success, Error_Text (S));
         end Good;
      begin
         --  Relative bound for both precisions; all inputs are exact.
         for Mode in 0 .. 2 loop
            N :=
              (case Mode is
                 when 1      => [2.0, 2.0, 0.0],
                 when 2      => [2.0, 0.5, 0.0],
                 when others => [2.0, 1.0, 0.0]);
            P :=
              (case Mode is
                 when 1      => [0.0, 1.0, 2.0],
                 when 2      => [1.0, 0.0, 1.0],
                 when others => [0.0, 0.0, 2.0]);
            Last_H := 0.0;
            Last_U := 0.0;
            for T of Real_Array'[350.0, 600.0] loop
               Good (FL.Flame_Temperature_HP (Sp, N, T, P, V));
               Good (FL.Flame_Temperature_UV (Sp, N, T, P, U));
               Good (M.Mixture_H_R (Sp, N, T, H0));
               Good (M.Mixture_H_R (Sp, P, V, Hp));
               Good (FL.Mixture_U_R (Sp, N, T, U0));
               Good (FL.Mixture_U_R (Sp, P, U, Up));
               Assert (abs (Hp - H0) <= Bound * abs H0, "H balance");
               Assert (abs (Up - U0) <= Bound * abs U0, "U balance");
               Assert (U > V and V > Last_H and U > Last_U, "hotter flame");
               Assert (U0 = H0 - (N (0) + N (1) + N (2)) * T, "U order");
               Last_H := V;
               Last_U := U;
            end loop;
         end loop;
      end Flame_Properties;
      procedure Flame_Boundaries;
      procedure Flame_Boundaries is
         X2   : aliased Species_Data := Load ("X2");
         Sp   : constant Thermo_Array := [0 => X2'Unchecked_Access];
         None : constant Real_Array (1 .. 0) := [];
         N    : constant Real_Array := [0 => 1.0];
         V    : Real;
         procedure Bad (S : Status; Kind : Status_Kind; Name : String);
         procedure Bad (S : Status; Kind : Status_Kind; Name : String) is
         begin
            Assert (S.Kind = Kind and then S.Name = Name, "flame " & Name);
         end Bad;
      begin
         for Mode in 0 .. 1 loop
            declare
               function Solve
                 (N : Real_Array; T : Real; P : Real_Array) return Status
               is (if Mode = 0
                   then FL.Flame_Temperature_HP (Sp, N, T, P, V)
                   else FL.Flame_Temperature_UV (Sp, N, T, P, V));
            begin
               Bad (Solve (None, F.Nan, None), Invalid_Input, "reactants");
               Bad (Solve (N, 100.0, None), Out_Of_Range, "t_reactants");
               Bad (Solve (N, 300.0, None), Invalid_Input, "products");
               Assert
                 (Solve (N, 6000.0, [1.0 / 1024.0]).Kind = No_Solution,
                  "range");
               for T of Real_Array'[200.0, 6000.0] loop
                  Assert
                    (Solve (N, T, N).Kind = Success and then V = T,
                     "flame endpoint");
               end loop;
            end;
         end loop;
         Bad
           (FL.Explosion_Pressure_Ratio (None, 0.0, None, 0.0, V),
            Invalid_Input,
            "reactants");
         Bad
           (FL.Explosion_Pressure_Ratio (N, 300.0, [-1.0], 0.0, V),
            Invalid_Input,
            "products");
         Bad
           (FL.Explosion_Pressure_Ratio (N, 300.0, N, F.Nan, V),
            Invalid_Input,
            "t_products");
      end Flame_Boundaries;
      function Reaction_Row (Row : Fields) return Observation;
      function Reaction_Row (Row : Fields) return Observation is
         Fn      : constant String := Field (Table, Row, "function");
         Index   : constant String := Field (Table, Row, "index");
         Names   : constant Fields := Split (Input (Row, "species"), ',');
         Nu      : constant Real_Array :=
           (if Fn = "element_totals" then [] else List (Input (Row, "nu")));
         Count   : constant Natural := Natural (Names.Length);
         type Species_Array is
           array (Natural range <>) of aliased Species_Data;
         Objects : Species_Array (0 .. Count - 1);
         Sp      : aliased Thermo_Array := [0 .. Count - 1 => null];
         V       : Real := 0.0;
      begin
         for J in Objects'Range loop
            Objects (J) := Load (Names.Element (J + 1));
            Sp (J) := Objects (J)'Unchecked_Access;
         end loop;
         if Fn = "element_totals" then
            declare
               Elements : constant Fields :=
                 Split (Input (Row, "elements"), ',');
               Formula  : Real_Array :=
                 [0 .. Count * Natural (Elements.Length) - 1 => 0.0];
               B        : Real_Array (0 .. Natural (Elements.Length) - 1);
               function Compute return Status;
               function Compute return Status is
               begin
                  Fill_Formula (Names, Elements, Formula);
                  return
                    RX.Element_Totals (Formula, List (Input (Row, "n")), B);
               end Compute;
               S        : constant Status := Compute;
            begin

               for K in B'Range loop
                  if Index'Length > 2
                    and then Elements.Element (K + 1)
                             = Index (Index'First + 2 .. Index'Last)
                  then
                     V := B (K);
                  end if;
               end loop;
               return Observe (S, V);
            end;
         else
            declare
               S : constant Status :=
                 (if Fn = "reaction_h_r"
                  then RX.Reaction_H_R (Sp, Nu, Num (Row, "t"), V)
                  else RX.Reaction_Ln_Kp (Sp, Nu, Num (Row, "t"), V));
            begin
               return Observe (S, V);
            end;
         end if;
      end Reaction_Row;
      function Ratio_Row (Row : Fields) return Observation;
      function Ratio_Row (Row : Fields) return Observation is
         Val : constant Real_Array := List (Input (Row, "valence"));
         Fu  : constant Real_Array := List (Input (Row, "fuel"));
         Ox  : constant Real_Array := List (Input (Row, "oxidizer"));
         V   : Real := 0.0;
         S   : constant Status :=
           (if Field (Table, Row, "function") = "equivalence_ratio"
            then RX.Equivalence_Ratio (Val, Fu, Ox, Num (Row, "ratio"), V)
            else RX.Stoichiometric_Ratio (Val, Fu, Ox, V));
      begin
         return Observe (S, V);
      end Ratio_Row;
      function Gamma_Row (Row : Fields) return Observation;
      function Gamma_Row (Row : Fields) return Observation is
         Fn : constant String := Field (Table, Row, "function");
         G  : constant Real := Num (Row, "gamma");
         V  : Real := 0.0;
         S  : constant Status :=
           (if Fn = "characteristic_velocity"
            then
              RG.Characteristic_Velocity
                (G, Num (Row, "r_specific"), Num (Row, "t_c"), V)
            elsif Fn = "thrust_coefficient"
            then
              RG.Thrust_Coefficient
                (G,
                 Num (Row, "pe_pc"),
                 Num (Row, "pa_pc"),
                 Num (Row, "area_ratio"),
                 V)
            elsif Fn = "exhaust_velocity"
            then
              RG.Exhaust_Velocity
                (G,
                 Num (Row, "r_specific"),
                 Num (Row, "t_c"),
                 Num (Row, "pe_pc"),
                 V)
            elsif Fn = "area_ratio_from_mach"
            then RG.Area_Ratio_From_Mach (G, Num (Row, "mach"), V)
            elsif Fn = "pressure_ratio_from_mach"
            then RG.Pressure_Ratio_From_Mach (G, Num (Row, "mach"), V)
            elsif Fn = "mach_from_area_ratio"
            then
              RG.Mach_From_Area_Ratio
                (G, Num (Row, "area_ratio"), Num (Row, "supersonic") /= 0.0, V)
            else RG.Mach_From_Shock_Pressure_Ratio (G, Num (Row, "p2_p1"), V));
      begin
         return Observe (S, V);
      end Gamma_Row;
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
         elsif Fn = "explosion_pressure_ratio" then
            declare
               V : Real;
               S : constant Status :=
                 FL.Explosion_Pressure_Ratio
                   (List (Input (Row, "reactants")),
                    Num (Row, "t_reactants"),
                    List (Input (Row, "products")),
                    Num (Row, "t_products"),
                    V);
            begin
               return Observe (S, V);
            end;
         end if;
         if Fn
            in "characteristic_velocity"
             | "thrust_coefficient"
             | "exhaust_velocity"
             | "area_ratio_from_mach"
             | "pressure_ratio_from_mach"
             | "mach_from_area_ratio"
             | "mach_from_shock_pressure_ratio"
         then
            return Gamma_Row (Row);
         elsif Fn in "element_totals" | "reaction_h_r" | "reaction_ln_kp" then
            return Reaction_Row (Row);
         elsif Fn in "stoichiometric_ratio" | "equivalence_ratio" then
            return Ratio_Row (Row);
         end if;
         return TP_Row (Row);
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
         Sp     : aliased constant Thermo_Array :=
           [0 => Object'Unchecked_Access];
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
      procedure Reaction_Properties;
      procedure Reaction_Properties is
         X                                          : aliased Species_Data :=
           Load ("X2");
         Y                                          : aliased Species_Data :=
           Load ("Y2");
         P                                          : aliased Species_Data :=
           Load ("X2Y");
         Sp                                         : constant Thermo_Array :=
           [X'Unchecked_Access, Y'Unchecked_Access, P'Unchecked_Access];
         Nu                                         : constant Real_Array :=
           [-2.0, -1.0, 2.0];
         Reverse_Nu                                 : constant Real_Array :=
           [2.0, 1.0, -2.0];
         Forward, Back, Above, Below, H, Ratio, Phi : Real;
         Formula                                    : Real_Array (0 .. 5);
         Reactants, Products                        : Real_Array (0 .. 1);
         procedure Good (S : Status);
         procedure Good (S : Status) is
         begin
            Assert (S.Kind = Success, Error_Text (S));
         end Good;
      begin
         for T of Real_Array'[350.0, 1500.0, 4200.0] loop
            Good (RX.Reaction_Ln_Kp (Sp, Nu, T, Forward));
            Good (RX.Reaction_Ln_Kp (Sp, Reverse_Nu, T, Back));
            Assert (Forward + Back = 0.0, "reverse reaction");
         end loop;
         Good (RX.Reaction_Ln_Kp (Sp, Nu, 1501.0, Above));
         Good (RX.Reaction_Ln_Kp (Sp, Nu, 1499.0, Below));
         Good (RX.Reaction_H_R (Sp, Nu, 1500.0, H));
         Assert
           (abs ((Above - Below) / 2.0 - H / (1500.0 * 1500.0))
            <= (512.0 * F.Epsilon + 0.000001) * abs (H / (1500.0 * 1500.0)),
            "van t Hoff");
         Good
           (RX.Stoichiometric_Ratio
              ([1.0, -2.0, 0.0], [2.5, 0.25, 0.0], [0.125, 2.0, 7.5], Ratio));
         Good
           (RX.Equivalence_Ratio
              ([1.0, -2.0, 0.0],
               [2.5, 0.25, 0.0],
               [0.125, 2.0, 7.5],
               Ratio,
               Phi));
         Assert (Phi = 1.0, "stoichiometric equivalence");
         Fill_Formula (Split ("X2,Y2,X2Y", ','), Split ("X,Y", ','), Formula);
         Good (RX.Element_Totals (Formula, [2.0, 1.0, 0.0], Reactants));
         Good (RX.Element_Totals (Formula, [0.0, 0.0, 2.0], Products));
         Assert (Reactants = Products, "element balance");
      end Reaction_Properties;
      procedure Reaction_Boundaries;
      procedure Reaction_Boundaries is
         V : Real;
         B : Real_Array := [1.0, 1.0];
         procedure Bad (S : Status; Name : String);
         procedure Bad (S : Status; Name : String) is
         begin
            Assert
              (S.Kind = Invalid_Input and then S.Name = Name,
               "reaction validation: " & Name);
         end Bad;
      begin
         Bad (RX.Element_Totals ([F.Nan], [-1.0], B), "n");
         Assert
           (RX.Element_Totals ([], [], B).Kind = Success
            and then B = [0.0, 0.0],
            "empty species totals");
         Bad (RX.Stoichiometric_Ratio ([F.Nan], [], [], V), "fuel");
         Bad (RX.Stoichiometric_Ratio ([F.Nan], [1.0], [], V), "oxidizer");
         Bad
           (RX.Stoichiometric_Ratio ([F.Nan], [F.Nan], [F.Nan], V), "valence");
         Bad (RX.Stoichiometric_Ratio ([1.0], [F.Nan], [F.Nan], V), "fuel");
         Bad (RX.Stoichiometric_Ratio ([1.0], [1.0], [F.Nan], V), "oxidizer");
         Assert
           (RX.Equivalence_Ratio ([1.0], [0.0], [0.0], F.Nan, V).Kind
            = No_Solution
            and then V = 0.0,
            "no stoichiometric solution before ratio");
         Bad (RX.Equivalence_Ratio ([1.0], [1.0], [-1.0], F.Nan, V), "ratio");
         Bad (RX.Reaction_H_R ([], [F.Nan], 0.0, V), "nu");
         Bad (RX.Reaction_Ln_Kp ([], [F.Nan], 0.0, V), "nu");
         Bad (RX.Reaction_Ln_Kc ([], [], 0.0, 0.0, V), "p_ref");
         Bad (RX.Arrhenius_Rate (0.0, F.Nan, F.Nan, 0.0, V), "a");
         Bad (RX.Arrhenius_Rate (1.0, F.Nan, F.Nan, 0.0, V), "b");
         Bad (RX.Arrhenius_Rate (1.0, 0.0, F.Nan, 0.0, V), "ea_r");
         Bad (RX.Arrhenius_Rate (1.0, 0.0, 0.0, 0.0, V), "t");
         Bad (RX.Reverse_Rate_Constant (-1.0, F.Nan, V), "kf");
         Bad (RX.Reverse_Rate_Constant (1.0, F.Nan, V), "ln_kc");
         Bad (RX.Rate_Of_Progress (-1.0, -1.0, [], [], V), "kf");
         Bad (RX.Rate_Of_Progress (1.0, -1.0, [], [], V), "kr");
         Bad (RX.Rate_Of_Progress (1.0, 1.0, [], [1.0], V), "conc");
         Bad (RX.Rate_Of_Progress (1.0, 1.0, [-1.0], [F.Nan], V), "conc");
         Bad (RX.Rate_Of_Progress (1.0, 1.0, [1.0], [F.Nan], V), "nu");
      end Reaction_Boundaries;
      procedure Run is
      begin
         if Names'Length > 0 and then Names (Names'First) = 's' then
            Reaction_Properties;
            Reaction_Boundaries;
            Weighted_Trace;
            Dense_Properties;
            Finishing_Limit;
            Flame_Boundaries;
            Flame_Properties;
         end if;
         for Name of Split (Names, ',') loop
            Replay (Table, Name, Real'Machine_Mantissa, Evaluate'Access);
         end loop;
      end Run;
   end Checks;
   Core_Names : constant String :=
     "solve_dense,equilibrium_work_len,equilibrium_tp,equilibrium_hp,"
     & "equilibrium_sp,mixture_cp_r,mixture_h_r,mixture_s_r,"
     & "temperature_from_enthalpy,temperature_from_entropy,mixture_u_r,"
     & "flame_temperature_hp,flame_temperature_uv,explosion_pressure_ratio,"
     & "element_totals,stoichiometric_ratio,equivalence_ratio,"
     & "reaction_h_r,reaction_ln_kp,characteristic_velocity,"
     & "thrust_coefficient,exhaust_velocity,area_ratio_from_mach,"
     & "pressure_ratio_from_mach,mach_from_area_ratio,frozen_gamma,"
     & "frozen_sound_speed,rocket_frozen,rocket_shifting";
   package Single is new
     Checks (Float, "tests/fixtures/cases_f32.tsv", Core_Names);
   package Double is new
     Checks (Long_Float, "tests/fixtures/cases.tsv", Core_Names);
   Loss_Names : constant String :=
     "flame_temperature_hp_loss,preheat_temperature_hp";
   package Loss_Single is new
     Checks (Float, "tests/data/flameloss_f32.tsv", Loss_Names);
   package Loss_Double is new
     Checks (Long_Float, "tests/data/flameloss.tsv", Loss_Names);
   package Derivative_Double is new
     Checks
       (Long_Float,
        "tests/data/equilibrium_derivatives.tsv",
        "equilibrium_derivatives");
   package Newton_Double is new
     Checks
       (Long_Float,
        "tests/data/equilibrium_newton.tsv",
        "equilibrium_newton_tp,equilibrium_newton_hp,equilibrium_newton_sp");

   --  Replay of tests/data/equilibrium_condensed.tsv: gases X and Y with
   --  zero Gibbs value and a solid X with Gibbs value gc, at 1000 K.
   procedure Condensed_Replay;
   procedure Condensed_Replay is
      package D is new Numerics (Long_Float);
      use D;
      type Constant_Species is new Thermo with record
         G : Long_Float;
      end record;
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Long_Float);
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Long_Float) is
         pragma Unreferenced (S);
      begin
         Lo := 200.0;
         Hi := 6000.0;
      end Bounds;
      function Gibbs
        (S : Thermo'Class; T : Long_Float; V : out Long_Float) return Status;
      function Gibbs
        (S : Thermo'Class; T : Long_Float; V : out Long_Float) return Status
      is
         pragma Unreferenced (T);
      begin
         V := Constant_Species (S).G;
         return (Success, 0, 0, "", "");
      end Gibbs;
      package C is new
        Ricemath_Combustion_Equilibrium_Condensed
          (Long_Float,
           D,
           Bounds,
           Gibbs);
      Table   : constant Fixture_Table :=
        Read ("tests/data/equilibrium_condensed.tsv");
      Formula : aliased constant Real_Array := [1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
   begin
      Assert (not Table.Rows.Is_Empty, "condensed rows");
      for Row of Table.Rows loop
         declare
            Gc    : constant Long_Float := Number (Field (Table, Row, "gc"));
            Bx    : constant Long_Float := Number (Field (Table, Row, "bx"));
            By    : constant Long_Float := Number (Field (Table, Row, "by"));
            Tol   : constant Long_Float :=
              Number (Field (Table, Row, "tol64"));
            X     : aliased Constant_Species := (G => 0.0);
            Y     : aliased Constant_Species := (G => 0.0);
            Solid : aliased Constant_Species := (G => Gc);
            Sp    : aliased constant Thermo_Array :=
              [X'Unchecked_Access, Y'Unchecked_Access, Solid'Unchecked_Access];
            B     : aliased constant Real_Array := [Bx, By];
            S     : constant System :=
              (Sp'Unchecked_Access,
               Formula'Unchecked_Access,
               B'Unchecked_Access);
            O     : constant Options := (1.0E-9, 200);
            Work  :
              Real_Array (0 .. C.Equilibrium_Condensed_Work_Len (2, 3) - 1);
         begin
            for Warm in Boolean loop
               declare
                  N     : Real_Array (0 .. 2) :=
                    (if Warm then [Bx, By, 10.0 * Bx] else [0.0, 0.0, 0.0]);
                  R     : Equilibrium;
                  E     : constant Status :=
                    C.Equilibrium_Condensed_TP
                      (S,
                       2,
                       1000.0,
                       Number (Field (Table, Row, "p")),
                       O,
                       N,
                       Work,
                       R);
                  Bound : constant Long_Float := 1.0E-8 * (Bx + By);
               begin
                  Assert (E.Kind = Success, "condensed: " & Error_Text (E));
                  Assert
                    (abs (N (0) - Number (Field (Table, Row, "nx"))) <= Bound,
                     "condensed nx");
                  Assert (abs (N (1) - By) <= Bound, "condensed ny");
                  Assert
                    (abs (N (2) - Number (Field (Table, Row, "nc"))) <= Bound,
                     "condensed nc");
                  Assert
                    (abs (R.N_Total - N (0) - N (1)) <= Bound, "gas total");
                  Assert (Tol > 0.0, "tolerance column");
               end;
            end loop;
         end;
      end loop;
      --  Invalid input: gas count, temperature, work length.
      declare
         X    : aliased Constant_Species := (G => 0.0);
         Sp   : aliased constant Thermo_Array := [0 => X'Unchecked_Access];
         F1   : aliased constant Real_Array := [0 => 1.0];
         B    : aliased constant Real_Array := [0 => 1.0];
         S    : constant System :=
           (Sp'Unchecked_Access, F1'Unchecked_Access, B'Unchecked_Access);
         O    : constant Options := (1.0E-9, 200);
         N    : Real_Array := [0 => 0.0];
         Work : Real_Array (0 .. C.Equilibrium_Condensed_Work_Len (1, 1) - 1);
         R    : Equilibrium;
         E1   : constant Status :=
           C.Equilibrium_Condensed_TP (S, 0, 1000.0, 1.0, O, N, Work, R);
         E2   : constant Status :=
           C.Equilibrium_Condensed_TP (S, 1, 9.0E9, 1.0, O, N, Work, R);
         E3   : constant Status :=
           C.Equilibrium_Condensed_TP
             (S, 1, 1000.0, 1.0, O, N, Work (0 .. 3), R);
      begin
         Assert
           (E1.Kind = Invalid_Input and then E1.Name = "gas_species",
            "condensed gas_species");
         Assert (E2.Kind = Out_Of_Range, "condensed range");
         Assert
           (E3.Kind = Invalid_Input and then E3.Name = "work",
            "condensed work");
      end;
   end Condensed_Replay;
   procedure Run is
   begin
      Condensed_Replay;
      Newton_Double.Run;
      Derivative_Double.Run;
      Double.Run;
      Single.Run;
      Loss_Double.Run;
      Loss_Single.Run;
   end Run;
end Solver_Tests;

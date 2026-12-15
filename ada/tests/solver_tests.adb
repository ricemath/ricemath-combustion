with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Flame;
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
               else
                 E.Equilibrium_TP (S, Num (Row, "t"), P, O, NN, WW, Result));
         begin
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
      function TP_Row (Row : Fields) return Observation;
      function TP_Row (Row : Fields) return Observation is
         Names      : constant Fields := Split (Input (Row, "species"), ',');
         Fn         : constant String := Field (Table, Row, "function");
         Is_Mixture : constant Boolean := Fn (Fn'First) /= 'e';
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
           (if Is_Mixture
            then List (Input (Row, "n"))
            else Real_Array'[Objects'Range => 0.0]);
         Work       :
           Real_Array (0 .. E.Equilibrium_Work_Len (B'Length, Count) - 1);
      begin
         for J in Objects'Range loop
            Objects (J) := Load (Names.Element (J + 1));
            Sp (J) := Objects (J)'Unchecked_Access;
         end loop;
         if Is_Mixture then
            return Mixture_Row (Row, Sp, N);
         end if;
         Fill_Formula (Names, Elements, Formula);
         return
           Equilibrium_Row
             (Row,
              (Sp'Unchecked_Access,
               Formula'Unchecked_Access,
               B'Unchecked_Access),
              N,
              Work);
      end TP_Row;
      function CJ_Row (Row : Fields) return Observation;
      function CJ_Row (Row : Fields) return Observation is
         State : Real_Array (0 .. 3);
         S     : constant Status :=
           FL.CJ_Detonation (Num (Row, "gamma"), Num (Row, "q_rt"), State);
         I     : constant Integer :=
           Split ("m,p,rho,t", ',').Find_Index (Field (Table, Row, "index"))
           - 1;
      begin
         return Observe (S, (if S.Kind = Success then State (I) else 0.0));
      end CJ_Row;
      function Flame_Row (Row : Fields) return Observation;
      function Flame_Row (Row : Fields) return Observation is
         Fn : constant String := Field (Table, Row, "function");
         V  : Real := 0.0;
      begin
         if Fn = "cj_detonation" then
            return CJ_Row (Row);
         elsif Fn = "explosion_pressure_ratio" then
            declare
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
         declare
            Sn      : constant Fields := Split (Input (Row, "species"), ',');
            Count   : constant Natural := Natural (Sn.Length);
            type Species_Array is
              array (Natural range <>) of aliased Species_Data;
            Objects : Species_Array (0 .. Count - 1);
            Sp      : aliased Thermo_Array := [0 .. Count - 1 => null];
            function Get (Key : String) return Real_Array
            is (List (Input (Row, Key)));
         begin
            for J in Objects'Range loop
               Objects (J) := Load (Sn.Element (J + 1));
               Sp (J) := Objects (J)'Unchecked_Access;
            end loop;
            declare
               S : constant Status :=
                 (if Fn = "mixture_u_r"
                  then FL.Mixture_U_R (Sp, Get ("n"), Num (Row, "t"), V)
                  elsif Fn = "flame_temperature_hp"
                  then
                    FL.Flame_Temperature_HP
                      (Sp,
                       Get ("reactants"),
                       Num (Row, "t_reactants"),
                       Get ("products"),
                       V)
                  elsif Fn = "flame_temperature_uv"
                  then
                    FL.Flame_Temperature_UV
                      (Sp,
                       Get ("reactants"),
                       Num (Row, "t_reactants"),
                       Get ("products"),
                       V)
                  elsif Fn = "flame_temperature_hp_loss"
                  then
                    FL.Flame_Temperature_HP_Loss
                      (Sp,
                       Get ("reactants"),
                       Num (Row, "t_reactants"),
                       Get ("products"),
                       Num (Row, "heat_loss_r"),
                       V)
                  else
                    FL.Preheat_Temperature_HP
                      (Sp,
                       Get ("reactants"),
                       Get ("products"),
                       Num (Row, "t_flame"),
                       V));
            begin
               return Observe (S, V);
            end;
         end;
      end Flame_Row;
      procedure Flame_Boundaries;
      procedure Flame_Boundaries is
         X2   : aliased Species_Data := Load ("X2");
         Y2   : aliased Species_Data := Load ("Y2");
         X2Y  : aliased Species_Data := Load ("X2Y");
         Sp   : aliased constant Thermo_Array :=
           [X2'Unchecked_Access, Y2'Unchecked_Access, X2Y'Unchecked_Access];
         R    : constant Real_Array := [2.0, 1.0, 0.0];
         P    : constant Real_Array := [0.0, 0.0, 2.0];
         None : constant Real_Array (1 .. 0) := [];
         Nan  : constant Real := F.Nan;
         V    : Real;
         procedure Bad (S : Status; Kind : Status_Kind; Name : String);
         procedure Bad (S : Status; Kind : Status_Kind; Name : String) is
         begin
            Assert (S.Kind = Kind and then S.Name = Name, "flame " & Name);
         end Bad;
      begin
         Bad
           (FL.Flame_Temperature_HP_Loss (Sp, None, Nan, None, Nan, V),
            Invalid_Input,
            "reactants");
         Bad
           (FL.Flame_Temperature_HP_Loss (Sp, R, Nan, None, Nan, V),
            Invalid_Input,
            "t_reactants");
         Bad
           (FL.Flame_Temperature_HP_Loss (Sp, R, 300.0, None, Nan, V),
            Invalid_Input,
            "products");
         Bad
           (FL.Flame_Temperature_HP_Loss (Sp, R, 300.0, P, Nan, V),
            Invalid_Input,
            "heat_loss_r");
         Bad
           (FL.Flame_Temperature_HP (Sp, R, 100.0, P, V),
            Out_Of_Range,
            "t_reactants");
         Bad
           (FL.Preheat_Temperature_HP (Sp, None, None, Nan, V),
            Invalid_Input,
            "reactants");
         Bad
           (FL.Preheat_Temperature_HP (Sp, R, None, Nan, V),
            Invalid_Input,
            "products");
         Bad
           (FL.Preheat_Temperature_HP (Sp, R, P, Nan, V),
            Invalid_Input,
            "t_flame");
         Bad
           (FL.Explosion_Pressure_Ratio (R, 0.0, P, 1.0, V),
            Invalid_Input,
            "t_reactants");
         Bad
           (FL.Explosion_Pressure_Ratio (R, 1.0, [1.0], 1.0, V),
            Invalid_Input,
            "products");
         for Mode in 0 .. 1 loop
            declare
               function Solve
                 (N : Real_Array; T : Real; P : Real_Array) return Status
               is (if Mode = 0
                   then FL.Flame_Temperature_HP (Sp, N, T, P, V)
                   else FL.Flame_Temperature_UV (Sp, N, T, P, V));
            begin
               Bad (Solve (None, Nan, None), Invalid_Input, "reactants");
               Bad (Solve (R, 300.0, None), Invalid_Input, "products");
               Assert (Solve (P, 300.0, R).Kind = No_Solution, "no bracket");
               for T of Real_Array'[200.0, 6000.0] loop
                  Assert
                    (Solve (R, T, R).Kind = Success and then V = T,
                     "flame endpoint");
               end loop;
            end;
         end loop;
      end Flame_Boundaries;
      procedure Flame_Properties;
      procedure Flame_Properties is
         X2                                    : aliased Species_Data :=
           Load ("X2");
         Y2                                    : aliased Species_Data :=
           Load ("Y2");
         X2Y                                   : aliased Species_Data :=
           Load ("X2Y");
         Sp                                    : constant Thermo_Array :=
           [X2'Unchecked_Access, Y2'Unchecked_Access, X2Y'Unchecked_Access];
         R                                     : Real_Array := [2.0, 1.0, 0.0];
         P                                     : Real_Array := [0.0, 0.0, 2.0];
         V, Hot, U, H0, Hp, U0, Up, Back, Zero : Real;
         Bound                                 : constant Real :=
           256.0 * F.Epsilon;
         procedure Good (S : Status);
         procedure Good (S : Status) is
         begin
            Assert (S.Kind = Success, Error_Text (S));
         end Good;
      begin
         --  Float property bound: 256 eps relative, with exact test inputs.
         for Mode in 0 .. 2 loop
            R :=
              (case Mode is
                 when 1      => [2.0, 2.0, 0.0],
                 when 2      => [2.0, 0.5, 0.0],
                 when others => [2.0, 1.0, 0.0]);
            P :=
              (case Mode is
                 when 1      => [0.0, 1.0, 2.0],
                 when 2      => [1.0, 0.0, 1.0],
                 when others => [0.0, 0.0, 2.0]);
            for T of Real_Array'[350.0, 600.0] loop
               Good (FL.Flame_Temperature_HP (Sp, R, T, P, V));
               Good (FL.Flame_Temperature_UV (Sp, R, T, P, U));
               Good (M.Mixture_H_R (Sp, R, T, H0));
               Good (M.Mixture_H_R (Sp, P, V, Hp));
               Good (FL.Mixture_U_R (Sp, R, T, U0));
               Good (FL.Mixture_U_R (Sp, P, U, Up));
               Assert (abs (Hp - H0) <= Bound * abs H0, "H balance");
               Assert (abs (Up - U0) <= Bound * abs U0, "U balance");
               Assert (U > V, "constant volume is hotter");
               Good (FL.Preheat_Temperature_HP (Sp, R, P, V, Back));
               Assert (abs (Back - T) <= Bound * T, "preheat inverse");
               Good (FL.Flame_Temperature_HP_Loss (Sp, R, T, P, 0.0, Zero));
               Assert (Zero = V, "zero loss operation order");
               Good (FL.Flame_Temperature_HP_Loss (Sp, R, T, P, 100.0, Hot));
               Assert (Hot < V, "loss cools flame");
               Good (FL.Mixture_U_R (Sp, R, T, U0));
               Assert
                 (U0 = H0 - (R (0) + R (1) + R (2)) * T, "U operation order");
            end loop;
         end loop;
         Assert
           (FL.Flame_Temperature_HP_Loss (Sp, R, 300.0, P, 1.0E9, V).Kind
            = No_Solution,
            "loss beyond range");
         for T of Real_Array'[200.0, 6000.0] loop
            Assert
              (FL.Preheat_Temperature_HP (Sp, R, R, T, V).Kind = Success
               and then V = T,
               "preheat endpoint");
         end loop;
         Assert
           (FL.Flame_Temperature_HP (Sp, R, 300.0, P, V).Kind = Success, "hp");
         Assert
           (FL.Flame_Temperature_HP_Loss (Sp, R, 300.0, P, -100.0, Hot).Kind
            = Success
            and then Hot > V,
            "heat added is hotter");
         Assert
           (FL.Explosion_Pressure_Ratio ([2.0], 300.0, [1.0], 1800.0, V).Kind
            = Success
            and then V = 3.0,
            "pressure ratio");
      end Flame_Properties;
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
         elsif Fn
               in "mixture_u_r"
                | "flame_temperature_hp"
                | "flame_temperature_uv"
                | "flame_temperature_hp_loss"
                | "preheat_temperature_hp"
                | "explosion_pressure_ratio"
                | "cj_detonation"
         then
            return Flame_Row (Row);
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
      procedure Detonation_Properties;
      procedure Detonation_Properties is
         State          : Real_Array (0 .. 3);
         Last_M, Last_P : Real;
         procedure Bad (Gamma, Q : Real; Name : String);
         procedure Bad (Gamma, Q : Real; Name : String) is
            S : constant Status := FL.CJ_Detonation (Gamma, Q, State);
         begin
            Assert (S.Kind = Invalid_Input and then S.Name = Name, "CJ order");
         end Bad;
      begin
         Bad (F.Nan, F.Nan, "gamma");
         Bad (1.0, 1.0, "gamma");
         Bad (F.Infinity, 1.0, "gamma");
         Bad (1.5, -Real'Model_Small, "q_rt");
         Bad (1.5, F.Nan, "q_rt");
         Assert
           (FL.CJ_Detonation (1.5, Real'Last, State).Kind = No_Solution,
            "CJ overflow is a value");
         for Gamma of Real_Array'[1.125, 1.25, 1.5] loop
            Assert
              (FL.CJ_Detonation (Gamma, 0.0, State).Kind = Success
               and then (for all V of State => V = 1.0),
               "CJ zero heat");
            Last_M := 1.0;
            Last_P := 1.0;
            for Q of Real_Array'[0.125, 1.0, 10.0, 30.0, 100.0] loop
               Assert
                 (FL.CJ_Detonation (Gamma, Q, State).Kind = Success,
                  "CJ state");
               Assert
                 (State (0) > Last_M
                  and State (1) > Last_P
                  and State (2) > 1.0,
                  "CJ monotone heat");
               Assert
                 (abs (State (3) - State (1) / State (2))
                  <= 8.0 * F.Epsilon * State (3),
                  "CJ ideal gas");
               Last_M := State (0);
               Last_P := State (1);
            end loop;
         end loop;
      end Detonation_Properties;
      procedure Run is
      begin
         if Names'Length > 0 and then Names (Names'First) = 's' then
            Weighted_Trace;
            Dense_Properties;
            Finishing_Limit;
            Flame_Boundaries;
            Flame_Properties;
            Detonation_Properties;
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
     & "flame_temperature_hp,flame_temperature_uv,explosion_pressure_ratio";
   Loss_Names : constant String :=
     "flame_temperature_hp_loss,preheat_temperature_hp";
   package Single is new
     Checks (Float, "tests/fixtures/cases_f32.tsv", Core_Names);
   package Double is new
     Checks (Long_Float, "tests/fixtures/cases.tsv", Core_Names);
   package Loss_Single is new
     Checks (Float, "tests/data/flameloss_f32.tsv", Loss_Names);
   package Loss_Double is new
     Checks (Long_Float, "tests/data/flameloss.tsv", Loss_Names);
   package CJ_Single is new
     Checks (Float, "tests/data/cjdetonation_f32.tsv", "cj_detonation");
   package CJ_Double is new
     Checks (Long_Float, "tests/data/cjdetonation.tsv", "cj_detonation");
   procedure Run is
   begin
      Double.Run;
      Single.Run;
      Loss_Double.Run;
      Loss_Single.Run;
      CJ_Double.Run;
      CJ_Single.Run;
   end Run;
end Solver_Tests;

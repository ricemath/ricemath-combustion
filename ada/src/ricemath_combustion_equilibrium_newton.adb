with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Equilibrium_TP;

package body Ricemath_Combustion_Equilibrium_Newton is
   use Ricemath_Combustion;
   use Data;
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   package L is new Ricemath_Combustion_Linalg (Real, Data);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   Cold_C64  : constant Long_Float := 0.1;
   Trace_C64 : constant Long_Float := 1.0E-8;
   Floor_C64 : constant Long_Float := 9.2103404;
   type Mode_Kind is (Mode_TP, Mode_HP, Mode_SP);
   function Ok return Status
   is (Success, 0, 0, "", "");
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Equilibrium_Newton_Work_Len
     (Elements, Species : Natural) return Natural
   is ((Elements + 2) * (Elements + 2) + (Elements + 2) + 2 * Species);

   function Init (N : Real_Array; Logs : out Real_Array) return Real;
   function Init (N : Real_Array; Logs : out Real_Array) return Real is
      Warm  : constant Boolean :=
        (for all V of N => F.Is_Finite (V) and then V > 0.0);
      Total : Real := 0.0;
      Count : Real := 0.0;
      Cold  : Real;
   begin
      for V of N loop
         if Warm then
            Total := Total + V;
         end if;
         Count := Count + 1.0;
      end loop;
      if not Warm then
         Total := Real (Cold_C64);
      end if;
      Cold := F.Ln (Total / Count);
      for J in 0 .. N'Length - 1 loop
         Logs (Logs'First + J) :=
           (if Warm then F.Ln (N (N'First + J)) else Cold);
      end loop;
      return F.Ln (Total);
   end Init;

   --  Gibbs, enthalpy and heat capacity of species J at T, in units of R.
   function Props
     (S : Data.System; J : Natural; T : Real; G, H, Cp : out Real)
      return Status;
   function Props
     (S : Data.System; J : Natural; T : Real; G, H, Cp : out Real)
      return Status
   is
      Sp : Data.Thermo'Class renames S.Species (S.Species'First + J).all;
   begin
      declare
         Error : constant Status := G_RT (Sp, T, G);
      begin
         if Error.Kind /= Success then
            return Error;
         end if;
      end;
      declare
         Error : constant Status := H_RT (Sp, T, H);
      begin
         if Error.Kind /= Success then
            return Error;
         end if;
      end;
      declare
         Error : constant Status := Cp_R (Sp, T, Cp);
      begin
         return Error;
      end;
   end Props;

   --  Fills the (e+2) square matrix A and the right side R.
   function Assemble
     (S         : Data.System;
      Mode      : Mode_Kind;
      Target, T : Real;
      Lnp       : Real;
      Logs      : Real_Array;
      Total     : Real;
      A, R      : out Real_Array) return Status;
   function Assemble
     (S         : Data.System;
      Mode      : Mode_Kind;
      Target, T : Real;
      Lnp       : Real;
      Logs      : Real_Array;
      Total     : Real;
      A, R      : out Real_Array) return Status
   is
      Elements : constant Natural := S.B'Length;
      M        : constant Natural := Elements + 2;
      Count    : constant Natural := Logs'Length;
      Sum_H    : Real := 0.0;
      Sum_S    : Real := 0.0;
      Cp_F     : Real := 0.0;
      Mu_Sum   : Real := 0.0;
      Exp_T    : constant Real := F.Exp (Total);
      G, H, Cp : Real;
   begin
      A := [others => 0.0];
      R := [others => 0.0];
      for J in 0 .. Count - 1 loop
         declare
            Error : constant Status := Props (S, J, T, G, H, Cp);
         begin
            if Error.Kind /= Success then
               return Error;
            end if;
         end;
         declare
            Nj : constant Real := F.Exp (Logs (Logs'First + J));
            Mu : constant Real := G + Logs (Logs'First + J) - Total + Lnp;
            function Factor (K : Natural) return Real
            is (if K < Elements
                then S.Formula (S.Formula'First + K * Count + J)
                elsif K = Elements
                then 1.0
                else H);
            C  : Real;
         begin
            Sum_H := Sum_H + Nj * H;
            Sum_S := Sum_S + Nj * (H - Mu);
            Cp_F := Cp_F + Nj * Cp;
            for K in 0 .. Elements loop
               C := Factor (K);
               for Col in 0 .. M - 1 loop
                  A (A'First + K * M + Col) :=
                    A (A'First + K * M + Col) + C * Factor (Col) * Nj;
               end loop;
               R (R'First + K) :=
                 R (R'First + K)
                 + (if K < Elements then -(C * Nj) else -Nj)
                 + C * Nj * Mu;
            end loop;
            if Mode /= Mode_TP then
               C := (if Mode = Mode_SP then H - Mu else H);
               for Col in 0 .. M - 1 loop
                  A (A'First + (M - 1) * M + Col) :=
                    A (A'First + (M - 1) * M + Col) + C * Factor (Col) * Nj;
               end loop;
               Mu_Sum := Mu_Sum + C * Nj * Mu;
            end if;
         end;
      end loop;
      for K in 0 .. Elements - 1 loop
         R (R'First + K) := R (R'First + K) + S.B (S.B'First + K);
      end loop;
      R (R'First + Elements) := R (R'First + Elements) + Exp_T;
      A (A'First + Elements * M + Elements) :=
        A (A'First + Elements * M + Elements) - Exp_T;
      case Mode is
         when Mode_TP =>
            R (R'First + M - 1) := 0.0;
            A (A'First + (M - 1) * M + M - 1) := 1.0;

         when Mode_HP =>
            R (R'First + M - 1) := Target / T - Sum_H + Mu_Sum;
            A (A'First + (M - 1) * M + M - 1) :=
              A (A'First + (M - 1) * M + M - 1) + Cp_F;

         when Mode_SP =>
            R (R'First + M - 1) := Target - Sum_S + Mu_Sum;
            A (A'First + (M - 1) * M + M - 1) :=
              A (A'First + (M - 1) * M + M - 1) + Cp_F;
      end case;
      return Ok;
   end Assemble;

   procedure Step_Factor
     (Logs, Steps : Real_Array;
      Total       : Real;
      Dln, Dlt    : Real;
      Lam         : out Real;
      Full        : out Boolean);
   procedure Step_Factor
     (Logs, Steps : Real_Array;
      Total       : Real;
      Dln, Dlt    : Real;
      Lam         : out Real;
      Full        : out Boolean)
   is
      Big                  : Real := Real'Max (5.0 * abs Dln, 5.0 * abs Dlt);
      Lam2                 : Real := 1.0;
      Trace                : constant Real := F.Ln (Real (Trace_C64));
      Frac, Dj, Next, Lam1 : Real;
   begin
      for J in 0 .. Logs'Length - 1 loop
         Frac := Logs (Logs'First + J) - Total;
         Dj := Steps (Steps'First + J);
         if Frac > Trace then
            Big := Real'Max (Big, abs Dj);
         elsif Dj - Dln > 0.0 then
            Next := abs ((-Frac - Real (Floor_C64)) / (Dj - Dln));
            Lam2 := Real'Min (Lam2, Next);
         end if;
      end loop;
      Lam1 := (if Big > 2.0 then 2.0 / Big else 1.0);
      Lam := Real'Min (Lam1, Lam2);
      Full := Lam2 >= Lam1 and Big <= 2.0;
   end Step_Factor;

   function Check_Args
     (System  : Data.System;
      T_Name  : String;
      T0      : Real;
      P_Ratio : Real;
      Options : Data.Options;
      N, Work : Data.Real_Array) return Status;
   function Check_Args
     (System  : Data.System;
      T_Name  : String;
      T0      : Real;
      P_Ratio : Real;
      Options : Data.Options;
      N, Work : Data.Real_Array) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
      Lo, Hi   : Real;
      Ranged   : constant Status :=
        E.Search_Range (System.Species.all, Lo, Hi);
   begin
      if Ranged.Kind /= Success then
         return Ranged;
      elsif not F.Is_Finite (T0) or else T0 <= 0.0 then
         return Invalid (T_Name, "must be finite and greater than 0");
      elsif T0 < Lo or else T0 > Hi then
         return (Out_Of_Range, T_Name'Length, 0, T_Name, "");
      elsif not F.Is_Finite (P_Ratio) or else P_Ratio <= 0.0 then
         return Invalid ("p_ratio", "must be finite and greater than 0");
      end if;
      if not F.Is_Finite (Options.Tol)
        or else Options.Tol <= 0.0
        or else Options.Tol >= 1.0
      then
         return
           Invalid ("tol", "must be finite, greater than 0 and less than 1");
      elsif Options.Max_Iter = 0 then
         return Invalid ("max_iter", "must be at least 1");
      elsif N'Length /= Count then
         return Invalid ("n", "must have one value for each species");
      elsif Work'Length < Equilibrium_Newton_Work_Len (Elements, Count) then
         return Invalid ("work", "shorter than equilibrium_newton_work_len");
      end if;
      return Ok;
   end Check_Args;

   --  Newton direction for each species into N; R holds the solved system.
   function Directions
     (System        : Data.System;
      T, Lnp, Total : Real;
      Dln, Dlt      : Real;
      Logs, R       : Real_Array;
      N             : in out Real_Array) return Status;
   function Directions
     (System        : Data.System;
      T, Lnp, Total : Real;
      Dln, Dlt      : Real;
      Logs, R       : Real_Array;
      N             : in out Real_Array) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
   begin
      for J in 0 .. Count - 1 loop
         declare
            Sum      : Real := 0.0;
            G, H, Cp : Real;
            Error    : constant Status := Props (System, J, T, G, H, Cp);
         begin
            if Error.Kind /= Success then
               return Error;
            end if;
            for I in 0 .. Elements - 1 loop
               Sum :=
                 Sum
                 + System.Formula (System.Formula'First + I * Count + J)
                   * R (R'First + I);
            end loop;
            N (N'First + J) :=
              -(G + Logs (Logs'First + J) - Total + Lnp) + Sum + Dln + H * Dlt;
         end;
      end loop;
      return Ok;
   end Directions;

   --  Largest relative change, used for the convergence test.
   function Change_Size
     (Logs, N : Real_Array; Total, Dln, Dlt : Real) return Real;
   function Change_Size
     (Logs, N : Real_Array; Total, Dln, Dlt : Real) return Real
   is
      Trace      : constant Real := F.Ln (Real (Trace_C64));
      Size       : Real := Real'Max (abs Dln, abs Dlt);
      Frac, Term : Real;
   begin
      for J in 0 .. Logs'Length - 1 loop
         Frac := Logs (Logs'First + J) - Total;
         Term := abs N (N'First + J);
         if not (Frac > Trace) then
            Term := F.Exp (Frac) * Term;
         end if;
         Size := Real'Max (Size, Term);
      end loop;
      return Size;
   end Change_Size;

   function Solve
     (System  : Data.System;
      Mode    : Mode_Kind;
      Target  : Real;
      T_Name  : String;
      T0      : Real;
      P_Ratio : Real;
      Options : Data.Options;
      N, Work : in out Data.Real_Array;
      Result  : out Data.Equilibrium) return Status;
   function Solve
     (System  : Data.System;
      Mode    : Mode_Kind;
      Target  : Real;
      T_Name  : String;
      T0      : Real;
      P_Ratio : Real;
      Options : Data.Options;
      N, Work : in out Data.Real_Array;
      Result  : out Data.Equilibrium) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
      M        : constant Natural := Elements + 2;
      Lo, Hi   : Real;
      Ranged   : constant Status :=
        E.Search_Range (System.Species.all, Lo, Hi);
   begin
      Result := (T0, 0.0, 0);
      declare
         Check : constant Status :=
           Check_Args (System, T_Name, T0, P_Ratio, Options, N, Work);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      if Ranged.Kind /= Success then
         return Ranged;
      end if;
      declare
         First           : constant Natural := Work'First;
         R0              : constant Natural := First + M * M;
         L0              : constant Natural := R0 + M;
         A               : Real_Array renames Work (First .. R0 - 1);
         R               : Real_Array renames Work (R0 .. L0 - 1);
         Logs            : Real_Array renames Work (L0 .. L0 + Count - 1);
         Lnp             : constant Real := F.Ln (P_Ratio);
         Total           : Real := Init (N, Logs);
         T               : Real := T0;
         Finishing, Full : Boolean := False;
         Lam, Dln, Dlt   : Real;
         Size            : Real;
      begin
         for It in Iteration_Count range 1 .. Options.Max_Iter loop
            declare
               Error : constant Status :=
                 Assemble (System, Mode, Target, T, Lnp, Logs, Total, A, R);
            begin
               if Error.Kind /= Success then
                  return Error;
               end if;
            end;
            declare
               Error : constant Status := L.Solve_Dense (M, A, R);
            begin
               if Error.Kind /= Success then
                  return Error;
               end if;
            end;
            Dln := R (R0 + M - 2);
            Dlt := R (R0 + M - 1);
            declare
               Error : constant Status :=
                 Directions (System, T, Lnp, Total, Dln, Dlt, Logs, R, N);
            begin
               if Error.Kind /= Success then
                  return Error;
               end if;
            end;
            Step_Factor (Logs, N, Total, Dln, Dlt, Lam, Full);
            for J in 0 .. Count - 1 loop
               Logs (L0 + J) := Logs (L0 + J) + Lam * N (N'First + J);
            end loop;
            Total := Total + Lam * Dln;
            T := T * F.Exp (Lam * Dlt);
            T := Real'Min (Real'Max (T, Lo), Hi);
            if Finishing then
               Result := (T, 0.0, It);
               for J in 0 .. Count - 1 loop
                  N (N'First + J) := F.Exp (Logs (L0 + J));
                  Result.N_Total := Result.N_Total + N (N'First + J);
               end loop;
               return Ok;
            end if;
            Size := Change_Size (Logs, N, Total, Dln, Dlt);
            Finishing := Full and then Size <= Options.Tol;
         end loop;
      end;
      return (No_Convergence, 0, 0, "", "", Options.Max_Iter);
   end Solve;

   function Equilibrium_Newton_TP
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Data.Equilibrium) return Status
   is (Solve
         (System, Mode_TP, 0.0, "t", T, P_Ratio, Options, N, Work, Result));

   function Equilibrium_Newton_HP
     (System       : Data.System;
      H_R, P_Ratio : Real;
      T_Start      : Real;
      Options      : Data.Options;
      N, Work      : in out Data.Real_Array;
      Result       : out Data.Equilibrium) return Status is
   begin
      if not F.Is_Finite (H_R) then
         Result := (T_Start, 0.0, 0);
         return Invalid ("h_r", "must be finite");
      end if;
      return
        Solve
          (System,
           Mode_HP,
           H_R,
           "t_start",
           T_Start,
           P_Ratio,
           Options,
           N,
           Work,
           Result);
   end Equilibrium_Newton_HP;

   function Equilibrium_Newton_SP
     (System       : Data.System;
      S_R, P_Ratio : Real;
      T_Start      : Real;
      Options      : Data.Options;
      N, Work      : in out Data.Real_Array;
      Result       : out Data.Equilibrium) return Status is
   begin
      if not F.Is_Finite (S_R) then
         Result := (T_Start, 0.0, 0);
         return Invalid ("s_r", "must be finite");
      end if;
      return
        Solve
          (System,
           Mode_SP,
           S_R,
           "t_start",
           T_Start,
           P_Ratio,
           Options,
           N,
           Work,
           Result);
   end Equilibrium_Newton_SP;
end Ricemath_Combustion_Equilibrium_Newton;

with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;

package body Ricemath_Combustion_Equilibrium_TP is
   use Ricemath_Combustion;
   use Data;
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   package L is new Ricemath_Combustion_Linalg (Real, Data);
   Cold_C64  : constant Long_Float := 0.1;
   Trace_C64 : constant Long_Float := 1.0E-8;
   Floor_C64 : constant Long_Float := 9.2103404;
   function Equilibrium_Work_Len (Elements, Species : Natural) return Natural
   is ((Elements + 1) * (Elements + 2) + 2 * Species);
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Check
     (S : Data.System; T, P : Real; O : Options; N, W : Real_Array)
      return Status;
   function Check
     (S : Data.System; T, P : Real; O : Options; N, W : Real_Array)
      return Status
   is
      Lo   : Real := -Real'Last;
      Hi   : Real := Real'Last;
      A, B : Real;
   begin
      for Sp of S.Species.all loop
         T_Range (Sp.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if S.Species'Length = 0 or else not (Lo < Hi) then
         declare
            Reason : constant String :=
              "the temperature ranges of the species do not overlap";
         begin
            return (No_Solution, 0, Reason'Length, "", Reason);
         end;
      elsif not F.Is_Finite (T) or else T <= 0.0 then
         return Invalid ("t", "must be finite and greater than 0");
      elsif T < Lo or else T > Hi then
         return (Out_Of_Range, 1, 0, "t", "");
      elsif not F.Is_Finite (P) or else P <= 0.0 then
         return Invalid ("p_ratio", "must be finite and greater than 0");
      elsif not F.Is_Finite (O.Tol) or else O.Tol <= 0.0 or else O.Tol >= 1.0
      then
         return
           Invalid ("tol", "must be finite, greater than 0 and less than 1");
      elsif O.Max_Iter = 0 then
         return Invalid ("max_iter", "must be at least 1");
      elsif N'Length /= S.Species'Length then
         return Invalid ("n", "must have one value for each species");
      elsif W'Length < Equilibrium_Work_Len (S.B'Length, S.Species'Length) then
         return Invalid ("work", "shorter than equilibrium_work_len");
      end if;
      return (Success, 0, 0, "", "");
   end Check;
   function Init (N : Real_Array; Logs : out Real_Array) return Real is
      Warm  : constant Boolean :=
        (for all V of N => F.Is_Finite (V) and then V > 0.0);
      Total : Real := 0.0;
      Count : Real := 0.0;
      Cold  : Real;
   begin
      for V of N loop
         Total := Total + V;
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
   function Assemble
     (S        : Data.System;
      Logs, G  : Real_Array;
      Total, P : Real;
      A, R     : out Real_Array;
      Steps    : out Real_Array) return Status;
   function Init (N : Real_Array; Logs : out Real_Array) return Real is
      Warm  : constant Boolean :=
        (for all V of N => F.Is_Finite (V) and then V > 0.0);
      Total : Real := 0.0;
      Count : Real := 0.0;
      Cold  : Real;
   begin
      for V of N loop
         Total := Total + V;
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
   function Assemble
     (S        : Data.System;
      Logs, G  : Real_Array;
      Total, P : Real;
      A, R     : out Real_Array;
      Steps    : out Real_Array) return Status;
   function Assemble
     (S        : Data.System;
      Logs, G  : Real_Array;
      Total, P : Real;
      A, R     : out Real_Array;
      Steps    : out Real_Array) return Status;
   function Init (N : Real_Array; Logs : out Real_Array) return Real is
      Warm  : constant Boolean :=
        (for all V of N => F.Is_Finite (V) and then V > 0.0);
      Total : Real := 0.0;
      Count : Real := 0.0;
      Cold  : Real;
   begin
      for V of N loop
         Total := Total + V;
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
   function Assemble
     (S        : Data.System;
      Logs, G  : Real_Array;
      Total, P : Real;
      A, R     : out Real_Array;
      Steps    : out Real_Array) return Status
   is
      E                          : constant Natural := S.B'Length;
      M                          : constant Natural := E + 1;
      function Atom (J, K : Natural) return Real
      is (if K = E
          then 1.0
          else S.Formula (S.Formula'First + K * Logs'Length + J));
      function Mu (J : Natural) return Real
      is (G (G'First + J) + Logs (Logs'First + J) - Total + P);
      Sum, An, Amu, Nj, Ak, Base : Real;
   begin
      for K in 0 .. E loop
         for I in 0 .. E loop
            Sum := 0.0;
            for J in 0 .. Logs'Length - 1 loop
               Sum :=
                 Sum
                 + Atom (J, K) * Atom (J, I) * F.Exp (Logs (Logs'First + J));
            end loop;
            A (A'First + K * M + I) :=
              (if K = E and I = E then Sum - F.Exp (Total) else Sum);
         end loop;
         An := 0.0;
         Amu := 0.0;
         for J in 0 .. Logs'Length - 1 loop
            Nj := F.Exp (Logs (Logs'First + J));
            Ak := Atom (J, K);
            An := An + Ak * Nj;
            Amu := Amu + Ak * Nj * Mu (J);
         end loop;
         Base := (if K = E then F.Exp (Total) else S.B (S.B'First + K));
         R (R'First + K) := Base - An + Amu;
      end loop;
      declare
         Error : constant Status := L.Solve_Dense (M, A, R);
      begin
         if Error.Kind /= Success then
            return Error;
         end if;
      end;
      declare
      begin
         for J in 0 .. Logs'Length - 1 loop
            Sum := 0.0;
            for I in 0 .. E - 1 loop
               Sum := Sum + Atom (J, I) * R (R'First + I);
            end loop;
            Steps (Steps'First + J) := -Mu (J) + Sum + R (R'Last);
         end loop;
      end;
      return (Success, 0, 0, "", "");
   end Assemble;
   procedure Factor
     (Logs, Steps : Real_Array;
      Total, Dln  : Real;
      Lam         : out Real;
      Full        : out Boolean);
   procedure Factor
     (Logs, Steps : Real_Array;
      Total, Dln  : Real;
      Lam         : out Real;
      Full        : out Boolean)
   is
      Big                  : Real := 5.0 * abs Dln;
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
   end Factor;
   function Size (Logs, Steps : Real_Array; Total, Dln : Real) return Real is
      Value      : Real := abs Dln;
      Frac, Term : Real;
   begin
      for J in 0 .. Logs'Length - 1 loop
         Frac := Logs (Logs'First + J) - Total;
         Term := abs Steps (Steps'First + J);
         if not (Frac > F.Ln (Real (Trace_C64))) then
            Term := F.Exp (Frac) * Term;
         end if;
         Value := Real'Max (Value, Term);
      end loop;
      return Value;
   end Size;
   function Equilibrium_TP
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Real_Array;
      Result     : out Equilibrium) return Status;
   function Size (Logs, Steps : Real_Array; Total, Dln : Real) return Real is
      Value      : Real := abs Dln;
      Frac, Term : Real;
   begin
      for J in 0 .. Logs'Length - 1 loop
         Frac := Logs (Logs'First + J) - Total;
         Term := abs Steps (Steps'First + J);
         if not (Frac > F.Ln (Real (Trace_C64))) then
            Term := F.Exp (Frac) * Term;
         end if;
         Value := Real'Max (Value, Term);
      end loop;
      return Value;
   end Size;
   function Equilibrium_TP
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Real_Array;
      Result     : out Equilibrium) return Status
   is
      Checked : constant Status :=
        Check (System, T, P_Ratio, Options, N, Work);
      M       : constant Natural := System.B'Length + 1;
      First   : constant Natural := Work'First;
      R0      : constant Natural := First + M * M;
      L0      : constant Natural := R0 + M;
      G0      : constant Natural := L0 + N'Length;
   begin
      Result := (T, 0.0, 0);
      if Checked.Kind /= Success then
         return Checked;
      end if;
      declare
         A               : Real_Array renames Work (First .. R0 - 1);
         R               : Real_Array renames Work (R0 .. L0 - 1);
         Logs            : Real_Array renames Work (L0 .. G0 - 1);
         G               : Real_Array renames Work (G0 .. G0 + N'Length - 1);
         Total, Dln, Lam : Real;
         Full, Finishing : Boolean := False;
      begin
         for J in 0 .. N'Length - 1 loop
            declare
               Error : constant Status :=
                 G_RT
                   (System.Species (System.Species'First + J).all,
                    T,
                    G (G0 + J));
            begin
               if Error.Kind /= Success then
                  return Error;
               end if;
            end;
         end loop;
         Total := Init (N, Logs);
         for It in Iteration_Count range 1 .. Options.Max_Iter loop
            declare
               Error : constant Status :=
                 Assemble (System, Logs, G, Total, F.Ln (P_Ratio), A, R, N);
            begin
               if Error.Kind /= Success then
                  return Error;
               end if;
            end;
            Dln := R (R'Last);
            Factor (Logs, N, Total, Dln, Lam, Full);
            for J in 0 .. N'Length - 1 loop
               Logs (L0 + J) := Logs (L0 + J) + Lam * N (N'First + J);
            end loop;
            Total := Total + Lam * Dln;
            if Finishing then
               Result := (T, 0.0, It);
               for J in 0 .. N'Length - 1 loop
                  N (N'First + J) := F.Exp (Logs (L0 + J));
                  Result.N_Total := Result.N_Total + N (N'First + J);
               end loop;
               return (Success, 0, 0, "", "");
            end if;
            Finishing :=
              Full and then Size (Logs, N, Total, Dln) <= Options.Tol;
         end loop;
      end;
      return (No_Convergence, 0, 0, "", "", Options.Max_Iter);
   end Equilibrium_TP;
end Ricemath_Combustion_Equilibrium_TP;

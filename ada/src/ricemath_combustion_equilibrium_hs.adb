with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;

package body Ricemath_Combustion_Equilibrium_HS is
   use Ricemath_Combustion;
   use Data;
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   package M is new
     Ricemath_Combustion_Mixture (Real, Data, T_Range, H_RT, H_RT, S_R);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   function Add (A, B : Iteration_Count) return Iteration_Count
   is (if A > Iteration_Count'Last - B then Iteration_Count'Last else A + B);
   function Check
     (S         : Data.System;
      Target, P : Real;
      O         : Options;
      N, W      : Real_Array;
      Entropy   : Boolean;
      Lo, Hi    : out Real) return Status;
   function Check
     (S         : Data.System;
      Target, P : Real;
      O         : Options;
      N, W      : Real_Array;
      Entropy   : Boolean;
      Lo, Hi    : out Real) return Status
   is
      A, B : Real;
   begin
      Lo := -Real'Last;
      Hi := Real'Last;
      if not F.Is_Finite (Target) then
         return
           R.Invalid ((if Entropy then "s_r" else "h_r"), "must be finite");
      elsif not F.Is_Finite (P) or else P <= 0.0 then
         return R.Invalid ("p_ratio", "must be finite and greater than 0");
      elsif not F.Is_Finite (O.Tol) or else O.Tol <= 0.0 or else O.Tol >= 1.0
      then
         return
           R.Invalid ("tol", "must be finite, greater than 0 and less than 1");
      elsif O.Max_Iter = 0 then
         return R.Invalid ("max_iter", "must be at least 1");
      elsif N'Length /= S.Species'Length then
         return R.Invalid ("n", "must have one value for each species");
      elsif W'Length < E.Equilibrium_Work_Len (S.B'Length, S.Species'Length)
      then
         return R.Invalid ("work", "shorter than equilibrium_work_len");
      end if;
      for Sp of S.Species.all loop
         T_Range (Sp.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if S.Species'Length = 0 or else not (Lo < Hi) then
         return
           R.Missing ("the temperature ranges of the species do not overlap");
      end if;
      return (Success, 0, 0, "", "");
   end Check;
   procedure Recover (Elements : Natural; N : out Real_Array; W : Real_Array);
   procedure Recover (Elements : Natural; N : out Real_Array; W : Real_Array)
   is
      Offset : constant Natural := (Elements + 1) * (Elements + 2);
   begin
      for J in N'Range loop
         N (J) := F.Exp (W (W'First + Offset + J - N'First));
      end loop;
   end Recover;
   function Equilibrate
     (S                : Data.System;
      T, P             : Real;
      Primary, Relaxed : Options;
      Has_Previous     : Boolean;
      Previous         : Real;
      N, W             : in out Real_Array;
      Result           : out Equilibrium) return Status;
   function Equilibrate
     (S                : Data.System;
      T, P             : Real;
      Primary, Relaxed : Options;
      Has_Previous     : Boolean;
      Previous         : Real;
      N, W             : in out Real_Array;
      Result           : out Equilibrium) return Status
   is
      function Retry return Status;
      function Retry return Status is
         Error : constant Status :=
           E.Equilibrium_TP (S, T, P, Primary, N, W, Result);
      begin
         if R.Numerical (Error) then
            N := [others => 0.0];
            return E.Equilibrium_TP (S, T, P, Primary, N, W, Result);
         end if;
         return Error;
      end Retry;
      function Restore (Restored : out Equilibrium) return Status;
      function Restore (Restored : out Equilibrium) return Status is
      begin
         Recover (S.B'Length, N, W);
         return E.Equilibrium_TP (S, Previous, P, Relaxed, N, W, Restored);
      end Restore;
      Initial  : constant Status := Retry;
      function Relax return Status;
      function Relax return Status is
         Restored : Equilibrium;
         Error    : constant Status := Restore (Restored);
      begin
         if Error.Kind /= Success then
            return Error;
         end if;
         declare
            Last : constant Status :=
              E.Equilibrium_TP (S, T, P, Relaxed, N, W, Result);
         begin
            if Last.Kind = Success then
               Result.Iterations :=
                 Add (Result.Iterations, Restored.Iterations);
            end if;
            return Last;
         end;
      end Relax;
      Error    : constant Status :=
        (if Has_Previous and then Initial.Kind = No_Convergence
         then Relax
         else Initial);
      Restored : Equilibrium;
   begin
      if Has_Previous and then R.Numerical (Error) then
         declare
            Last : constant Status := Restore (Restored);
         begin
            if Last.Kind /= Success then
               return Last;
            end if;
         end;
      end if;
      return Error;
   end Equilibrate;
   function Solve
     (S         : Data.System;
      Target, P : Real;
      O         : Options;
      N, W      : in out Real_Array;
      Entropy   : Boolean;
      Result    : out Equilibrium) return Status;
   function Solve
     (S         : Data.System;
      Target, P : Real;
      O         : Options;
      N, W      : in out Real_Array;
      Entropy   : Boolean;
      Result    : out Equilibrium) return Status
   is
      Lo, Hi, T    : Real;
      Error        : constant Status :=
        Check (S, Target, P, O, N, W, Entropy, Lo, Hi);
      Internal     : constant Options :=
        (Real'Max (O.Tol, 64.0 * F.Epsilon), Add (O.Max_Iter, O.Max_Iter));
      Relaxed      : constant Options :=
        (Real'Max (O.Tol, 64.0 * F.Sqrt (F.Epsilon)), Internal.Max_Iter);
      Iterations   : Iteration_Count := 0;
      Has_Previous : Boolean := False;
      Previous     : Real := 0.0;
      function Evaluate (Temp : Real; V : out Real) return Status;
      function Evaluate (Temp : Real; V : out Real) return Status is
         State : Equilibrium;
         Error : constant Status :=
           Equilibrate
             (S,
              Temp,
              P,
              Internal,
              Relaxed,
              Has_Previous,
              Previous,
              N,
              W,
              State);
      begin
         V := 0.0;
         if Error.Kind /= Success then
            return Error;
         end if;
         Iterations := Add (Iterations, State.Iterations);
         Previous := Temp;
         Has_Previous := True;
         declare
            Last : constant Status :=
              (if Entropy
               then M.Mixture_S_R (S.Species.all, N, Temp, P, V)
               else M.Mixture_H_R (S.Species.all, N, Temp, V));
         begin
            V := V - Target;
            return Last;
         end;
      end Evaluate;
   begin
      Result := (0.0, 0.0, 0);
      if Error.Kind /= Success then
         return Error;
      end if;
      declare
         Root_Error : constant Status :=
           R.Temperature_Root (Evaluate'Access, Lo, Hi, T);
      begin
         if Root_Error.Kind /= Success then
            return Root_Error;
         end if;
      end;
      declare
         Last : constant Status :=
           Equilibrate
             (S, T, P, O, Relaxed, Has_Previous, Previous, N, W, Result);
      begin
         if Last.Kind = Success then
            Result.T := T;
            Result.Iterations := Add (Iterations, Result.Iterations);
         end if;
         return Last;
      end;
   end Solve;
   function Equilibrium_HP
     (System       : Data.System;
      H_R, P_Ratio : Real;
      Options      : Data.Options;
      N, Work      : in out Real_Array;
      Result       : out Equilibrium) return Status
   is (Solve (System, H_R, P_Ratio, Options, N, Work, False, Result));
   function Equilibrium_SP
     (System       : Data.System;
      S_R, P_Ratio : Real;
      Options      : Data.Options;
      N, Work      : in out Real_Array;
      Result       : out Equilibrium) return Status
   is (Solve (System, S_R, P_Ratio, Options, N, Work, True, Result));
end Ricemath_Combustion_Equilibrium_HS;

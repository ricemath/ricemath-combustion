with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;

package body Ricemath_Combustion_Equilibrium_HS is
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   package M is new
     Ricemath_Combustion_Mixture (Real, Data, T_Range, H_RT, H_RT, S_R);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   function Add (A, B : Iteration_Count) return Iteration_Count
   is (if A > Iteration_Count'Last - B then Iteration_Count'Last else A + B);
   function At_T
     (S                : Data.System;
      T, P             : Real;
      Primary, Relaxed : Options;
      Last_T           : Real;
      N, W             : in out Real_Array;
      Result           : out Equilibrium) return Status;
   function At_T
     (S                : Data.System;
      T, P             : Real;
      Primary, Relaxed : Options;
      Last_T           : Real;
      N, W             : in out Real_Array;
      Result           : out Equilibrium) return Status
   is
      --  Try warm, cold, restored, relaxed, then restore before failure.
      Stage                                  : Natural := 0;
      Failed                                 : Status_Kind := Singular;
      Failed_Iterations, Restored_Iterations : Iteration_Count := 0;
      Offset                                 : constant Natural :=
        (S.B'Length + 1) * (S.B'Length + 2);
   begin
      loop
         if Stage = 1 then
            N := [others => 0.0];
         elsif Stage in 2 | 4 then
            for J in N'Range loop
               N (J) := F.Exp (W (W'First + Offset + J - N'First));
            end loop;
         end if;
         declare
            Error : constant Status :=
              E.Equilibrium_TP
                (S,
                 (if Stage in 2 | 4 then Last_T else T),
                 P,
                 (if Stage < 2 then Primary else Relaxed),
                 N,
                 W,
                 Result);
         begin
            if Error.Kind = Success then
               case Stage is
                  when 2      =>
                     Restored_Iterations := Result.Iterations;
                     Stage := 3;

                  when 4      =>
                     return
                       (if Failed = Singular
                        then (Singular, 0, 0, "", "")
                        else
                          (No_Convergence, 0, 0, "", "", Failed_Iterations));

                  when others =>
                     Result.Iterations :=
                       Add (Result.Iterations, Restored_Iterations);
                     return Error;
               end case;
            elsif not R.Numerical (Error) or else Stage in 2 | 4 then
               return Error;
            elsif Stage = 0 then
               Stage := 1;
            elsif Last_T = 0.0 then
               return Error;
            else
               Failed := Error.Kind;
               if Error.Kind = No_Convergence then
                  Failed_Iterations := Error.Iterations;
               end if;
               Stage :=
                 (if Stage = 1 and Failed = No_Convergence then 2 else 4);
            end if;
         end;
      end loop;
   end At_T;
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
      Lo, Hi, T         : Real;
      Error             : constant Status :=
        (if not F.Is_Finite (Target)
         then R.Invalid ((if Entropy then "s_r" else "h_r"), "must be finite")
         else E.Check_Inputs (S, P, O, N, W));
      Internal, Relaxed : Options;
      Iterations        : Iteration_Count := 0;
      Last_T            : Real := 0.0;
      function Evaluate (Temp : Real; V : out Real) return Status;
      function Evaluate (Temp : Real; V : out Real) return Status is
         State : Equilibrium;
         Error : constant Status :=
           At_T (S, Temp, P, Internal, Relaxed, Last_T, N, W, State);
      begin
         V := 0.0;
         if Error.Kind /= Success then
            return Error;
         end if;
         Iterations := Add (Iterations, State.Iterations);
         Last_T := Temp;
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
         Range_Error : constant Status :=
           E.Search_Range (S.Species.all, Lo, Hi);
      begin
         if Range_Error.Kind /= Success then
            return Range_Error;
         end if;
      end;
      Internal :=
        (Real'Max (O.Tol, 64.0 * F.Epsilon), Add (O.Max_Iter, O.Max_Iter));
      Relaxed :=
        (Real'Max (O.Tol, 64.0 * F.Sqrt (F.Epsilon)), Internal.Max_Iter);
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
           At_T (S, T, P, O, Relaxed, Last_T, N, W, Result);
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

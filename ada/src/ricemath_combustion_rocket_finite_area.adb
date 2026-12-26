with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;
with Ricemath_Combustion_Equilibrium_HS;
with Ricemath_Combustion_Rocket_Frozen;

package body Ricemath_Combustion_Rocket_Finite_Area is
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   package M is new
     Ricemath_Combustion_Mixture (Real, Data, T_Range, H_RT, H_RT, S_R);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   package HS is new
     Ricemath_Combustion_Equilibrium_HS (Real, Data, T_Range, G_RT, H_RT, S_R);
   package RF is new
     Ricemath_Combustion_Rocket_Frozen (Real, Data, T_Range, H_RT, H_RT, S_R);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Positive_Finite (V : Real) return Boolean
   is (F.Is_Finite (V) and then V > 0.0);

   function Derived (V : Real) return Status
   is (if Positive_Finite (V)
       then Ok
       else R.Missing ("nonfinite or nonpositive derived flow state"));

   function Flux (S : Combustor_State) return Real
   is (S.P_Ratio * S.Velocity / (S.N_Total * S.T));

   function Rocket_Finite_Area
     (System                          : Data.System;
      Molar_Mass                      : Real_Array;
      Input                           : Finite_Area_Input;
      N_Injector, N_Combustor, N_Exit : in out Real_Array;
      Work                            : in out Real_Array;
      Value                           : out Finite_Area_Rocket) return Status
   is
      Options : constant Data.Options := (F.Sqrt (F.Epsilon), 200);
   begin
      return
        Rocket_Finite_Area_With_Options
          (System,
           Molar_Mass,
           Input,
           Options,
           N_Injector,
           N_Combustor,
           N_Exit,
           Work,
           Value);
   end Rocket_Finite_Area;

   function Check_Input
     (System                          : Data.System;
      Molar_Mass                      : Real_Array;
      Input                           : Finite_Area_Input;
      Options                         : Data.Options;
      N_Injector, N_Combustor, N_Exit : Real_Array;
      Work                            : Real_Array) return Status;
   function Check_Input
     (System                          : Data.System;
      Molar_Mass                      : Real_Array;
      Input                           : Finite_Area_Input;
      Options                         : Data.Options;
      N_Injector, N_Combustor, N_Exit : Real_Array;
      Work                            : Real_Array) return Status
   is
      Count : constant Natural := System.Species'Length;
   begin
      if Molar_Mass'Length /= Count then
         return
           R.Invalid ("molar_mass", "must have one value for each species");
      end if;
      for Mj of Molar_Mass loop
         if not Positive_Finite (Mj) then
            return
              R.Invalid ("molar_mass", "must be finite and greater than 0");
         end if;
      end loop;
      if not F.Is_Finite (Input.H_R) then
         return R.Invalid ("h_r", "must be finite");
      elsif not Positive_Finite (Input.Pinj_Ratio) then
         return R.Invalid ("pinj_ratio", "must be finite and greater than 0");
      elsif not F.Is_Finite (Input.Pinj_Pe) or else Input.Pinj_Pe <= 1.0 then
         return R.Invalid ("pinj_pe", "must be finite and greater than one");
      elsif not F.Is_Finite (Input.Ac_At) or else Input.Ac_At < 1.0 then
         return R.Invalid ("ac_at", "must be finite and at least one");
      elsif not Positive_Finite (Options.Tol) then
         return R.Invalid ("tol", "must be finite and greater than 0");
      elsif Options.Max_Iter = 0 then
         return R.Invalid ("max_iter", "must be at least 1");
      elsif N_Injector'Length /= Count then
         return
           R.Invalid ("n_injector", "must have one value for each species");
      elsif N_Combustor'Length /= Count then
         return
           R.Invalid ("n_combustor", "must have one value for each species");
      elsif N_Exit'Length /= Count then
         return R.Invalid ("n_exit", "must have one value for each species");
      elsif Work'Length < E.Equilibrium_Work_Len (System.B'Length, Count) then
         return R.Invalid ("work", "shorter than equilibrium_work_len");
      end if;
      return Ok;
   end Check_Input;

   function Rocket_Finite_Area_With_Options
     (System                          : Data.System;
      Molar_Mass                      : Real_Array;
      Input                           : Finite_Area_Input;
      Options                         : Data.Options;
      N_Injector, N_Combustor, N_Exit : in out Real_Array;
      Work                            : in out Real_Array;
      Value                           : out Finite_Area_Rocket) return Status
   is
      Gas      : constant Real := Data.Gas_Constant;
      Mass     : Real := 0.0;
      Pinf     : Real := 0.0;
      Tinf     : Real := 0.0;
      H0       : Real := 0.0;
      Entropy  : Real := 0.0;
      Pt       : Real := 0.0;
      Target   : Real := 0.0;
      Qc       : Real := 0.0;
      Injector : Combustor_State;
      Throat   : Combustor_State;
      Comb     : Combustor_State;
      Exit_S   : Combustor_State;
      Inj      : Equilibrium;
      Inf      : Equilibrium;

      function State
        (Q : Real; N : in out Real_Array; S : out Combustor_State)
         return Status;
      function State
        (Q : Real; N : in out Real_Array; S : out Combustor_State)
         return Status
      is
         Result : Equilibrium;
         H, Dh  : Real;
      begin
         S := (others => 0.0);
         declare
            Err : constant Status := Derived (Q);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         if Q > 1.0 then
            return
              R.Invalid
                ("pinj_pe", "the exit pressure must be below the throat");
         end if;
         if Q = 1.0 then
            declare
               Err : constant Status :=
                 E.Equilibrium_TP
                   (System, Tinf, Pinf, Options, N, Work, Result);
            begin
               if Err.Kind /= Success then
                  return Err;
               end if;
            end;
            S := (Tinf, Pinf, 0.0, Result.N_Total);
            return Ok;
         end if;
         declare
            Err : constant Status :=
              HS.Equilibrium_SP
                (System, Entropy, Pinf * Q, Options, N, Work, Result);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         declare
            Err : constant Status :=
              M.Mixture_H_R (System.Species.all, N, Result.T, H);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         Dh := H0 - H;
         if not F.Is_Finite (Dh)
           or else Dh < -(256.0 * F.Epsilon * (abs H0 + abs H))
         then
            return R.Missing ("negative or nonfinite kinetic energy");
         end if;
         S.T := Result.T;
         S.P_Ratio := Pinf * Q;
         S.N_Total := Result.N_Total;
         S.Velocity :=
           (if Dh < 0.0 then 0.0 else F.Sqrt (2.0 * Gas * Dh / Mass));
         if not F.Is_Finite (S.Velocity) then
            return R.Missing ("nonfinite flow velocity");
         end if;
         return Ok;
      end State;

      function Flux_At (Q : Real; V : out Real) return Status;
      function Flux_At (Q : Real; V : out Real) return Status is
         S   : Combustor_State;
         Err : constant Status := State (Q, N_Exit, S);
      begin
         V := 0.0;
         if Err.Kind = Success then
            V := Flux (S);
         end if;
         return Err;
      end Flux_At;

      function Flux_Gap (Q : Real; V : out Real) return Status;
      function Flux_Gap (Q : Real; V : out Real) return Status is
         S   : Combustor_State;
         Err : constant Status := State (Q, N_Exit, S);
      begin
         V := 0.0;
         if Err.Kind = Success then
            V := Flux (S) - Target;
         end if;
         return Err;
      end Flux_Gap;

      function Characteristic return Real
      is (Pinf
          * Throat.N_Total
          * Gas
          * Throat.T
          / (Throat.P_Ratio * Mass * Throat.Velocity));

      function Mass_Of (N : Real_Array) return Real;
      function Mass_Of (N : Real_Array) return Real is
         Sum : Real := 0.0;
      begin
         for J in N'Range loop
            Sum := Sum + N (J) * Molar_Mass (Molar_Mass'First + J - N'First);
         end loop;
         return Sum;
      end Mass_Of;

      function Mass_Ok (N : Real_Array) return Status;
      function Mass_Ok (N : Real_Array) return Status is
      begin
         if abs (Mass_Of (N) / Mass - 1.0) > 256.0 * F.Epsilon then
            return R.Missing ("molar masses do not conserve reaction mass");
         end if;
         return Ok;
      end Mass_Ok;

      function Solve_Throat return Status;
      function Finish_Exit return Status;

      function Solve_Throat return Status is
      begin
         Tinf := Inf.T;
         declare
            Err : constant Status :=
              M.Mixture_H_R (System.Species.all, N_Exit, Tinf, H0);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         declare
            Err : constant Status :=
              M.Mixture_S_R (System.Species.all, N_Exit, Tinf, Pinf, Entropy);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         declare
            Err : constant Status := RF.Max_Flux (Flux_At'Access, Pt);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         declare
            Err : constant Status := State (Pt, N_Exit, Throat);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         Target := Flux (Throat) / Input.Ac_At;
         declare
            Err : constant Status := Derived (Target);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         if Input.Ac_At = 1.0 then
            Qc := Pt;
         else
            declare
               Err : constant Status := R.Root (Flux_Gap'Access, Pt, 1.0, Qc);
            begin
               if Err.Kind /= Success then
                  return Err;
               end if;
            end;
         end if;
         N_Combustor := N_Exit;
         declare
            Err : constant Status := State (Qc, N_Combustor, Comb);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         Comb.Velocity := Target * Comb.N_Total * Comb.T / Comb.P_Ratio;
         return Ok;
      end Solve_Throat;

      function Finish_Exit return Status is
      begin
               declare
                  Err : constant Status :=
                    State
                      (1.0 / Input.Pinj_Pe * Input.Pinj_Ratio / Pinf,
                       N_Exit,
                       Exit_S);
               begin
                  if Err.Kind /= Success then
                     return Err;
                  end if;
               end;
               if Exit_S.P_Ratio >= Throat.P_Ratio then
                  return
                    R.Invalid
                      ("pinj_pe",
                       "the exit pressure must be below the throat");
               end if;
               declare
                  Err : constant Status := Mass_Ok (N_Combustor);
               begin
                  if Err.Kind /= Success then
                     return Err;
                  end if;
               end;
               declare
                  Err : constant Status := Mass_Ok (N_Exit);
               begin
                  if Err.Kind /= Success then
                     return Err;
                  end if;
               end;
               declare
                  Cstar  : constant Real := Characteristic;
                  Rock   : constant Data.Rocket :=
                    (T_Chamber     => Tinf,
                     T_Throat      => Throat.T,
                     Pt_Pc         => Throat.P_Ratio / Pinf,
                     T_Exit        => Exit_S.T,
                     Velocity_Exit => Exit_S.Velocity,
                     Area_Ratio    => Flux (Throat) / Flux (Exit_S),
                     Cstar         => Cstar,
                     Cf            => Exit_S.Velocity / Cstar,
                     Isp_Vacuum    =>
                       Exit_S.Velocity
                       + Exit_S.N_Total
                         * Gas
                         * Exit_S.T
                         / (Mass * Exit_S.Velocity));
                  Fields : constant array (1 .. 9) of Real :=
                    [Rock.T_Chamber,
                     Rock.T_Throat,
                     Rock.Pt_Pc,
                     Rock.T_Exit,
                     Rock.Velocity_Exit,
                     Rock.Area_Ratio,
                     Rock.Cstar,
                     Rock.Cf,
                     Rock.Isp_Vacuum];
               begin
                  for V of Fields loop
                     declare
                        Err : constant Status := Derived (V);
                     begin
                        if Err.Kind /= Success then
                           return Err;
                        end if;
                     end;
                  end loop;
                  Value :=
                    (Injector    => Injector,
                     Combustor   => Comb,
                     P_Inf_Ratio => Pinf,
                     Rocket      => Rock);
                  return Ok;
               end;
      end Finish_Exit;

   begin
      Value := (others => <>);
      declare
         Err : constant Status :=
           Check_Input
             (System,
              Molar_Mass,
              Input,
              Options,
              N_Injector,
              N_Combustor,
              N_Exit,
              Work);
      begin
         if Err.Kind /= Success then
            return Err;
         end if;
      end;
      declare
         Err : constant Status :=
           HS.Equilibrium_HP
             (System,
              Input.H_R,
              Input.Pinj_Ratio,
              Options,
              N_Injector,
              Work,
              Inj);
      begin
         if Err.Kind /= Success then
            return Err;
         end if;
      end;
      Injector := (Inj.T, Input.Pinj_Ratio, 0.0, Inj.N_Total);
      Mass := Mass_Of (N_Injector);
      declare
         Err : constant Status := Derived (Mass);
      begin
         if Err.Kind /= Success then
            return Err;
         end if;
      end;
      Pinf := Input.Pinj_Ratio;
      for Iteration in 1 .. Options.Max_Iter loop
         declare
            Err : constant Status :=
              HS.Equilibrium_HP
                (System, Input.H_R, Pinf, Options, N_Exit, Work, Inf);
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         declare
            Err : constant Status := Solve_Throat;
         begin
            if Err.Kind /= Success then
               return Err;
            end if;
         end;
         declare
            Predicted : constant Real :=
              Comb.P_Ratio
              + Pinf * Comb.Velocity / (Input.Ac_At * Characteristic);
            Check     : constant Status := Derived (Predicted);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
            if abs (Predicted / Input.Pinj_Ratio - 1.0) <= 64.0 * F.Epsilon
            then
               return Finish_Exit;
            end if;
            Pinf := Pinf * (Input.Pinj_Ratio / Predicted);
            declare
               Err : constant Status := Derived (Pinf);
            begin
               if Err.Kind /= Success then
                  return Err;
               end if;
            end;
         end;
      end loop;
      return (No_Convergence, 0, 0, "", "", Options.Max_Iter);
   end Rocket_Finite_Area_With_Options;
end Ricemath_Combustion_Rocket_Finite_Area;

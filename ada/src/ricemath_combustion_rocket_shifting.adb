with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;
with Ricemath_Combustion_Equilibrium_HS;
with Ricemath_Combustion_Rocket_Frozen;

package body Ricemath_Combustion_Rocket_Shifting is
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
   function Validate
     (System     : Data.System;
      Molar_Mass : Real_Array;
      H_R        : Real;
      Pc_Ratio   : Real;
      Pc_Pe      : Real;
      Options    : Data.Options;
      N, Work    : Real_Array) return Status
;
   function Validate
     (System     : Data.System;
      Molar_Mass : Real_Array;
      H_R        : Real;
      Pc_Ratio   : Real;
      Pc_Pe      : Real;
      Options    : Data.Options;
      N, Work    : Real_Array) return Status
   is
      Count : constant Natural := System.Species'Length;
   begin
      if Molar_Mass'Length /= Count then
         return
           R.Invalid ("molar_mass", "must have one value for each species");
      end if;
      for Mj of Molar_Mass loop
         if not F.Is_Finite (Mj) or else Mj <= 0.0 then
            return
              R.Invalid ("molar_mass", "must be finite and greater than 0");
         end if;
      end loop;
      if not F.Is_Finite (H_R) then
         return R.Invalid ("h_r", "must be finite");
      elsif not F.Is_Finite (Pc_Ratio) or else Pc_Ratio <= 0.0 then
         return R.Invalid ("pc_ratio", "must be finite and greater than 0");
      elsif not F.Is_Finite (Pc_Pe) or else Pc_Pe <= 1.0 then
         return R.Invalid ("pc_pe", "must be finite and greater than 1");
      elsif not F.Is_Finite (Options.Tol) or else Options.Tol <= 0.0 then
         return R.Invalid ("tol", "must be finite and greater than 0");
      elsif Options.Max_Iter = 0 then
         return R.Invalid ("max_iter", "must be at least 1");
      elsif N'Length /= Count then
         return R.Invalid ("n", "must have one value for each species");
      elsif Work'Length < E.Equilibrium_Work_Len (System.B'Length, Count) then
         return R.Invalid ("work", "shorter than equilibrium_work_len");
      end if;
      return Ok;
   end Validate;
   function Rocket_Shifting
     (System     : Data.System;
      Molar_Mass : Real_Array;
      H_R        : Real;
      Pc_Ratio   : Real;
      Pc_Pe      : Real;
      Options    : Data.Options;
      N, Work    : in out Real_Array;
      Value      : out Rocket) return Status
   is
      Mass, Hc, Sc : Real := 0.0;
      Pt, Pe       : Real := 0.0;
      Tt, Ut, Nt   : Real := 0.0;
      Te, Ue, Ne   : Real := 0.0;
      Gas          : constant Real := Data.Gas_Constant;
      Chamber      : Equilibrium;
      function State (P : Real; T, U, Total : out Real) return Status;
      function State (P : Real; T, U, Total : out Real) return Status is
         Result : Equilibrium;
         Error  : constant Status :=
           HS.Equilibrium_SP
             (System, Sc, Pc_Ratio * P, Options, N, Work, Result);
         H      : Real := 0.0;
      begin
         T := 0.0;
         U := 0.0;
         Total := 0.0;
         if Error.Kind /= Success then
            return Error;
         end if;
         declare
            Enth : constant Status :=
              M.Mixture_H_R (System.Species.all, N, Result.T, H);
         begin
            if Enth.Kind /= Success then
               return Enth;
            end if;
         end;
         T := Result.T;
         U := F.Sqrt (2.0 * Gas * (Hc - H) / Mass);
         Total := Result.N_Total;
         return Ok;
      end State;
      function Flux (P : Real; V : out Real) return Status;
      function Flux (P : Real; V : out Real) return Status is
         T, U, Total : Real;
         Error       : constant Status := State (P, T, U, Total);
      begin
         V := 0.0;
         if Error.Kind = Success then
            V := P / (Total * T) * U;
         end if;
         return Error;
      end Flux;
   begin
      Value := (others => 0.0);
      declare
         Check : constant Status :=
           Validate
             (System, Molar_Mass, H_R, Pc_Ratio, Pc_Pe, Options, N, Work);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      declare
         Error : constant Status :=
           HS.Equilibrium_HP
             (System, H_R, Pc_Ratio, Options, N, Work, Chamber);
      begin
         if Error.Kind /= Success then
            return Error;
         end if;
      end;
      declare
         E1 : constant Status :=
           M.Mixture_H_R (System.Species.all, N, Chamber.T, Hc);
         E2 : constant Status :=
           M.Mixture_S_R (System.Species.all, N, Chamber.T, Pc_Ratio, Sc);
      begin
         if E1.Kind /= Success then
            return E1;
         elsif E2.Kind /= Success then
            return E2;
         end if;
      end;
      for J in N'Range loop
         Mass := Mass + N (J) * Molar_Mass (Molar_Mass'First + J - N'First);
      end loop;
      declare
         E3 : constant Status := RF.Max_Flux (Flux'Access, Pt);
      begin
         if E3.Kind /= Success then
            return E3;
         end if;
      end;
      Pe := 1.0 / Pc_Pe;
      if Pe >= Pt then
         return
           R.Invalid ("pc_pe", "the exit pressure must be below the throat");
      end if;
      declare
         E4 : constant Status := State (Pt, Tt, Ut, Nt);
         E5 : constant Status := State (Pe, Te, Ue, Ne);
      begin
         if E4.Kind /= Success then
            return E4;
         elsif E5.Kind /= Success then
            return E5;
         end if;
      end;
      declare
         Cstar : constant Real := Nt * Gas * Tt / (Pt * Mass * Ut);
      begin
         Value :=
           (T_Chamber     => Chamber.T,
            T_Throat      => Tt,
            Pt_Pc         => Pt,
            T_Exit        => Te,
            Velocity_Exit => Ue,
            Area_Ratio    => (Pt * Ut / (Nt * Tt)) / (Pe * Ue / (Ne * Te)),
            Cstar         => Cstar,
            Cf            => Ue / Cstar,
            Isp_Vacuum    => Ue + Ne * Gas * Te / (Mass * Ue));
      end;
      return Ok;
   end Rocket_Shifting;
end Ricemath_Combustion_Rocket_Shifting;

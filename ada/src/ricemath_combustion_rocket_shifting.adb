with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;
with Ricemath_Combustion_Equilibrium_HS;

package body Ricemath_Combustion_Rocket_Shifting is
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   --  The mixture package needs a Cp function; H_RT stands in and is unused.
   package M is new
     Ricemath_Combustion_Mixture (Real, Data, T_Range, H_RT, H_RT, S_R);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   package HS is new
     Ricemath_Combustion_Equilibrium_HS (Real, Data, T_Range, G_RT, H_RT, S_R);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);

   function Max_Flux
     (Flux  : not null access function (P : Real; V : out Real) return Status;
      Value : out Real) return Status
   is
      G      : constant Real := Real (Long_Float'(0.381_966_011_250_105_1));
      Lo     : Real := Real (Long_Float'(0.25));
      Hi     : Real := Real (Long_Float'(0.95));
      X1, X2 : Real;
      F1, F2 : Real;
   begin
      Value := 0.0;
      X1 := Lo + G * (Hi - Lo);
      X2 := Hi - G * (Hi - Lo);
      declare
         First  : constant Status := Flux (X1, F1);
         Second : constant Status :=
           (if First.Kind = Success then Flux (X2, F2) else First);
      begin
         if Second.Kind /= Success then
            return Second;
         end if;
      end;
      while Hi - Lo > F.Sqrt (F.Epsilon) * Hi loop
         if F1 >= F2 then
            Hi := X2;
            X2 := X1;
            F2 := F1;
            X1 := Lo + G * (Hi - Lo);
            declare
               S : constant Status := Flux (X1, F1);
            begin
               if S.Kind /= Success then
                  return S;
               end if;
            end;
         else
            Lo := X1;
            X1 := X2;
            F1 := F2;
            X2 := Hi - G * (Hi - Lo);
            declare
               S : constant Status := Flux (X2, F2);
            begin
               if S.Kind /= Success then
                  return S;
               end if;
            end;
         end if;
      end loop;
      Value := (Lo + Hi) / 2.0;
      return Ok;
   end Max_Flux;

   function Check
     (System               : Data.System;
      Molar_Mass           : Real_Array;
      H_R, Pc_Ratio, Pc_Pe : Real;
      Options              : Data.Options;
      N, Work              : Real_Array) return Status;
   function Check
     (System               : Data.System;
      Molar_Mass           : Real_Array;
      H_R, Pc_Ratio, Pc_Pe : Real;
      Options              : Data.Options;
      N, Work              : Real_Array) return Status
   is
      Count : constant Natural := System.Species'Length;
   begin
      if Molar_Mass'Length /= Count then
         return Invalid ("molar_mass", "must have one value for each species");
      elsif (for some V of Molar_Mass => not F.Is_Finite (V) or else V <= 0.0)
      then
         return Invalid ("molar_mass", "must be finite and greater than 0");
      elsif not F.Is_Finite (H_R) then
         return Invalid ("h_r", "must be finite");
      elsif not F.Is_Finite (Pc_Ratio) or else Pc_Ratio <= 0.0 then
         return Invalid ("pc_ratio", "must be finite and greater than 0");
      elsif not F.Is_Finite (Pc_Pe) or else Pc_Pe <= 1.0 then
         return Invalid ("pc_pe", "must be finite and greater than 1");
      elsif not F.Is_Finite (Options.Tol)
        or else Options.Tol <= 0.0
        or else Options.Tol >= 1.0
      then
         return
           Invalid ("tol", "must be finite, greater than 0 and less than 1");
      elsif Options.Max_Iter = 0 then
         return Invalid ("max_iter", "must be at least 1");
      elsif N'Length /= Count then
         return Invalid ("n", "must have one value for each species");
      elsif Work'Length < E.Equilibrium_Work_Len (System.B'Length, Count) then
         return Invalid ("work", "shorter than equilibrium_work_len");
      end if;
      return Ok;
   end Check;

   function Rocket_Shifting
     (System               : Data.System;
      Molar_Mass           : Real_Array;
      H_R, Pc_Ratio, Pc_Pe : Real;
      Options              : Data.Options;
      N, Work              : in out Real_Array;
      Result               : out Rocket) return Status
   is
      Gas                           : constant Real := Gas_Constant;
      Chamber                       : Equilibrium := (0.0, 0.0, 0);
      Hc, Sc                        : Real := 0.0;
      Mass                          : Real := 0.0;
      Pt, Pe                        : Real := 0.0;
      function State (P : Real; T, U, Total : out Real) return Status;
      function State (P : Real; T, U, Total : out Real) return Status is
         Step : Equilibrium := (0.0, 0.0, 0);
         H    : Real := 0.0;
         S    : constant Status :=
           HS.Equilibrium_SP
             (System, Sc, Pc_Ratio * P, Options, N, Work, Step);
         Last : constant Status :=
           (if S.Kind = Success
            then M.Mixture_H_R (System.Species.all, N, Step.T, H)
            else S);
      begin
         T := Step.T;
         U :=
           (if Last.Kind = Success
            then F.Sqrt (2.0 * Gas * (Hc - H) / Mass)
            else 0.0);
         Total := Step.N_Total;
         return Last;
      end State;
      function Flux (P : Real; V : out Real) return Status;
      function Flux (P : Real; V : out Real) return Status is
         T, U, Total : Real;
         S           : constant Status := State (P, T, U, Total);
      begin
         V := (if S.Kind = Success then P / (Total * T) * U else 0.0);
         return S;
      end Flux;
      --  Chamber state: HP equilibrium, then its enthalpy and entropy.
      function Start return Status;
      function Start return Status is
         S1 : constant Status :=
           HS.Equilibrium_HP
             (System, H_R, Pc_Ratio, Options, N, Work, Chamber);
         S2 : constant Status :=
           (if S1.Kind = Success
            then M.Mixture_H_R (System.Species.all, N, Chamber.T, Hc)
            else S1);
      begin
         return
           (if S2.Kind = Success
            then M.Mixture_S_R (System.Species.all, N, Chamber.T, Pc_Ratio, Sc)
            else S2);
      end Start;
      Tt, Ut, Nt, Te, Ue, Ne, Cstar : Real := 0.0;
      Valid                         : constant Status :=
        Check (System, Molar_Mass, H_R, Pc_Ratio, Pc_Pe, Options, N, Work);
   begin
      Result := (others => 0.0);
      if Valid.Kind /= Success then
         return Valid;
      end if;
      declare
         Chamber_Error : constant Status := Start;
      begin
         if Chamber_Error.Kind /= Success then
            return Chamber_Error;
         end if;
      end;
      for J in N'Range loop
         Mass := Mass + N (J) * Molar_Mass (Molar_Mass'First + J - N'First);
      end loop;
      declare
         Throat : constant Status := Max_Flux (Flux'Access, Pt);
      begin
         if Throat.Kind /= Success then
            return Throat;
         end if;
      end;
      Pe := 1.0 / Pc_Pe;
      if Pe >= Pt then
         return
           Invalid ("pc_pe", "the exit pressure must be below the throat");
      end if;
      declare
         Throat : constant Status := State (Pt, Tt, Ut, Nt);
         Exit_S : constant Status :=
           (if Throat.Kind = Success then State (Pe, Te, Ue, Ne) else Throat);
      begin
         if Exit_S.Kind /= Success then
            return Exit_S;
         end if;
      end;
      Cstar := Nt * Gas * Tt / (Pt * Mass * Ut);
      Result :=
        (T_Chamber     => Chamber.T,
         T_Throat      => Tt,
         Pt_Pc         => Pt,
         T_Exit        => Te,
         Velocity_Exit => Ue,
         Area_Ratio    => (Pt * Ut / (Nt * Tt)) / (Pe * Ue / (Ne * Te)),
         Cstar         => Cstar,
         Cf            => Ue / Cstar,
         Isp_Vacuum    => Ue + Ne * Gas * Te / (Mass * Ue));
      return Ok;
   end Rocket_Shifting;
end Ricemath_Combustion_Rocket_Shifting;

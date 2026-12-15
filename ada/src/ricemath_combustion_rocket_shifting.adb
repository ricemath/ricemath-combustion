with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;
with Ricemath_Combustion_Equilibrium_HS;

package body Ricemath_Combustion_Rocket_Shifting is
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
         declare
            Keep_Low : constant Boolean := F1 >= F2;
            Point    : constant Real :=
              (if Keep_Low
               then Lo + G * (X2 - Lo)
               else X1 + (Hi - X1) * 0.0);
            pragma Unreferenced (Point);
         begin
            null;
         end;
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
      Error                         : Status :=
        Check (System, Molar_Mass, H_R, Pc_Ratio, Pc_Pe, Options, N, Work);
      Chamber                       : Equilibrium;
      Hc, Sc                        : Real;
      Mass                          : Real := 0.0;
      Gas                           : constant Real := Gas_Constant;
      Pt, Pe                        : Real;
      function State (P : Real; T, U, Total : out Real) return Status;
      function State (P : Real; T, U, Total : out Real) return Status is
         Step : Equilibrium;
         H    : Real;
         S    : Status :=
           HS.Equilibrium_SP
             (System, Sc, Pc_Ratio * P, Options, N, Work, Step);
      begin
         T := 0.0;
         U := 0.0;
         Total := 0.0;
         if S.Kind = Success then
            S := M.Mixture_H_R (System.Species.all, N, Step.T, H);
         end if;
         if S.Kind = Success then
            T := Step.T;
            U := F.Sqrt (2.0 * Gas * (Hc - H) / Mass);
            Total := Step.N_Total;
         end if;
         return S;
      end State;
      function Flux (P : Real; V : out Real) return Status;
      function Flux (P : Real; V : out Real) return Status is
         T, U, Total : Real;
         S           : constant Status := State (P, T, U, Total);
      begin
         V := (if S.Kind = Success then P / (Total * T) * U else 0.0);
         return S;
      end Flux;
      Tt, Ut, Nt, Te, Ue, Ne, Cstar : Real;
   begin
      Result := (others => 0.0);
      if Error.Kind /= Success then
         return Error;
      end if;
      Error :=
        HS.Equilibrium_HP (System, H_R, Pc_Ratio, Options, N, Work, Chamber);
      if Error.Kind = Success then
         Error := M.Mixture_H_R (System.Species.all, N, Chamber.T, Hc);
      end if;
      if Error.Kind = Success then
         Error :=
           M.Mixture_S_R (System.Species.all, N, Chamber.T, Pc_Ratio, Sc);
      end if;
      if Error.Kind /= Success then
         return Error;
      end if;
      for J in N'Range loop
         Mass := Mass + N (J) * Molar_Mass (Molar_Mass'First + J - N'First);
      end loop;
      Error := Max_Flux (Flux'Access, Pt);
      if Error.Kind /= Success then
         return Error;
      end if;
      Pe := 1.0 / Pc_Pe;
      if Pe >= Pt then
         return
           Invalid ("pc_pe", "the exit pressure must be below the throat");
      end if;
      Error := State (Pt, Tt, Ut, Nt);
      if Error.Kind = Success then
         Error := State (Pe, Te, Ue, Ne);
      end if;
      if Error.Kind /= Success then
         return Error;
      end if;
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

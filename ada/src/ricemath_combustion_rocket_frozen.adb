with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Rocket_Frozen is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok : constant Status := (Success, 0, 0, "", "");
   function Mass (N, Molar_Mass : Real_Array; V : out Real) return Status;
   function Mass (N, Molar_Mass : Real_Array; V : out Real) return Status is
   begin
      V := 0.0;
      if N'Length /= Molar_Mass'Length then
         return
           R.Invalid ("molar_mass", "must have one value for each species");
      end if;
      for J in N'Range loop
         declare
            Mj : constant Real := Molar_Mass (Molar_Mass'First + J - N'First);
         begin
            if not F.Is_Finite (Mj) or else Mj <= 0.0 then
               return
                 R.Invalid ("molar_mass", "must be finite and greater than 0");
            end if;
            V := V + N (J) * Mj;
         end;
      end loop;
      return Ok;
   end Mass;
   function Frozen_Gamma
     (Sp : Thermo_Array; N : Real_Array; T : Real; V : out Real) return Status
   is
      Cp    : Real;
      Total : constant Real := [for Nj of N => Nj]'Reduce ("+", 0.0);
      S     : constant Status := M.Mixture_Cp_R (Sp, N, T, Cp);
   begin
      V := 0.0;
      if S.Kind = Success then
         V := Cp / (Cp - Total);
      end if;
      return S;
   end Frozen_Gamma;
   function Frozen_Sound_Speed
     (Sp : Thermo_Array; N, Molar_Mass : Real_Array; T : Real; V : out Real)
      return Status
   is
      Gamma, Weight : Real;
      Total         : constant Real := [for Nj of N => Nj]'Reduce ("+", 0.0);
      S             : Status := Frozen_Gamma (Sp, N, T, Gamma);
   begin
      V := 0.0;
      if S.Kind = Success then
         S := Mass (N, Molar_Mass, Weight);
      end if;
      if S.Kind = Success then
         V := F.Sqrt (Gamma * Total * Gas_Constant * T / Weight);
      end if;
      return S;
   end Frozen_Sound_Speed;
   function Max_Flux
     (Flux  : not null access function (P : Real; V : out Real) return Status;
      Value : out Real) return Status
   is
      G64    : constant Long_Float := 0.3819660112501051;
      Hi64   : constant Long_Float := 0.95;
      G      : constant Real := Real (G64);
      Lo     : Real := 0.25;
      Hi     : Real := Real (Hi64);
      X1     : Real := Lo + G * (Hi - Lo);
      X2     : Real := Hi - G * (Hi - Lo);
      F1, F2 : Real;
      S      : Status := Flux (X1, F1);
   begin
      Value := 0.0;
      if S.Kind /= Success then
         return S;
      end if;
      S := Flux (X2, F2);
      while S.Kind = Success and then Hi - Lo > F.Sqrt (F.Epsilon) * Hi loop
         if F1 >= F2 then
            Hi := X2;
            X2 := X1;
            F2 := F1;
            X1 := Lo + G * (Hi - Lo);
            S := Flux (X1, F1);
         else
            Lo := X1;
            X1 := X2;
            F1 := F2;
            X2 := Hi - G * (Hi - Lo);
            S := Flux (X2, F2);
         end if;
      end loop;
      if S.Kind = Success then
         Value := (Lo + Hi) / 2.0;
      end if;
      return S;
   end Max_Flux;
   function Inputs
     (Sp            : Thermo_Array;
      N, Molar_Mass : Real_Array;
      T_C, Pc_Pe    : Real;
      Total, Weight : out Real) return Status;
   function Inputs
     (Sp            : Thermo_Array;
      N, Molar_Mass : Real_Array;
      T_C, Pc_Pe    : Real;
      Total, Weight : out Real) return Status
   is
      Lo   : Real := -Real'Last;
      Hi   : Real := Real'Last;
      A, B : Real;
      S    : Status := Ok;
   begin
      Total := 0.0;
      Weight := 0.0;
      if Sp'Length /= N'Length then
         return R.Invalid ("n", "must have one value for each species");
      end if;
      for Nj of N loop
         if not F.Is_Finite (Nj) or else Nj < 0.0 then
            return R.Invalid ("n", "each value must be finite and at least 0");
         end if;
         Total := Total + Nj;
      end loop;
      if not F.Is_Finite (Total) or else Total <= 0.0 then
         return R.Invalid ("n", "the sum must be finite and greater than 0");
      end if;
      S := Mass (N, Molar_Mass, Weight);
      if S.Kind /= Success then
         return S;
      end if;
      for Species of Sp loop
         T_Range (Species.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if Sp'Length = 0 or else Lo >= Hi then
         return (Out_Of_Range, 3, 0, "t_c", "");
      elsif not F.Is_Finite (T_C) or else T_C <= 0.0 then
         return R.Invalid ("t_c", "must be finite and greater than 0");
      elsif T_C < Lo or else T_C > Hi then
         return (Out_Of_Range, 3, 0, "t_c", "");
      elsif not F.Is_Finite (Pc_Pe) or else Pc_Pe <= 1.0 then
         return R.Invalid ("pc_pe", "must be finite and greater than 1");
      end if;
      return Ok;
   end Inputs;
   function Rocket_Frozen
     (Sp            : Thermo_Array;
      N, Molar_Mass : Real_Array;
      T_C, Pc_Pe    : Real;
      Value         : out Rocket) return Status
   is
      Total, Weight, Hc, Sc, Pt, Tt, Ut, Te, Ue, Cstar : Real;
      Pe                                               : Real;
      S                                                : Status :=
        Inputs (Sp, N, Molar_Mass, T_C, Pc_Pe, Total, Weight);
      function State (P : Real; T, U : out Real) return Status;
      function State (P : Real; T, U : out Real) return Status is
         H     : Real;
         Error : Status := M.Temperature_From_Entropy (Sp, N, Sc, P, T);
      begin
         U := 0.0;
         if Error.Kind = Success then
            Error := M.Mixture_H_R (Sp, N, T, H);
         end if;
         if Error.Kind = Success then
            U := F.Sqrt (2.0 * Gas_Constant * (Hc - H) / Weight);
         end if;
         return Error;
      end State;
      function Flux (P : Real; V : out Real) return Status;
      function Flux (P : Real; V : out Real) return Status is
         T, U  : Real;
         Error : constant Status := State (P, T, U);
      begin
         V := (if Error.Kind = Success then P / (Total * T) * U else 0.0);
         return Error;
      end Flux;
   begin
      Value := (others => 0.0);
      if S.Kind /= Success then
         return S;
      end if;
      S := M.Mixture_H_R (Sp, N, T_C, Hc);
      if S.Kind = Success then
         S := M.Mixture_S_R (Sp, N, T_C, 1.0, Sc);
      end if;
      if S.Kind = Success then
         S := Max_Flux (Flux'Access, Pt);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      Pe := 1.0 / Pc_Pe;
      if Pe >= Pt then
         return
           R.Invalid ("pc_pe", "the exit pressure must be below the throat");
      end if;
      S := State (Pt, Tt, Ut);
      if S.Kind = Success then
         S := State (Pe, Te, Ue);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      Cstar := Total * Gas_Constant * Tt / (Pt * Weight * Ut);
      Value :=
        (T_C,
         Tt,
         Pt,
         Te,
         Ue,
         (Pt * Ut / Tt) / (Pe * Ue / Te),
         Cstar,
         Ue / Cstar,
         Ue + Total * Gas_Constant * Te / (Weight * Ue));
      return Ok;
   end Rocket_Frozen;
end Ricemath_Combustion_Rocket_Frozen;

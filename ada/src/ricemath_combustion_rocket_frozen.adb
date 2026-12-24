with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Rocket_Frozen is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   package M is new
     Ricemath_Combustion_Mixture (Real, Data, T_Range, Cp_R, H_RT, S_R);
   Ok : constant Status := (Success, 0, 0, "", "");
   function Total_Moles (N : Real_Array) return Real;
   function Total_Moles (N : Real_Array) return Real is
      Total : Real := 0.0;
   begin
      for V of N loop
         Total := Total + V;
      end loop;
      return Total;
   end Total_Moles;
   function Check_Moles (Count : Natural; N : Real_Array) return Status;
   function Check_Moles (Count : Natural; N : Real_Array) return Status is
      Total : Real := 0.0;
   begin
      if N'Length /= Count then
         return R.Invalid ("n", "must have one value for each species");
      end if;
      for V of N loop
         if not F.Is_Finite (V) or else V < 0.0 then
            return R.Invalid ("n", "each value must be finite and at least 0");
         end if;
         Total := Total + V;
      end loop;
      if not F.Is_Finite (Total) or else Total <= 0.0 then
         return R.Invalid ("n", "the sum must be finite and greater than 0");
      end if;
      return Ok;
   end Check_Moles;
   function Mixture_Mass
     (N, Molar_Mass : Real_Array; Mass : out Real) return Status;
   function Mixture_Mass
     (N, Molar_Mass : Real_Array; Mass : out Real) return Status is
   begin
      Mass := 0.0;
      if Molar_Mass'Length /= N'Length then
         return
           R.Invalid ("molar_mass", "must have one value for each species");
      end if;
      for J in N'Range loop
         declare
            Mj : constant Real := Molar_Mass (Molar_Mass'First + J - N'First);
         begin
            if not F.Is_Finite (Mj) or else Mj <= 0.0 then
               return
                 R.Invalid
                   ("molar_mass", "must be finite and greater than 0");
            end if;
            Mass := Mass + N (J) * Mj;
         end;
      end loop;
      return Ok;
   end Mixture_Mass;
   function Frozen_Gamma
     (Species : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status
   is
      Cp    : Real;
      Error : constant Status := M.Mixture_Cp_R (Species, N, T, Cp);
   begin
      Value := 0.0;
      if Error.Kind /= Success then
         return Error;
      end if;
      Value := Cp / (Cp - Total_Moles (N));
      return Ok;
   end Frozen_Gamma;
   function Frozen_Sound_Speed
     (Species    : Thermo_Array;
      N          : Real_Array;
      Molar_Mass : Real_Array;
      T          : Real;
      Value      : out Real) return Status
   is
      Gamma, Mass : Real;
      Error       : constant Status := Frozen_Gamma (Species, N, T, Gamma);
      Mass_Error  : constant Status := Mixture_Mass (N, Molar_Mass, Mass);
   begin
      Value := 0.0;
      if Error.Kind /= Success then
         return Error;
      elsif Mass_Error.Kind /= Success then
         return Mass_Error;
      end if;
      Value := F.Sqrt (Gamma * Total_Moles (N) * Data.Gas_Constant * T / Mass);
      return Ok;
   end Frozen_Sound_Speed;
   function Max_Flux
     (Flux  : not null access function (P : Real; V : out Real) return Status;
      Value : out Real) return Status
   is
      Lo     : Real := 0.25;
      Hi     : Real := 0.95;
      G      : constant Real := 0.3819660112501051;
      X1, X2 : Real;
      F1, F2 : Real := 0.0;
      First  : constant Status := Flux (Lo + G * (Hi - Lo), F1);
      Second : constant Status := Flux (Hi - G * (Hi - Lo), F2);
   begin
      Value := 0.0;
      if First.Kind /= Success then
         return First;
      elsif Second.Kind /= Success then
         return Second;
      end if;
      X1 := Lo + G * (Hi - Lo);
      X2 := Hi - G * (Hi - Lo);
      while Hi - Lo > F.Sqrt (F.Epsilon) * Hi loop
         declare
            Keep_Low : constant Boolean := F1 >= F2;
            P        : Real;
            V        : Real := 0.0;
         begin
            if Keep_Low then
               Hi := X2;
               X2 := X1;
               F2 := F1;
               X1 := Lo + G * (Hi - Lo);
               P := X1;
            else
               Lo := X1;
               X1 := X2;
               F1 := F2;
               X2 := Hi - G * (Hi - Lo);
               P := X2;
            end if;
            declare
               Error : constant Status := Flux (P, V);
            begin
               if Error.Kind /= Success then
                  return Error;
               end if;
            end;
            if Keep_Low then
               F1 := V;
            else
               F2 := V;
            end if;
         end;
      end loop;
      Value := (Lo + Hi) / 2.0;
      return Ok;
   end Max_Flux;
   function Rocket_Frozen
     (Species    : Thermo_Array;
      N          : Real_Array;
      Molar_Mass : Real_Array;
      T_C, Pc_Pe : Real;
      Value      : out Rocket) return Status
   is
      Total          : constant Real := Total_Moles (N);
      Mass, Lo, Hi   : Real := 0.0;
      A, B           : Real;
      Hc, Sc, Pt, Pe : Real;
      Tt, Ut, Te, Ue : Real;
      Gas            : constant Real := Data.Gas_Constant;
      Error          : constant Status := Check_Moles (Species'Length, N);
      function State (P : Real; T, U : out Real) return Status;
      function State (P : Real; T, U : out Real) return Status is
         H     : Real := 0.0;
         Error : constant Status :=
           M.Temperature_From_Entropy (Species, N, Sc, P, T);
         Enth  : constant Status :=
           (if Error.Kind = Success then M.Mixture_H_R (Species, N, T, H)
            else Error);
      begin
         U := 0.0;
         if Enth.Kind /= Success then
            return Enth;
         end if;
         U := F.Sqrt (2.0 * Gas * (Hc - H) / Mass);
         return Ok;
      end State;
      function Flux (P : Real; V : out Real) return Status;
      function Flux (P : Real; V : out Real) return Status is
         T, U  : Real;
         Error : constant Status := State (P, T, U);
      begin
         V := 0.0;
         if Error.Kind = Success then
            V := P / (Total * T) * U;
         end if;
         return Error;
      end Flux;
   begin
      Value := (others => 0.0);
      if Error.Kind /= Success then
         return Error;
      end if;
      declare
         Mass_Error : constant Status := Mixture_Mass (N, Molar_Mass, Mass);
      begin
         if Mass_Error.Kind /= Success then
            return Mass_Error;
         end if;
      end;
      Lo := -Real'Last;
      Hi := Real'Last;
      for Sp of Species loop
         T_Range (Sp.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if not (Lo < Hi) then
         return (Out_Of_Range, 3, 0, "t_c", "");
      elsif not F.Is_Finite (T_C) or else T_C <= 0.0 then
         return R.Invalid ("t_c", "must be finite and greater than 0");
      elsif T_C < Lo or else T_C > Hi then
         return (Out_Of_Range, 3, 0, "t_c", "");
      elsif not F.Is_Finite (Pc_Pe) or else Pc_Pe <= 1.0 then
         return R.Invalid ("pc_pe", "must be finite and greater than 1");
      end if;
      declare
         E1 : constant Status := M.Mixture_H_R (Species, N, T_C, Hc);
         E2 : constant Status := M.Mixture_S_R (Species, N, T_C, 1.0, Sc);
      begin
         if E1.Kind /= Success then
            return E1;
         elsif E2.Kind /= Success then
            return E2;
         end if;
      end;
      declare
         E3 : constant Status := Max_Flux (Flux'Access, Pt);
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
         E4 : constant Status := State (Pt, Tt, Ut);
         E5 : constant Status := State (Pe, Te, Ue);
      begin
         if E4.Kind /= Success then
            return E4;
         elsif E5.Kind /= Success then
            return E5;
         end if;
      end;
      declare
         Cstar : constant Real := Total * Gas * Tt / (Pt * Mass * Ut);
      begin
         Value :=
           (T_Chamber     => T_C,
            T_Throat      => Tt,
            Pt_Pc         => Pt,
            T_Exit        => Te,
            Velocity_Exit => Ue,
            Area_Ratio    => (Pt * Ut / Tt) / (Pe * Ue / Te),
            Cstar         => Cstar,
            Cf            => Ue / Cstar,
            Isp_Vacuum    => Ue + Total * Gas * Te / (Mass * Ue));
      end;
      return Ok;
   end Rocket_Frozen;
end Ricemath_Combustion_Rocket_Frozen;

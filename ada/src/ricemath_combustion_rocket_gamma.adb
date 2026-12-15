with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Rocket_Gamma is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Lower (Name : String; V : Real; Strict : Boolean) return Status
   is (if F.Is_Finite (V) and then (V > 1.0 or else (not Strict and V = 1.0))
       then Ok
       else R.Invalid (Name, "must be finite and above the lower bound"));

   function Positive (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) and then V > 0.0
       then Ok
       else R.Invalid (Name, "must be finite and greater than 0"));

   function Pressure (Pe_Pc : Real) return Status
   is (if Positive ("pe_pc", Pe_Pc).Kind /= Success
       then Positive ("pe_pc", Pe_Pc)
       elsif Pe_Pc > 1.0
       then R.Invalid ("pe_pc", "must be at most 1")
       else Ok);

   function First (A, B : Status) return Status
   is (if A.Kind /= Success then A else B);

   function Characteristic_Velocity
     (Gamma, R_Specific, T_C : Real; Value : out Real) return Status
   is
      Check : constant Status :=
        First
          (First
             (Lower ("gamma", Gamma, True),
              Positive ("r_specific", R_Specific)),
           Positive ("t_c", T_C));
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Gm : constant Real := Gamma - 1.0;
         Gp : constant Real := Gamma + 1.0;
         L  : constant Real := -F.Ln_1p (Gm / 2.0);
      begin
         Value :=
           F.Sqrt (R_Specific * T_C)
           / (F.Sqrt (Gamma) * F.Exp (Gp / (2.0 * Gm) * L));
      end;
      return Ok;
   end Characteristic_Velocity;

   function Thrust_Coefficient
     (Gamma, Pe_Pc, Pa_Pc, Area_Ratio : Real; Value : out Real) return Status
   is
      Ambient : constant Status :=
        (if F.Is_Finite (Pa_Pc) and then Pa_Pc >= 0.0
         then Ok
         else R.Invalid ("pa_pc", "must be finite and at least 0"));
      Check   : constant Status :=
        First
          (First (Lower ("gamma", Gamma, True), Pressure (Pe_Pc)),
           First (Ambient, Lower ("area_ratio", Area_Ratio, False)));
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Gm : constant Real := Gamma - 1.0;
         Gp : constant Real := Gamma + 1.0;
         L  : constant Real := -F.Ln_1p (Gm / 2.0);
      begin
         Value :=
           F.Sqrt
             (2.0
              * Gamma
              * Gamma
              / Gm
              * F.Exp (Gp / Gm * L)
              * (-F.Exp_M1 (Gm / Gamma * F.Ln (Pe_Pc))))
           + (Pe_Pc - Pa_Pc) * Area_Ratio;
      end;
      return Ok;
   end Thrust_Coefficient;

   function Exhaust_Velocity
     (Gamma, R_Specific, T_C, Pe_Pc : Real; Value : out Real) return Status
   is
      Check : constant Status :=
        First
          (First
             (Lower ("gamma", Gamma, True),
              Positive ("r_specific", R_Specific)),
           First (Positive ("t_c", T_C), Pressure (Pe_Pc)));
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Gm : constant Real := Gamma - 1.0;
      begin
         Value :=
           F.Sqrt
             (2.0
              * Gamma
              / Gm
              * R_Specific
              * T_C
              * (-F.Exp_M1 (Gm / Gamma * F.Ln (Pe_Pc))));
      end;
      return Ok;
   end Exhaust_Velocity;

   function Area_Ratio_From_Mach
     (Gamma, Mach : Real; Value : out Real) return Status
   is
      Check : constant Status :=
        First (Lower ("gamma", Gamma, True), Positive ("mach", Mach));
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Gm : constant Real := Gamma - 1.0;
         Gp : constant Real := Gamma + 1.0;
         L  : constant Real := -F.Ln_1p (Gm / 2.0);
      begin
         Value :=
           F.Exp (Gp / (2.0 * Gm) * (F.Ln_1p (Gm / 2.0 * Mach * Mach) + L))
           / Mach;
      end;
      return Ok;
   end Area_Ratio_From_Mach;

   function Pressure_Ratio_From_Mach
     (Gamma, Mach : Real; Value : out Real) return Status
   is
      Check : constant Status :=
        First (Lower ("gamma", Gamma, True), Positive ("mach", Mach));
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Gm : constant Real := Gamma - 1.0;
      begin
         Value := F.Exp (-Gamma / Gm * F.Ln_1p (Gm / 2.0 * Mach * Mach));
      end;
      return Ok;
   end Pressure_Ratio_From_Mach;

   function Mach_From_Area_Ratio
     (Gamma, Area_Ratio : Real; Supersonic : Boolean; Value : out Real)
      return Status
   is
      Check     : constant Status :=
        First
          (Lower ("gamma", Gamma, True),
           Lower ("area_ratio", Area_Ratio, False));
      Target    : Real;
      function Eval (Mach : Real; V : out Real) return Status;
      function Eval (Mach : Real; V : out Real) return Status is
         A : Real;
         S : constant Status := Area_Ratio_From_Mach (Gamma, Mach, A);
      begin
         V := F.Ln (A) - Target;
         return S;
      end Eval;
      End_Value : Real := (if Supersonic then 2.0 else 0.5);
      Factor    : constant Real := End_Value;
      Limit     : constant Natural := (if Supersonic then 64 else 200);
      Step      : Natural := 0;
      V         : Real;
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      elsif Area_Ratio = 1.0 then
         Value := 1.0;
         return Ok;
      end if;
      Target := F.Ln (Area_Ratio);
      loop
         declare
            S : constant Status := Eval (End_Value, V);
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
         if V > 0.0 then
            return
              (if Supersonic
               then R.Root (Eval'Access, 1.0, End_Value, Value)
               else R.Root (Eval'Access, End_Value, 1.0, Value));
         end if;
         exit when Step = Limit;
         End_Value := End_Value * Factor;
         Step := Step + 1;
      end loop;
      return R.Missing ("no Mach number bracket in the search range");
   end Mach_From_Area_Ratio;

   function Normal_Shock
     (Gamma, Mach : Real; Value : out Shock_Values) return Status
   is
      Check : constant Status :=
        First (Lower ("gamma", Gamma, True), Lower ("mach", Mach, False));
   begin
      Value := [others => 0.0];
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Gm      : constant Real := Gamma - 1.0;
         Gp      : constant Real := Gamma + 1.0;
         M2m1    : constant Real := (Mach - 1.0) * (Mach + 1.0);
         Dp      : constant Real := 2.0 * (Gamma / Gp) * M2m1;
         Dr      : constant Real := 2.0 * M2m1 / (Gp + Gm * M2m1);
         Press   : constant Real := 1.0 + Dp;
         Density : constant Real := 1.0 + Dr;
      begin
         Value :=
           [F.Sqrt ((1.0 + Gm / Gp * M2m1) / Press),
            Press,
            Density,
            Press / Density,
            F.Exp ((Gamma * F.Ln_1p (Dr) - F.Ln_1p (Dp)) / Gm)];
      end;
      return Ok;
   end Normal_Shock;

   function Mach_From_Shock_Pressure_Ratio
     (Gamma, P2_P1 : Real; Value : out Real) return Status
   is
      Check : constant Status :=
        First (Lower ("gamma", Gamma, True), Lower ("p2_p1", P2_P1, False));
   begin
      Value := 0.0;
      if Check.Kind /= Success then
         return Check;
      end if;
      Value := F.Sqrt (1.0 + (P2_P1 - 1.0) * ((Gamma + 1.0) / Gamma / 2.0));
      return Ok;
   end Mach_From_Shock_Pressure_Ratio;
end Ricemath_Combustion_Rocket_Gamma;

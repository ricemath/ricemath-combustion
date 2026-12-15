with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Reaction is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Positive (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) and then V > 0.0
       then Ok
       else R.Invalid (Name, "must be finite and greater than 0"));

   function Finite (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) then Ok else R.Invalid (Name, "must be finite"));

   function Nonnegative (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) and then V >= 0.0
       then Ok
       else R.Invalid (Name, "must be finite and nonnegative"));

   function Check_Vector (Name : String; V : Real_Array) return Status
   is (if (for all X of V => F.Is_Finite (X))
       then Ok
       else R.Invalid (Name, "each value must be finite"));

   function Check_Nu (Count : Natural; Nu : Real_Array) return Status
   is (if Nu'Length /= Count
       then R.Invalid ("nu", "must have one value per species")
       else Check_Vector ("nu", Nu));

   function Element_Totals
     (Formula : Real_Array; N : Real_Array; B : out Real_Array) return Status
   is
      Bad : Boolean := False;
      S   : Status := Ok;
   begin
      B := [others => 0.0];
      if B'Length = 0 then
         return R.Invalid ("b", "must not be empty");
      end if;
      for V of N loop
         Bad := Bad or else not F.Is_Finite (V) or else V < 0.0;
      end loop;
      if Bad or else N'Length * B'Length /= Formula'Length then
         return R.Invalid ("n", "invalid moles or formula dimensions");
      end if;
      S := Check_Vector ("formula", Formula);
      if S.Kind /= Success then
         return S;
      end if;
      for I in 0 .. B'Length - 1 loop
         for J in 0 .. N'Length - 1 loop
            B (B'First + I) :=
              B (B'First + I)
              + Formula (Formula'First + I * N'Length + J) * N (N'First + J);
         end loop;
      end loop;
      return Ok;
   end Element_Totals;

   function Stoichiometric_Ratio
     (Valence, Fuel, Oxidizer : Real_Array; Value : out Real) return Status
   is
      Vf : Real := 0.0;
      Vo : Real := 0.0;
      S  : Status := Ok;
   begin
      Value := 0.0;
      if Fuel'Length /= Valence'Length then
         return R.Invalid ("fuel", "must have one value per element");
      elsif Oxidizer'Length /= Valence'Length then
         return R.Invalid ("oxidizer", "must have one value per element");
      end if;
      S := Check_Vector ("valence", Valence);
      if S.Kind = Success then
         S := Check_Vector ("fuel", Fuel);
      end if;
      if S.Kind = Success then
         S := Check_Vector ("oxidizer", Oxidizer);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      for I in 0 .. Valence'Length - 1 loop
         Vf := Vf + Valence (Valence'First + I) * Fuel (Fuel'First + I);
         Vo :=
           Vo + Valence (Valence'First + I) * Oxidizer (Oxidizer'First + I);
      end loop;
      if Vf <= 0.0 or else Vo >= 0.0 then
         return
           R.Missing ("fuel sum must be positive and oxidizer sum negative");
      end if;
      Value := -Vf / Vo;
      return Ok;
   end Stoichiometric_Ratio;

   function Equivalence_Ratio
     (Valence, Fuel, Oxidizer : Real_Array; Ratio : Real; Value : out Real)
      return Status
   is
      Stoich : Real;
      S      : Status :=
        Stoichiometric_Ratio (Valence, Fuel, Oxidizer, Stoich);
   begin
      Value := 0.0;
      if S.Kind = Success then
         S := Positive ("ratio", Ratio);
      end if;
      if S.Kind = Success then
         Value := Stoich / Ratio;
      end if;
      return S;
   end Equivalence_Ratio;

   type Property is (Enthalpy, Gibbs, Entropy, Heat_Capacity);
   function Sum_Nu
     (Sp    : Thermo_Array;
      Nu    : Real_Array;
      T     : Real;
      P     : Property;
      Total : out Real) return Status;
   function Sum_Nu
     (Sp    : Thermo_Array;
      Nu    : Real_Array;
      T     : Real;
      P     : Property;
      Total : out Real) return Status
   is
      S : Status := Check_Nu (Sp'Length, Nu);
      V : Real;
   begin
      Total := 0.0;
      if S.Kind /= Success then
         return S;
      end if;
      for I in 0 .. Sp'Length - 1 loop
         case P is
            when Enthalpy      => S := H_RT (Sp (Sp'First + I).all, T, V);
            when Gibbs         => S := G_RT (Sp (Sp'First + I).all, T, V);
            when Entropy       => S := S_R (Sp (Sp'First + I).all, T, V);
            when Heat_Capacity => S := Cp_R (Sp (Sp'First + I).all, T, V);
         end case;
         if S.Kind /= Success then
            return S;
         end if;
         Total := Total + Nu (Nu'First + I) * V;
      end loop;
      return Ok;
   end Sum_Nu;

   function Reaction_H_R
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status
   is
      S : constant Status := Sum_Nu (Sp, Nu, T, Enthalpy, Value);
   begin
      Value := T * Value;
      return S;
   end Reaction_H_R;

   function Reaction_Ln_Kp
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status
   is
      S : constant Status := Sum_Nu (Sp, Nu, T, Gibbs, Value);
   begin
      Value := -Value;
      return S;
   end Reaction_Ln_Kp;

   function Reaction_S_R
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status
   is (Sum_Nu (Sp, Nu, T, Entropy, Value));

   function Reaction_Cp_R
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status
   is (Sum_Nu (Sp, Nu, T, Heat_Capacity, Value));

   function Reaction_Ln_Kc
     (Sp       : Thermo_Array;
      Nu       : Real_Array;
      T, P_Ref : Real;
      Value    : out Real) return Status
   is
      S  : Status := Check_Nu (Sp'Length, Nu);
      Kp : Real;
      Dn : Real := 0.0;
   begin
      Value := 0.0;
      if S.Kind = Success then
         S := Positive ("p_ref", P_Ref);
      end if;
      if S.Kind = Success then
         S := Reaction_Ln_Kp (Sp, Nu, T, Kp);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      for V of Nu loop
         Dn := Dn + V;
      end loop;
      Value := Kp - Dn * F.Ln (Data.Gas_Constant * T / P_Ref);
      return Ok;
   end Reaction_Ln_Kc;

   function Arrhenius_Rate
     (A, B, Ea_R, T : Real; Value : out Real) return Status
   is
      S : Status := Positive ("a", A);
   begin
      Value := 0.0;
      if S.Kind = Success then
         S := Finite ("b", B);
      end if;
      if S.Kind = Success then
         S := Finite ("ea_r", Ea_R);
      end if;
      if S.Kind = Success then
         S := Positive ("t", T);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      Value := F.Exp (F.Ln (A) + B * F.Ln (T) - Ea_R / T);
      return Finite ("result", Value);
   end Arrhenius_Rate;

   function Reverse_Rate_Constant
     (Kf, Ln_Kc : Real; Value : out Real) return Status
   is
      S : Status := Nonnegative ("kf", Kf);
   begin
      Value := 0.0;
      if S.Kind = Success then
         S := Finite ("ln_kc", Ln_Kc);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      Value := Kf * F.Exp (-Ln_Kc);
      return Finite ("result", Value);
   end Reverse_Rate_Constant;

   function Rate_Of_Progress
     (Kf, Kr : Real; Conc, Nu : Real_Array; Value : out Real) return Status
   is
      S       : Status := Nonnegative ("kf", Kf);
      Forward : Real := Kf;
      Backward : Real := Kr;
   begin
      Value := 0.0;
      if S.Kind = Success then
         S := Nonnegative ("kr", Kr);
      end if;
      if S.Kind = Success and then Conc'Length /= Nu'Length then
         S := R.Invalid ("conc", "must match nu length");
      end if;
      if S.Kind = Success then
         for C of Conc loop
            if not F.Is_Finite (C) or else C < 0.0 then
               return R.Invalid ("conc", "must be finite and nonnegative");
            end if;
         end loop;
         S := Check_Nu (Nu'Length, Nu);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      for I in 0 .. Nu'Length - 1 loop
         declare
            C : constant Real := Conc (Conc'First + I);
            V : constant Real := Nu (Nu'First + I);
         begin
            if V < 0.0 then
               Forward := Forward * F.Powf (C, -V);
            end if;
            if V > 0.0 then
               Backward := Backward * F.Powf (C, V);
            end if;
         end;
      end loop;
      Value := Forward - Backward;
      return Finite ("result", Value);
   end Rate_Of_Progress;
end Ricemath_Combustion_Reaction;

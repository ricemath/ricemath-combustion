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
      Bad : constant Boolean :=
        (for some V of N => not F.Is_Finite (V) or else V < 0.0);
      S   : constant Status := Check_Vector ("formula", Formula);
   begin
      B := [others => 0.0];
      if B'Length = 0 then
         return R.Invalid ("b", "must not be empty");
      end if;
      if Bad or else N'Length * B'Length /= Formula'Length then
         return R.Invalid ("n", "invalid moles or formula dimensions");
      end if;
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
   begin
      Value := 0.0;
      if Fuel'Length /= Valence'Length then
         return R.Invalid ("fuel", "must have one value per element");
      elsif Oxidizer'Length /= Valence'Length then
         return R.Invalid ("oxidizer", "must have one value per element");
      end if;
      for Step in 1 .. 3 loop
         declare
            S : constant Status :=
              (case Step is
                 when 1      => Check_Vector ("valence", Valence),
                 when 2      => Check_Vector ("fuel", Fuel),
                 when others => Check_Vector ("oxidizer", Oxidizer));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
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
      S      : constant Status :=
        Stoichiometric_Ratio (Valence, Fuel, Oxidizer, Stoich);
      P      : constant Status := Positive ("ratio", Ratio);
   begin
      Value := 0.0;
      if S.Kind /= Success then
         return S;
      elsif P.Kind /= Success then
         return P;
      end if;
      Value := Stoich / Ratio;
      return Ok;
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
      S : constant Status := Check_Nu (Sp'Length, Nu);
      V : Real;
      function Evaluate (I : Natural; V : out Real) return Status;
      function Evaluate (I : Natural; V : out Real) return Status is
      begin
         case P is
            when Enthalpy      =>
               return H_RT (Sp (Sp'First + I).all, T, V);

            when Gibbs         =>
               return G_RT (Sp (Sp'First + I).all, T, V);

            when Entropy       =>
               return S_R (Sp (Sp'First + I).all, T, V);

            when Heat_Capacity =>
               return Cp_R (Sp (Sp'First + I).all, T, V);
         end case;
      end Evaluate;
   begin
      Total := 0.0;
      if S.Kind /= Success then
         return S;
      end if;
      for I in 0 .. Sp'Length - 1 loop
         declare
            Error : constant Status := Evaluate (I, V);
         begin
            if Error.Kind /= Success then
               return Error;
            end if;
         end;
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
      if S.Kind = Success then
         Value := T * Value;
      end if;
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
     (Sp : Thermo_Array; Nu : Real_Array; T, P_Ref : Real; Value : out Real)
      return Status
   is
      Kp : Real;
      Dn : Real := 0.0;
   begin
      Value := 0.0;
      for Step in 1 .. 3 loop
         declare
            S : constant Status :=
              (case Step is
                 when 1      => Check_Nu (Sp'Length, Nu),
                 when 2      => Positive ("p_ref", P_Ref),
                 when others => Reaction_Ln_Kp (Sp, Nu, T, Kp));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
      for V of Nu loop
         Dn := Dn + V;
      end loop;
      Value := Kp - Dn * F.Ln (Data.Gas_Constant * T / P_Ref);
      return Ok;
   end Reaction_Ln_Kc;

   function Arrhenius_Rate
     (A, B, Ea_R, T : Real; Value : out Real) return Status is
   begin
      Value := 0.0;
      for Step in 1 .. 4 loop
         declare
            S : constant Status :=
              (case Step is
                 when 1      => Positive ("a", A),
                 when 2      => Finite ("b", B),
                 when 3      => Finite ("ea_r", Ea_R),
                 when others => Positive ("t", T));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
      Value := F.Exp (F.Ln (A) + B * F.Ln (T) - Ea_R / T);
      return Finite ("result", Value);
   end Arrhenius_Rate;

   function Reverse_Rate_Constant
     (Kf, Ln_Kc : Real; Value : out Real) return Status
   is
      S : constant Status := Nonnegative ("kf", Kf);
      C : constant Status := Finite ("ln_kc", Ln_Kc);
   begin
      Value := 0.0;
      if S.Kind /= Success then
         return S;
      elsif C.Kind /= Success then
         return C;
      end if;
      Value := Kf * F.Exp (-Ln_Kc);
      return Finite ("result", Value);
   end Reverse_Rate_Constant;

   function Rate_Of_Progress
     (Kf, Kr : Real; Conc, Nu : Real_Array; Value : out Real) return Status
   is
      Forward  : Real := Kf;
      Backward : Real := Kr;
   begin
      Value := 0.0;
      for Step in 1 .. 5 loop
         declare
            S : constant Status :=
              (case Step is
                 when 1      => Nonnegative ("kf", Kf),
                 when 2      => Nonnegative ("kr", Kr),
                 when 3      =>
                   (if Conc'Length /= Nu'Length
                    then R.Invalid ("conc", "must match nu length")
                    else Ok),
                 when 4      =>
                   (if (for some C of Conc =>
                          not F.Is_Finite (C) or else C < 0.0)
                    then R.Invalid ("conc", "must be finite and nonnegative")
                    else Ok),
                 when others => Check_Nu (Nu'Length, Nu));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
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

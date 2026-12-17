with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Falloff is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok    : constant Status := (Success, 0, 0, "", "");
   Ln_10 : constant Real := Real (Long_Float'(2.302585092994045684));

   type Base is record
      Present : Boolean;
      Kl      : Real;
      Lg_Pr   : Real;
   end record;

   function Positive (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) and then V > 0.0
       then Ok
       else R.Invalid (Name, "must be finite and greater than 0"));
   function Finite (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) then Ok else R.Invalid (Name, "must be finite"));

   function Falloff_Base
     (K0, Kinf, M : Real; B : out Base) return Status;

   --  Checks k0, kinf and m, then gives the Lindemann value and log10 Pr.
   function Falloff_Base
     (K0, Kinf, M : Real; B : out Base) return Status
   is
   begin
      B := (False, 0.0, 0.0);
      for Step in 1 .. 2 loop
         declare
            S : constant Status :=
              (if Step = 1
               then Positive ("k0", K0)
               else Positive ("kinf", Kinf));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
      if not F.Is_Finite (M) or else M < 0.0 then
         return R.Invalid ("m", "must be finite and nonnegative");
      end if;
      if M > 0.0 then
         declare
            --  Logarithms, so that k0 * m cannot overflow.
            Ln_Pr : constant Real := F.Ln (K0) + F.Ln (M) - F.Ln (Kinf);
         begin
            B := (True, Kinf / (1.0 + F.Exp (-Ln_Pr)), Ln_Pr / Ln_10);
         end;
      end if;
      return Ok;
   end Falloff_Base;

   function Finish (Result : Real; Value : out Real) return Status;
   function Finish (Result : Real; Value : out Real) return Status is
      S : constant Status := Finite ("result", Result);
   begin
      Value := (if S.Kind = Success then Result else 0.0);
      return S;
   end Finish;

   function Falloff_Rate_Lindemann
     (K0, Kinf, M : Real; Value : out Real) return Status
   is
      B : Base;
      S : constant Status := Falloff_Base (K0, Kinf, M, B);
   begin
      Value := 0.0;
      if S.Kind /= Success or else not B.Present then
         return S;
      end if;
      return Finish (B.Kl, Value);
   end Falloff_Rate_Lindemann;

   function Falloff_Rate_Troe
     (K0, Kinf, M, T : Real;
      P              : Troe_Parameters;
      Value          : out Real;
      Has_T2         : Boolean := False;
      T2             : Real := 0.0) return Status
   is
      B      : Base;
      First  : constant Status := Falloff_Base (K0, Kinf, M, B);
      A      : constant Real := P (1);
      T3     : constant Real := P (2);
      T1     : constant Real := P (3);
      F_Cent : Real;
   begin
      Value := 0.0;
      if First.Kind /= Success then
         return First;
      end if;
      for Step in 1 .. 5 loop
         declare
            S : constant Status :=
              (case Step is
                 when 1      => Positive ("t", T),
                 when 2      => Finite ("a", A),
                 when 3      => Positive ("t3", T3),
                 when 4      => Positive ("t1", T1),
                 when others => (if Has_T2 then Finite ("t2", T2) else Ok));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
      F_Cent := (1.0 - A) * F.Exp (-T / T3) + A * F.Exp (-T / T1);
      if Has_T2 then
         F_Cent := F_Cent + F.Exp (-T2 / T);
      end if;
      if not F.Is_Finite (F_Cent) or else F_Cent <= 0.0 then
         return R.Invalid ("f_cent", "must be finite and greater than 0");
      end if;
      if not B.Present then
         return Ok;
      end if;
      declare
         Lg_Fc : constant Real := F.Ln (F_Cent) / Ln_10;
         X     : constant Real := B.Lg_Pr - 0.4 - 0.67 * Lg_Fc;
         N     : constant Real := 0.75 - 1.27 * Lg_Fc;
         F1    : constant Real := X / (N - 0.14 * X);
      begin
         return
           Finish (B.Kl * F.Exp (F.Ln (F_Cent) / (1.0 + F1 * F1)), Value);
      end;
   end Falloff_Rate_Troe;

   function Falloff_Rate_Sri
     (K0, Kinf, M, T : Real; P : Sri_Parameters; Value : out Real)
      return Status
   is
      B     : Base;
      First : constant Status := Falloff_Base (K0, Kinf, M, B);
      A     : constant Real := P (1);
      Bp    : constant Real := P (2);
      C     : constant Real := P (3);
      D     : constant Real := P (4);
      E     : constant Real := P (5);
      Core  : Real;
   begin
      Value := 0.0;
      if First.Kind /= Success then
         return First;
      end if;
      for Step in 1 .. 6 loop
         declare
            S : constant Status :=
              (case Step is
                 when 1      => Positive ("t", T),
                 when 2      => Finite ("a", A),
                 when 3      => Finite ("b", Bp),
                 when 4      => Positive ("c", C),
                 when 5      => Positive ("d", D),
                 when others => Finite ("e", E));
         begin
            if S.Kind /= Success then
               return S;
            end if;
         end;
      end loop;
      Core := A * F.Exp (-Bp / T) + F.Exp (-T / C);
      if not F.Is_Finite (Core) or else Core <= 0.0 then
         return R.Invalid ("base", "must be finite and greater than 0");
      end if;
      if not B.Present then
         return Ok;
      end if;
      declare
         X    : constant Real := 1.0 / (1.0 + B.Lg_Pr * B.Lg_Pr);
         Ln_F : constant Real := F.Ln (D) + X * F.Ln (Core) + E * F.Ln (T);
      begin
         return Finish (B.Kl * F.Exp (Ln_F), Value);
      end;
   end Falloff_Rate_Sri;
end Ricemath_Combustion_Falloff;

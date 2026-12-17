with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Falloff is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok    : constant Status := (Success, 0, 0, "", "");
   Ln_10 : constant Real := Real (Long_Float'(2.302585092994045684));

   --  The first failure of two checks.
   function "and" (Left, Right : Status) return Status
   is (if Left.Kind = Success then Right else Left);
   function Positive (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) and then V > 0.0
       then Ok
       else R.Invalid (Name, "must be finite and greater than 0"));
   function Finite (Name : String; V : Real) return Status
   is (if F.Is_Finite (V) then Ok else R.Invalid (Name, "must be finite"));
   --  The checks of k0, kinf and m.
   function Inputs (K0, Kinf, M : Real) return Status
   is (Positive ("k0", K0)
       and Positive ("kinf", Kinf)
       and (if F.Is_Finite (M) and then M >= 0.0
            then Ok
            else R.Invalid ("m", "must be finite and nonnegative")));
   --  Logarithms, so that k0 * m cannot overflow. Only for M > 0.
   function Ln_Pr (K0, Kinf, M : Real) return Real
   is (F.Ln (K0) + F.Ln (M) - F.Ln (Kinf));
   function Lindemann (K0, Kinf, M : Real) return Real
   is (Kinf / (1.0 + F.Exp (-Ln_Pr (K0, Kinf, M))));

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
      S : constant Status := Inputs (K0, Kinf, M);
   begin
      Value := 0.0;
      if S.Kind /= Success or else M <= 0.0 then
         return S;
      end if;
      return Finish (Lindemann (K0, Kinf, M), Value);
   end Falloff_Rate_Lindemann;

   function Falloff_Rate_Troe
     (K0, Kinf, M, T : Real;
      P              : Troe_Parameters;
      Value          : out Real;
      Has_T2         : Boolean := False;
      T2             : Real := 0.0) return Status
   is
      A      : constant Real := P (1);
      S      : constant Status :=
        Inputs (K0, Kinf, M)
        and Positive ("t", T)
        and Finite ("a", A)
        and Positive ("t3", P (2))
        and Positive ("t1", P (3))
        and (if Has_T2 then Finite ("t2", T2) else Ok);
      F_Cent : Real;
   begin
      Value := 0.0;
      if S.Kind /= Success then
         return S;
      end if;
      F_Cent := (1.0 - A) * F.Exp (-T / P (2)) + A * F.Exp (-T / P (3));
      if Has_T2 then
         F_Cent := F_Cent + F.Exp (-T2 / T);
      end if;
      if not F.Is_Finite (F_Cent) or else F_Cent <= 0.0 then
         return R.Invalid ("f_cent", "must be finite and greater than 0");
      end if;
      if M <= 0.0 then
         return Ok;
      end if;
      declare
         Lg_Fc : constant Real := F.Ln (F_Cent) / Ln_10;
         X     : constant Real :=
           Ln_Pr (K0, Kinf, M) / Ln_10 - 0.4 - 0.67 * Lg_Fc;
         N     : constant Real := 0.75 - 1.27 * Lg_Fc;
         F1    : constant Real := X / (N - 0.14 * X);
         Broad : constant Real := F.Exp (F.Ln (F_Cent) / (1.0 + F1 * F1));
      begin
         return Finish (Lindemann (K0, Kinf, M) * Broad, Value);
      end;
   end Falloff_Rate_Troe;

   function Falloff_Rate_Sri
     (K0, Kinf, M, T : Real; P : Sri_Parameters; Value : out Real)
      return Status
   is
      S    : constant Status :=
        Inputs (K0, Kinf, M)
        and Positive ("t", T)
        and Finite ("a", P (1))
        and Finite ("b", P (2))
        and Positive ("c", P (3))
        and Positive ("d", P (4))
        and Finite ("e", P (5));
      Core : Real;
   begin
      Value := 0.0;
      if S.Kind /= Success then
         return S;
      end if;
      Core := P (1) * F.Exp (-P (2) / T) + F.Exp (-T / P (3));
      if not F.Is_Finite (Core) or else Core <= 0.0 then
         return R.Invalid ("base", "must be finite and greater than 0");
      end if;
      if M <= 0.0 then
         return Ok;
      end if;
      declare
         Lg   : constant Real := Ln_Pr (K0, Kinf, M) / Ln_10;
         X    : constant Real := 1.0 / (1.0 + Lg * Lg);
         Ln_F : constant Real :=
           F.Ln (P (4)) + X * F.Ln (Core) + P (5) * F.Ln (T);
      begin
         return Finish (Lindemann (K0, Kinf, M) * F.Exp (Ln_F), Value);
      end;
   end Falloff_Rate_Sri;
end Ricemath_Combustion_Falloff;

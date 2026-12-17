with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   --  SPARK off: native floating point math.
package Ricemath_Combustion_Falloff with SPARK_Mode => Off is
   --  [a, t3, t1]: a has no unit, t3 and t1 are in K.
   type Troe_Parameters is array (1 .. 3) of Real;
   --  [a, b, c, d, e]: b and c are in K, the others have no unit.
   type Sri_Parameters is array (1 .. 5) of Real;

   --  kinf Pr / (1 + Pr), with Pr = k0 m / kinf, in the unit of kinf.
   --  k0 is that unit times m3/mol and m is in mol/m3; m = 0 gives 0.
   --  Errors: k0, kinf, m, then a nonfinite result. Value is 0 on error.
   function Falloff_Rate_Lindemann
     (K0, Kinf, M : Real; Value : out Real) return Status;

   --  The Lindemann value times the Troe broadening factor at T in K.
   --  T2 (K) is read only when Has_T2 is True.
   --  Errors: k0, kinf, m, t, a, t3, t1, t2, f_cent, then the result.
   function Falloff_Rate_Troe
     (K0, Kinf, M, T : Real;
      P              : Troe_Parameters;
      Value          : out Real;
      Has_T2         : Boolean := False;
      T2             : Real := 0.0) return Status;

   --  The Lindemann value times d base^x t^e (SRI) at T in K.
   --  Errors: k0, kinf, m, t, a, b, c, d, e, base, then the result.
   function Falloff_Rate_Sri
     (K0, Kinf, M, T : Real; P : Sri_Parameters; Value : out Real)
      return Status;
end Ricemath_Combustion_Falloff;

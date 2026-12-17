with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   --  SPARK off: native floating point math.
package Ricemath_Combustion_Falloff with SPARK_Mode => Off is
   --  Units, formulas and error order are those of src/falloff.rs.
   --  Value is 0 on error, and at m = 0.
   type Troe_Parameters is array (1 .. 3) of Real; --  [a, t3, t1]
   type Sri_Parameters is array (1 .. 5) of Real; --  [a, b, c, d, e]

   function Falloff_Rate_Lindemann
     (K0, Kinf, M : Real; Value : out Real) return Status;

   --  T2 (K) is read only when Has_T2 is True.
   function Falloff_Rate_Troe
     (K0, Kinf, M, T : Real;
      P              : Troe_Parameters;
      Value          : out Real;
      Has_T2         : Boolean := False;
      T2             : Real := 0.0) return Status;

   function Falloff_Rate_Sri
     (K0, Kinf, M, T : Real; P : Sri_Parameters; Value : out Real)
      return Status;
end Ricemath_Combustion_Falloff;

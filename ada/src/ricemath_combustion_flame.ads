with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function H_R
       (Sp    : Data.Thermo_Array;
        N     : Data.Real_Array;
        T     : Real;
        Value : out Real) return Status;
   --  Flame sums and root searches use native floating point outside SPARK.
package Ricemath_Combustion_Flame with SPARK_Mode => Off is
   use Data;
   --  U/R = H/R - (sum n_j) t, in mol K. Errors: those of Mixture_H_R.
   function Mixture_U_R
     (Sp : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status;
   --  T in K with H_products(T) = H_reactants(t_reactants). Errors in order:
   --  reactants, range (No_Solution), t_reactants, products; then No_Solution
   --  (no bracket) or No_Convergence.
   function Flame_Temperature_HP
     (Sp    : Thermo_Array;
      Nr    : Real_Array;
      Tr    : Real;
      Np    : Real_Array;
      Value : out Real) return Status;
   --  The same with U/R (constant volume).
   function Flame_Temperature_UV
     (Sp    : Thermo_Array;
      Nr    : Real_Array;
      Tr    : Real;
      Np    : Real_Array;
      Value : out Real) return Status;
   --  p2/p1 = (sum products) t_products / ((sum reactants) t_reactants),
   --  no unit. Errors: reactants, t_reactants, products, t_products.
   function Explosion_Pressure_Ratio
     (Nr : Real_Array; Tr : Real; Np : Real_Array; Tp : Real; Value : out Real)
      return Status;
end Ricemath_Combustion_Flame;

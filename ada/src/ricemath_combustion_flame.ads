with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function H_R
       (Thermo : Data.Thermo_Array;
        N      : Data.Real_Array;
        T      : Real;
        Value  : out Real) return Status;
   --  Flame sums and root searches use native floating point outside SPARK.
package Ricemath_Combustion_Flame with SPARK_Mode => Off is
   use Data;
   --  U/R = H/R - (sum n_j) t, in mol K. Errors: those of Mixture_H_R.
   function Mixture_U_R
     (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status;
   --  T in K with H_products(T) = H_reactants(t_reactants). Errors in order:
   --  reactants, range (No_Solution), t_reactants, products; then No_Solution
   --  (no bracket) or No_Convergence.
   function Flame_Temperature_HP
     (Thermo      : Thermo_Array;
      Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      Value       : out Real) return Status;
   --  The same with U/R (constant volume).
   function Flame_Temperature_UV
     (Thermo      : Thermo_Array;
      Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      Value       : out Real) return Status;
   --  H_products/R = H_reactants/R - heat_loss_r, in K (loss in mol K).
   --  Errors: reactants, range, t_reactants, products, heat_loss_r.
   function Flame_Temperature_HP_Loss
     (Thermo      : Thermo_Array;
      Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      Heat_Loss_R : Real;
      Value       : out Real) return Status;
   --  Reactant temperature in K with H_reactants(T) = H_products(t_flame).
   --  Errors: reactants, products, range, t_flame.
   function Preheat_Temperature_HP
     (Thermo              : Thermo_Array;
      Reactants, Products : Real_Array;
      T_Flame             : Real;
      Value               : out Real) return Status;
   --  p2/p1 = (sum products) t_products / ((sum reactants) t_reactants),
   --  no unit. Errors: reactants, t_reactants, products, t_products.
   function Explosion_Pressure_Ratio
     (Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      T_Products  : Real;
      Value       : out Real) return Status;
   --  Dimensionless [Mach, p2/p1, rho2/rho1, T2/T1], q_rt=q/(R*T1).
   --  h=(gamma*gamma-1)*q_rt/(2*gamma), Mach=sqrt(1+h)+sqrt(h).
   --  Invalid_Input: gamma finite >1, then q_rt finite >=0.
   --  No_Solution: nonfinite state. Value has four elements.
   function CJ_Detonation
     (Gamma, Q_RT : Real; Value : out Real_Array) return Status
   with Pre => Value'Length = 4;
end Ricemath_Combustion_Flame;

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
   --  As Flame_Temperature_HP, with H_products(T) = H_reactants(t_reactants)
   --  - Heat_Loss_R (K). Errors in order: reactants, range, t_reactants,
   --  products, heat_loss_r; then No_Solution or No_Convergence.
   function Flame_Temperature_HP_Loss
     (Sp          : Thermo_Array;
      Nr          : Real_Array;
      Tr          : Real;
      Np          : Real_Array;
      Heat_Loss_R : Real;
      Value       : out Real) return Status;
   --  Reactant temperature in K with H_reactants(T) = H_products(t_flame).
   --  Errors in order: reactants, products, range, t_flame; then No_Solution
   --  or No_Convergence.
   function Preheat_Temperature_HP
     (Sp     : Thermo_Array;
      Nr, Np : Real_Array;
      T_Flame : Real;
      Value  : out Real) return Status;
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
   --  Chapman-Jouguet state, no unit: wave Mach number relative to the
   --  unburned gas, p2/p1, rho2/rho1 and T2/T1 (the order of the Rust array).
   type CJ_Values is record
      Mach      : Real;
      P_Ratio   : Real;
      Rho_Ratio : Real;
      T_Ratio   : Real;
   end record;
   --  One gamma on both sides. Gamma: finite, above 1. Q_RT = q/(R T1):
   --  finite, at least 0, no unit. Q_RT = 0 gives all ones. Errors, in
   --  order: gamma, q_rt (Invalid_Input); No_Solution for a result that is
   --  not finite.
   function CJ_Detonation
     (Gamma, Q_RT : Real; Value : out CJ_Values) return Status;
end Ricemath_Combustion_Flame;

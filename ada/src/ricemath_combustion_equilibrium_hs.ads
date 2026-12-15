with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real)
        return Ricemath_Combustion.Status;
   with
     function H_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real)
        return Ricemath_Combustion.Status;
   with
     function S_R
       (Species : Data.Thermo'Class; T : Real; V : out Real)
        return Ricemath_Combustion.Status;
   --  Equilibrium temperature searches use native floating point outside SPARK.
package Ricemath_Combustion_Equilibrium_HS with SPARK_Mode => Off is
   --  Root of H(n_eq(t),t)/R - h_r, with TP equilibrium and warm starts.
   --  H_R is in mol K, P_Ratio is dimensionless, result T in K and N in mol.
   --  System must be valid as in System::new. Errors in order: h_r,
   --  p_ratio, tol, max_iter, n length, work length (Invalid_Input),
   --  disjoint ranges (No_Solution), then TP and root errors.
   function Equilibrium_HP
     (System       : Data.System;
      H_R, P_Ratio : Real;
      Options      : Data.Options;
      N, Work      : in out Data.Real_Array;
      Result       : out Data.Equilibrium) return Ricemath_Combustion.Status;
   --  Root of S(n_eq(t),t,p)/R - s_r, including ideal mixing.
   --  S_R is in mol, P_Ratio is dimensionless, result T in K and N in mol.
   --  Errors as HP, with s_r in place of h_r. No_Solution at a solvable
   --  range edge; No_Convergence and Singular propagate after retry.
   function Equilibrium_SP
     (System       : Data.System;
      S_R, P_Ratio : Real;
      Options      : Data.Options;
      N, Work      : in out Data.Real_Array;
      Result       : out Data.Equilibrium) return Ricemath_Combustion.Status;
end Ricemath_Combustion_Equilibrium_HS;

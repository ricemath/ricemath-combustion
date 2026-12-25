with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   with
     function H_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   with
     function Cp_R
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   --  Dense solves and logarithms use native math outside SPARK.
package Ricemath_Combustion_Equilibrium_Newton with SPARK_Mode => Off is
   --  (e+2)*(e+2) + (e+2) + 2*species values, not bytes. No errors.
   function Equilibrium_Newton_Work_Len
     (Elements, Species : Natural) return Natural;

   --  Equilibrium at T (K) and P_Ratio, with the temperature row d ln t = 0.
   --  N is in mol (warm start when all positive and finite). Work holds at
   --  least Equilibrium_Newton_Work_Len values.
   --  Errors in order: No_Solution for disjoint ranges; t (Invalid_Input or
   --  Out_Of_Range); p_ratio, tol, max_iter, n, work (Invalid_Input).
   --  Species errors, Singular and No_Convergence pass through.
   function Equilibrium_Newton_TP
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Data.Equilibrium) return Ricemath_Combustion.Status;

   --  Assigned enthalpy H_R (H/R, mol K); finds T from T_Start (K).
   --  Errors as TP, with h_r not finite as Invalid_Input (checked first) and
   --  t_start in place of t.
   function Equilibrium_Newton_HP
     (System         : Data.System;
      H_R, P_Ratio   : Real;
      T_Start        : Real;
      Options        : Data.Options;
      N, Work        : in out Data.Real_Array;
      Result         : out Data.Equilibrium) return Ricemath_Combustion.Status;

   --  Assigned entropy S_R (S/R, mol, with the mixing term); as HP.
   function Equilibrium_Newton_SP
     (System         : Data.System;
      S_R, P_Ratio   : Real;
      T_Start        : Real;
      Options        : Data.Options;
      N, Work        : in out Data.Real_Array;
      Result         : out Data.Equilibrium) return Ricemath_Combustion.Status;
end Ricemath_Combustion_Equilibrium_Newton;

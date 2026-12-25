with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   --  Dense solves and logarithms use native math outside SPARK.
package Ricemath_Combustion_Equilibrium_Condensed with SPARK_Mode => Off is
   --  (e+s+2)*(e+s+2) + (e+s+2) + 4*s values, not bytes. No errors.
   function Equilibrium_Condensed_Work_Len
     (Elements, Species : Natural) return Natural;

   --  Gas and pure condensed species at T (K) and P_Ratio. The first
   --  Gas_Species species are gases; the others are pure solids or liquids.
   --  N is in mol; N_Total of the result is gas mol only.
   --  Errors in order: Gas_Species (Invalid_Input, "gas_species"); a species
   --  with no atoms (Invalid_Input, "formula"); No_Solution for disjoint
   --  ranges; t (Invalid_Input or Out_Of_Range); p_ratio, tol, max_iter, n,
   --  work (Invalid_Input). Species errors, Singular and No_Convergence pass
   --  through. A Gibbs value that is not finite is Invalid_Input "thermo".
   function Equilibrium_Condensed_TP
     (System      : Data.System;
      Gas_Species : Natural;
      T, P_Ratio  : Real;
      Options     : Data.Options;
      N, Work     : in out Data.Real_Array;
      Result      : out Data.Equilibrium) return Ricemath_Combustion.Status;
end Ricemath_Combustion_Equilibrium_Condensed;

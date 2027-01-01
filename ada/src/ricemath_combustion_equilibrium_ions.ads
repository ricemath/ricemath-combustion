with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   --  Floating point logarithms and signed dense solves are outside SPARK.
package Ricemath_Combustion_Equilibrium_Ions with SPARK_Mode => Off is
   --  Count floating values, not bytes; same bound as the C ion solver.
   function Equilibrium_Ions_Work_Len
     (Elements, Species : Natural) return Natural;

   --  Ideal gas ions at T (K) and positive dimensionless P_Ratio.
   --  Charges contains one finite integer per species and at least one cation.
   --  Electron is a zero-based index of an atomless species with charge -1.
   --  Only that species may be atomless. N and totals are in mol.
   --  Check charges, electron, formula, then the TP inputs in that order.
   --  Positive finite N starts warm; other starts are reset.
   --  Invalid_Input, Out_Of_Range, No_Solution, Singular and No_Convergence
   --  use the same status record as the other generic equilibrium packages.
   function Equilibrium_Ions_TP
     (System     : Data.System;
      Charges    : Data.Real_Array;
      Electron   : Natural;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Data.Equilibrium) return Ricemath_Combustion.Status;
end Ricemath_Combustion_Equilibrium_Ions;

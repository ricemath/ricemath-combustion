with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function Cp_R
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
   --  Mixture sums use native floating point outside SPARK.
package Ricemath_Combustion_Mixture with SPARK_Mode => Off is
   use Ricemath_Combustion;
   use Data;
   --  Cp/R = sum n_j cp_j/R, in mol. Errors: n, t, species range.
   function Mixture_Cp_R
     (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status;
   --  H/R = t sum n_j h_j/(R*t), in mol K. Errors: n, t, species range.
   function Mixture_H_R
     (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status;
   --  S/R = sum n_j (s_j/R - ln(n_j/N) - ln p), in mol, for n_j > 0.
   --  Errors: n, t, p_ratio, then species range (including zero moles).
   function Mixture_S_R
     (Thermo     : Thermo_Array;
      N          : Real_Array;
      T, P_Ratio : Real;
      Value      : out Real) return Status;
   --  Root of H/R - h_r at fixed n, in K. Errors: n, h_r; No_Solution
   --  for disjoint ranges or no bracket; species errors; No_Convergence.
   function Temperature_From_Enthalpy
     (Thermo : Thermo_Array; N : Real_Array; H_R : Real; Value : out Real)
      return Status;
   --  Root of S/R - s_r at fixed n and p, in K. Errors: n, s_r, p_ratio;
   --  No_Solution for disjoint ranges or no bracket; No_Convergence.
   function Temperature_From_Entropy
     (Thermo       : Thermo_Array;
      N            : Real_Array;
      S_R, P_Ratio : Real;
      Value        : out Real) return Status;
end Ricemath_Combustion_Mixture;

with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   --  Floating point Gibbs minimization uses native math outside SPARK.
package Ricemath_Combustion_Equilibrium_TP with SPARK_Mode => Off is
   --  (elements+1)*(elements+2)+2*species values, not bytes.
   --  Counts have no units; no errors.
   function Equilibrium_Work_Len (Elements, Species : Natural) return Natural;
   --  Shared TP/HS validation: P is dimensionless, N is in mol, W is work.
   --  Invalid_Input: p_ratio, tol, max_iter, n length, work length, in order.
   function Check_Inputs
     (S : Data.System; P : Real; O : Data.Options; N, W : Data.Real_Array)
      return Ricemath_Combustion.Status;
   --  Common species range in K; No_Solution if it is empty.
   function Search_Range
     (Species : Data.Thermo_Array; Lo, Hi : out Real)
      return Ricemath_Combustion.Status;
   --  Minimize sum n_j*(g_j/(R*t)+ln(n_j/N)+ln p) subject to A*n=b.
   --  T is in K, P_Ratio has no unit, N and element totals are in mol.
   --  System must have valid species, formula and totals, as in System::new.
   --  Errors in order: No_Solution for disjoint ranges; t (Invalid_Input or
   --  Out_Of_Range); p_ratio, tol, max_iter, n, work (Invalid_Input).
   --  Species errors, Singular and No_Convergence pass through.
   --  Positive finite N starts warm; otherwise start with 0.1/species mol.
   --  Work is caller-owned; one extra iteration counts toward Max_Iter.
   function Equilibrium_TP
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Data.Equilibrium) return Ricemath_Combustion.Status;
end Ricemath_Combustion_Equilibrium_TP;

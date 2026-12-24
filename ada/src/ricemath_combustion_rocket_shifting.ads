with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function H_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function S_R
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   --  Native floating point searches are outside SPARK.
package Ricemath_Combustion_Rocket_Shifting with SPARK_Mode => Off is
   use Data;
   --  Equilibrium expansion from a chamber at rest. H_R is in mol K,
   --  Pc_Ratio and Pc_Pe have no unit, Molar_Mass is in kg/mol; velocities
   --  in m/s. Errors, in order: molar_mass (length, finite, > 0), h_r,
   --  pc_ratio, pc_pe (finite, above 1), tol, max_iter, n length, work
   --  length (Invalid_Input); pc_pe again when the exit is not below the
   --  throat. Equilibrium errors (No_Solution, No_Convergence, Singular)
   --  pass through. N is scratch and holds the last state after the call.
   function Rocket_Shifting
     (System     : Data.System;
      Molar_Mass : Real_Array;
      H_R        : Real;
      Pc_Ratio   : Real;
      Pc_Pe      : Real;
      Options    : Data.Options;
      N, Work    : in out Real_Array;
      Value      : out Rocket) return Status;
end Ricemath_Combustion_Rocket_Shifting;

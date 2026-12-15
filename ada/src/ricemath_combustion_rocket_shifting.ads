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
   --  Golden-section maximum of the mass flux on p/p_c in [0.25, 0.95].
   --  Result is the pressure ratio, no unit. Errors of Flux pass through.
   function Max_Flux
     (Flux  :
        not null access function (P : Real; V : out Real) return Status;
      Value : out Real) return Status;
   --  HP equilibrium chamber, then expansion at the chamber entropy with
   --  equilibrium at each pressure; u = sqrt(2 R (Hc - H) / m), in m/s.
   --  H_R in mol K, Molar_Mass in kg/mol, Pc_Ratio and Pc_Pe have no unit.
   --  Result temperatures are in K. N ends as the exit composition in mol.
   --  Invalid_Input in order: molar_mass (length or value not finite above
   --  0), h_r, pc_ratio, pc_pe (finite, above 1), tol, max_iter, n, work.
   --  Then pc_pe if the exit is not below the throat. Equilibrium and
   --  mixture errors pass through, including No_Solution.
   function Rocket_Shifting
     (System               : Data.System;
      Molar_Mass           : Real_Array;
      H_R, Pc_Ratio, Pc_Pe : Real;
      Options              : Data.Options;
      N, Work              : in out Real_Array;
      Result               : out Rocket) return Status;
end Ricemath_Combustion_Rocket_Shifting;

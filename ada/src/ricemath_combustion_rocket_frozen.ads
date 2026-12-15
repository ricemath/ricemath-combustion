with Ricemath_Combustion; use Ricemath_Combustion;
with Ricemath_Combustion_Mixture;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Sp : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function Cp_R
       (Sp : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function H_RT
       (Sp : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function S_R
       (Sp : Data.Thermo'Class; T : Real; V : out Real) return Status;
   --  SPARK off: native floating point sums and temperature searches.
package Ricemath_Combustion_Rocket_Frozen with SPARK_Mode => Off is
   use Data;
   --  Cp/(Cp-N), dimensionless, at t in K. Errors: n, t, species.
   function Frozen_Gamma
     (Sp : Thermo_Array; N : Real_Array; T : Real; V : out Real) return Status;
   --  sqrt(gamma N R t/m), m/s; masses in kg/mol. Errors: gamma, molar_mass.
   function Frozen_Sound_Speed
     (Sp : Thermo_Array; N, Molar_Mass : Real_Array; T : Real; V : out Real)
      return Status;
   --  u=sqrt(2 R (Hc-H)/m); throat maximizes flux. Temperatures in K,
   --  masses in kg/mol, velocities in m/s, pressure and area ratios unitless.
   --  Errors: n, molar_mass, t_c, pc_pe; mixture and root errors propagate.
   function Rocket_Frozen
     (Sp            : Thermo_Array;
      N, Molar_Mass : Real_Array;
      T_C, Pc_Pe    : Real;
      Value         : out Rocket) return Status;
   --  Golden-section maximum on [0.25,0.95]. Propagate flux errors.
   function Max_Flux
     (Flux  : not null access function (P : Real; V : out Real) return Status;
      Value : out Real) return Status;
private
   package M is new
     Ricemath_Combustion_Mixture (Real, Data, T_Range, Cp_R, H_RT, S_R);
end Ricemath_Combustion_Rocket_Frozen;

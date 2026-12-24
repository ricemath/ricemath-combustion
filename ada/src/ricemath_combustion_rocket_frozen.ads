with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function Cp_R
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function H_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function S_R
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   --  Native floating point searches are outside SPARK.
package Ricemath_Combustion_Rocket_Frozen with SPARK_Mode => Off is
   use Data;
   --  Cp / (Cp - N), no unit; Cp/R and N in mol. T is in K.
   --  Errors, in order: n, t (Invalid_Input); Out_Of_Range t outside a
   --  species range; species errors pass through.
   function Frozen_Gamma
     (Species : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status;
   --  sqrt(gamma N R t / m) in m/s, m = sum n_j M_j. Molar_Mass is in
   --  kg/mol. Errors as Frozen_Gamma, then molar_mass (length, finite, > 0).
   function Frozen_Sound_Speed
     (Species    : Thermo_Array;
      N          : Real_Array;
      Molar_Mass : Real_Array;
      T          : Real;
      Value      : out Real) return Status;
   --  Maximum of f on [0.25, 0.95] by golden section; Flux errors pass
   --  through. Result is a pressure ratio p/p_c, no unit.
   function Max_Flux
     (Flux  : not null access function (P : Real; V : out Real) return Status;
      Value : out Real) return Status;
   --  Ideal frozen expansion from a chamber at rest. T_C in K, Molar_Mass in
   --  kg/mol, Pc_Pe has no unit; velocities in m/s. Errors, in order: n,
   --  molar_mass, t_c (Invalid_Input, Out_Of_Range), pc_pe (finite, above 1;
   --  also when the exit is not below the throat); entropy inversion errors
   --  (No_Solution, No_Convergence) pass through.
   function Rocket_Frozen
     (Species    : Thermo_Array;
      N          : Real_Array;
      Molar_Mass : Real_Array;
      T_C, Pc_Pe : Real;
      Value      : out Rocket) return Status;
end Ricemath_Combustion_Rocket_Frozen;

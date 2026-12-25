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
package Ricemath_Combustion_Rocket_Finite_Area with SPARK_Mode => Off is
   use Data;
   --  Equilibrium rocket with a constant-area combustor (NASA RP-1311 Part I,
   --  sections 6.1, 6.2 and 6.4). Same maths as the Rust module
   --  rocket_finite_area.

   --  H_R is in mol K. Pinj_Ratio is the injector pressure over the species
   --  reference pressure. Pinj_Pe is injector over exit pressure (above 1).
   --  Ac_At is combustor over throat area (at least 1).
   type Finite_Area_Input is record
      H_R        : Real;
      Pinj_Ratio : Real;
      Pinj_Pe    : Real;
      Ac_At      : Real;
   end record;

   --  T in K, P_Ratio has no unit, Velocity in m/s, N_Total in mol.
   type Combustor_State is record
      T        : Real := 0.0;
      P_Ratio  : Real := 0.0;
      Velocity : Real := 0.0;
      N_Total  : Real := 0.0;
   end record;

   type Finite_Area_Rocket is record
      Injector    : Combustor_State;
      Combustor   : Combustor_State;
      P_Inf_Ratio : Real := 0.0;
      Rocket      : Data.Rocket := (others => 0.0);
   end record;

   --  Rocket_Finite_Area uses Options (sqrt (epsilon), 200).
   --  Errors, in order: molar_mass (length, finite, > 0), h_r, pinj_ratio,
   --  pinj_pe (finite, above 1), ac_at (finite, at least 1), tol, max_iter,
   --  n_injector, n_combustor, n_exit length, work length (Invalid_Input);
   --  pinj_pe again when the exit is not below the throat. Equilibrium
   --  errors pass through; bad derived states give No_Solution and an
   --  exhausted pressure iteration gives No_Convergence.
   function Rocket_Finite_Area_With_Options
     (System                          : Data.System;
      Molar_Mass                      : Real_Array;
      Input                           : Finite_Area_Input;
      Options                         : Data.Options;
      N_Injector, N_Combustor, N_Exit : in out Real_Array;
      Work                            : in out Real_Array;
      Value                           : out Finite_Area_Rocket) return Status;

   function Rocket_Finite_Area
     (System                          : Data.System;
      Molar_Mass                      : Real_Array;
      Input                           : Finite_Area_Input;
      N_Injector, N_Combustor, N_Exit : in out Real_Array;
      Work                            : in out Real_Array;
      Value                           : out Finite_Area_Rocket) return Status;
end Ricemath_Combustion_Rocket_Finite_Area;

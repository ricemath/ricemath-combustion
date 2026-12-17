with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   --  Native floating point math is outside SPARK.
package Ricemath_Combustion_Rocket_Gamma with SPARK_Mode => Off is
   type Shock_Values is array (1 .. 5) of Real;
   --  c* = sqrt(R t) / (sqrt(g) (2/(g+1))^((g+1)/(2(g-1)))), in m/s.
   --  R_Specific in J/(kg K), T_C in K. Errors, in order: gamma (finite,
   --  above 1), r_specific, t_c (finite, above 0).
   function Characteristic_Velocity
     (Gamma, R_Specific, T_C : Real; Value : out Real) return Status;
   --  Cf = sqrt(2 g^2/(g-1) (2/(g+1))^((g+1)/(g-1)) (1-pe^((g-1)/g)))
   --  + (pe - pa) area_ratio, no unit. Errors: gamma, pe_pc (finite, above
   --  0, at most 1), pa_pc (finite, at least 0), area_ratio (finite, >= 1).
   function Thrust_Coefficient
     (Gamma, Pe_Pc, Pa_Pc, Area_Ratio : Real; Value : out Real) return Status;
   --  v = sqrt(2 g/(g-1) R t (1-pe^((g-1)/g))), in m/s. Errors: gamma,
   --  r_specific, t_c, pe_pc.
   function Exhaust_Velocity
     (Gamma, R_Specific, T_C, Pe_Pc : Real; Value : out Real) return Status;
   --  A/A* as a function of Mach, no unit. Errors: gamma, mach (above 0).
   function Area_Ratio_From_Mach
     (Gamma, Mach : Real; Value : out Real) return Status;
   --  p/p0 = (1+(g-1)/2 M^2)^(-g/(g-1)), no unit. Errors: gamma, mach.
   function Pressure_Ratio_From_Mach
     (Gamma, Mach : Real; Value : out Real) return Status;
   --  Mach on the chosen branch for A/A*, no unit. Errors: gamma,
   --  area_ratio (finite, >= 1); No_Solution without a bracket; root errors.
   function Mach_From_Area_Ratio
     (Gamma, Area_Ratio : Real; Supersonic : Boolean; Value : out Real)
      return Status;
   --  Downstream [M2, p2/p1, rho2/rho1, T2/T1, p02/p01], no unit.
   --  Errors: gamma, mach (finite, >= 1).
   function Normal_Shock
     (Gamma, Mach : Real; Value : out Shock_Values) return Status;
   --  Upstream Mach from p2/p1, no unit. Errors: gamma, p2_p1 (>= 1).
   function Mach_From_Shock_Pressure_Ratio
     (Gamma, P2_P1 : Real; Value : out Real) return Status;
end Ricemath_Combustion_Rocket_Gamma;

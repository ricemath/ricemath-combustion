with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with procedure T_Range (Species : Data.Thermo'Class; Lo, Hi : out Real);
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   with
     function H_RT
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   with
     function Cp_R
       (Species : Data.Thermo'Class; T : Real; Value : out Real)
        return Ricemath_Combustion.Status;
   --  Dense solves and square roots use native math outside SPARK.
package Ricemath_Combustion_Equilibrium_Derivatives
  with SPARK_Mode => Off
is
   --  Heat capacities, volume derivatives and exponents of the gas phase.
   --  Cp_R and Cv_R are in units of R for the moles of B; others have no unit.
   type Derivatives is record
      Equilibrium : Data.Equilibrium;
      Cp_R        : Real;
      Cv_R        : Real;
      Dlnv_Dlnt   : Real;
      Dlnv_Dlnp   : Real;
      Gamma       : Real;
      Gamma_S     : Real;
   end record;

   --  2*(e+1)**2 + 2*(e+1) + 2*species values, not bytes. No errors.
   function Equilibrium_Derivatives_Work_Len
     (Elements, Species : Natural) return Natural;

   --  Equilibrium at T (K) and P_Ratio, then cp, cv and the exponents.
   --  Errors: those of Equilibrium_TP (short work is Invalid_Input "work");
   --  Singular when the Newton matrix is singular. N holds mol at the end.
   function Equilibrium_Derivatives
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Derivatives) return Ricemath_Combustion.Status;

   --  Sound speed in m/s: sqrt(gamma_s*N*R*t/m). Molar_Mass is in kg/mol,
   --  one finite positive value per species (Invalid_Input "molar_mass",
   --  checked first). Other errors as Equilibrium_Derivatives.
   function Equilibrium_Sound_Speed
     (System     : Data.System;
      T, P_Ratio : Real;
      Molar_Mass : Data.Real_Array;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Speed      : out Real) return Ricemath_Combustion.Status;
end Ricemath_Combustion_Equilibrium_Derivatives;

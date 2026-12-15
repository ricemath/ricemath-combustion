with Ricemath_Combustion; use Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   with
     function H_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function G_RT
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function S_R
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   with
     function Cp_R
       (Species : Data.Thermo'Class; T : Real; V : out Real) return Status;
   --  Reaction sums use native floating point outside SPARK.
package Ricemath_Combustion_Reaction with SPARK_Mode => Off is
   use Data;
   --  b_i = sum_j formula(i,j) n_j, in mol of element i. Formula is row
   --  major, one row per element. Errors: b (empty), n (moles or size),
   --  formula (not finite).
   function Element_Totals
     (Formula : Real_Array; N : Real_Array; B : out Real_Array) return Status;
   --  Moles of oxidizer per mole of fuel, no unit: -(v.f)/(v.o).
   --  Errors: fuel, oxidizer (length), valence, fuel, oxidizer (finite);
   --  No_Solution when the fuel sum <= 0 or the oxidizer sum >= 0.
   function Stoichiometric_Ratio
     (Valence, Fuel, Oxidizer : Real_Array; Value : out Real) return Status;
   --  phi = stoichiometric ratio / ratio, no unit. Errors: those of
   --  Stoichiometric_Ratio, then ratio.
   function Equivalence_Ratio
     (Valence, Fuel, Oxidizer : Real_Array; Ratio : Real; Value : out Real)
      return Status;
   --  Delta H/R = t sum nu_j h_j/(R t), in K. Errors: nu, species.
   function Reaction_H_R
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status;
   --  ln Kp = -sum nu_j g_j/(R t), no unit. Errors: nu, species.
   function Reaction_Ln_Kp
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status;
   --  Delta S/R = sum nu_j s_j/R, no unit. Errors: nu, species.
   function Reaction_S_R
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status;
   --  Delta Cp/R = sum nu_j cp_j/R, no unit. Errors: nu, species.
   function Reaction_Cp_R
     (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
      return Status;
   --  ln Kc = ln Kp - (sum nu) ln(R t/p_ref). Errors: nu, p_ref, species.
   function Reaction_Ln_Kc
     (Sp       : Thermo_Array;
      Nu       : Real_Array;
      T, P_Ref : Real;
      Value    : out Real) return Status;
   --  k = a t^b exp(-ea_r/t), with ea_r in K. Errors: a, b, ea_r, t, result.
   function Arrhenius_Rate
     (A, B, Ea_R, T : Real; Value : out Real) return Status;
   --  kr = kf exp(-ln_kc). Errors: kf, ln_kc, result.
   function Reverse_Rate_Constant
     (Kf, Ln_Kc : Real; Value : out Real) return Status;
   --  Net rate = kf prod c^-nu (nu<0) - kr prod c^nu (nu>0).
   --  Errors: kf, kr, conc (length, then values), nu, result.
   function Rate_Of_Progress
     (Kf, Kr : Real; Conc, Nu : Real_Array; Value : out Real) return Status;
end Ricemath_Combustion_Reaction;

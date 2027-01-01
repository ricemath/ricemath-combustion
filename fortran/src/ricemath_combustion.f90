! Fortran binding of the ricemath-combustion C library (capi/include/ricemath_combustion.h).
! Every function returns a status code. Zero is success. The process never stops on a bad input.
module ricemath_combustion
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_COMBUSTION_OK = 0
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_OUT_OF_RANGE = 2
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_NO_SOLUTION = 3
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_NO_CONVERGENCE = 4
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_SINGULAR = 5
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_NULL_POINTER = 6
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_PANIC = 7
  integer(c_int32_t), parameter, public :: RM_COMBUSTION_UNKNOWN_ERROR = 8

  type, bind(c), public :: rm_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_error_detail

  type, bind(c), public :: rm_thermo
    type(c_ptr) :: ctx = c_null_ptr
    real(c_double) :: t_low = 0
    real(c_double) :: t_high = 0
    type(c_funptr) :: eval = c_null_funptr
  end type rm_thermo

  type, bind(c), public :: rm_system
    type(c_ptr) :: thermo = c_null_ptr
    integer(c_size_t) :: thermo_len = 0
    type(c_ptr) :: formula = c_null_ptr
    integer(c_size_t) :: formula_len = 0
    type(c_ptr) :: b = c_null_ptr
    integer(c_size_t) :: b_len = 0
  end type rm_system

  type, bind(c), public :: rm_options
    real(c_double) :: tol = 0
    integer(c_int32_t) :: max_iter = 0
  end type rm_options

  type, bind(c), public :: rm_equilibrium
    real(c_double) :: t = 0
    real(c_double) :: n_total = 0
    integer(c_int32_t) :: iterations = 0
  end type rm_equilibrium

  type, bind(c), public :: rm_detonation
    real(c_double) :: mach = 0, p_ratio = 0, rho_ratio = 0, t_ratio = 0
  end type rm_detonation

  type, bind(c), public :: rm_rocket
    real(c_double) :: t_chamber = 0, t_throat = 0, pt_pc = 0, t_exit = 0
    real(c_double) :: velocity_exit = 0, area_ratio = 0, cstar = 0, cf = 0, isp_vacuum = 0
  end type rm_rocket

  type, bind(c), public :: rm_shock
    real(c_double) :: mach = 0, p_ratio = 0, rho_ratio = 0, t_ratio = 0, p0_ratio = 0
  end type rm_shock

  type, bind(c), public :: rm_equilibrium_derivatives
    type(rm_equilibrium) :: equilibrium
    real(c_double) :: cp_r = 0, cv_r = 0, dlnv_dlnt = 0, dlnv_dlnp = 0, gamma = 0, gamma_s = 0
  end type rm_equilibrium_derivatives

  type, bind(c), public :: rm_reflected_shock
    real(c_double) :: mach = 0, p_ratio = 0, rho_ratio = 0, t_ratio = 0
  end type rm_reflected_shock

  type, bind(c), public :: rm_combustor_state
    real(c_double) :: t = 0, p_ratio = 0, velocity = 0, n_total = 0
  end type rm_combustor_state

  type, bind(c), public :: rm_finite_area_rocket
    type(rm_combustor_state) :: injector, combustor
    real(c_double) :: p_inf_ratio = 0
    type(rm_rocket) :: rocket
  end type rm_finite_area_rocket

  interface
    function c_error_kind_name(code) bind(c, name="rm_combustion_error_kind_name") result(text)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_version() bind(c, name="rm_combustion_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function c_version
    function c_strlen(text) bind(c, name="strlen") result(n)
      import :: c_ptr, c_size_t
      type(c_ptr), value :: text
      integer(c_size_t) :: n
    end function c_strlen

    ! Returns equilibrium workspace length in float values.
    function rm_combustion_equilibrium_work_len(elements, species, out, detail) &
        bind(c, name="rm_combustion_equilibrium_work_len") result(status)
      import
      integer(c_size_t), value :: elements
      integer(c_size_t), value :: species
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_work_len
    ! Returns the workspace length of the newton equilibrium solve, in float values.
    function rm_combustion_equilibrium_newton_work_len(elements, species, out, detail) &
        bind(c, name="rm_combustion_equilibrium_newton_work_len") result(status)
      import
      integer(c_size_t), value :: elements
      integer(c_size_t), value :: species
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_newton_work_len
    ! Returns the workspace length of the derivatives equilibrium solve, in float values.
    function rm_combustion_equilibrium_derivatives_work_len(elements, species, out, detail) &
        bind(c, name="rm_combustion_equilibrium_derivatives_work_len") result(status)
      import
      integer(c_size_t), value :: elements
      integer(c_size_t), value :: species
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_derivatives_work_len
    ! Returns the workspace length of the condensed equilibrium solve, in float values.
    function rm_combustion_equilibrium_condensed_work_len(elements, species, out, detail) &
        bind(c, name="rm_combustion_equilibrium_condensed_work_len") result(status)
      import
      integer(c_size_t), value :: elements
      integer(c_size_t), value :: species
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_condensed_work_len
    ! Returns the workspace length of the ions equilibrium solve, in float values.
    function rm_combustion_equilibrium_ions_work_len(elements, species, out, detail) &
        bind(c, name="rm_combustion_equilibrium_ions_work_len") result(status)
      import
      integer(c_size_t), value :: elements
      integer(c_size_t), value :: species
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_ions_work_len
    ! Mixture heat capacity divided by R.
    function rm_combustion_mixture_cp_r(thermo, thermo_len, n, n_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_mixture_cp_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_mixture_cp_r
    ! Mixture enthalpy divided by R.
    function rm_combustion_mixture_h_r(thermo, thermo_len, n, n_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_mixture_h_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_mixture_h_r
    ! Mixture entropy divided by R.
    function rm_combustion_mixture_s_r(thermo, thermo_len, n, n_len, &
        t, p_ratio, out, detail) &
        bind(c, name="rm_combustion_mixture_s_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_mixture_s_r
    ! Temperature at fixed mixture enthalpy.
    function rm_combustion_temperature_from_enthalpy(thermo, thermo_len, n, n_len, &
        h_r, out, detail) &
        bind(c, name="rm_combustion_temperature_from_enthalpy") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: h_r
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_temperature_from_enthalpy
    ! Temperature at fixed mixture entropy.
    function rm_combustion_temperature_from_entropy(thermo, thermo_len, n, n_len, &
        s_r, p_ratio, out, detail) &
        bind(c, name="rm_combustion_temperature_from_entropy") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: s_r
      real(c_double), value :: p_ratio
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_temperature_from_entropy
    ! Equilibrium at fixed temperature and pressure.
    function rm_combustion_equilibrium_tp(system, t, p_ratio, options, &
        n, n_len, work, work_len, &
        out, detail) &
        bind(c, name="rm_combustion_equilibrium_tp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_tp
    ! Equilibrium at fixed enthalpy and pressure.
    function rm_combustion_equilibrium_hp(system, h_r, p_ratio, options, &
        n, n_len, work, work_len, &
        out, detail) &
        bind(c, name="rm_combustion_equilibrium_hp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: h_r
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_hp
    ! Equilibrium at fixed entropy and pressure.
    function rm_combustion_equilibrium_sp(system, s_r, p_ratio, options, &
        n, n_len, work, work_len, &
        out, detail) &
        bind(c, name="rm_combustion_equilibrium_sp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: s_r
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_sp
    ! Solves a dimensionless dense system in place; b receives the solution.
    function rm_combustion_solve_dense(n, a, a_len, b, &
        b_len, detail) &
        bind(c, name="rm_combustion_solve_dense") result(status)
      import
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_solve_dense
    ! Mixture internal energy divided by R.
    function rm_combustion_mixture_u_r(thermo, thermo_len, n, n_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_mixture_u_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_mixture_u_r
    ! Adiabatic flame temperature at constant pressure.
    function rm_combustion_flame_temperature_hp(thermo, thermo_len, reactants, reactants_len, &
        t_reactants, products, products_len, out, &
        detail) &
        bind(c, name="rm_combustion_flame_temperature_hp") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: reactants(*)
      integer(c_size_t), value :: reactants_len
      real(c_double), value :: t_reactants
      real(c_double), intent(in) :: products(*)
      integer(c_size_t), value :: products_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_flame_temperature_hp
    ! Adiabatic flame temperature at constant volume.
    function rm_combustion_flame_temperature_uv(thermo, thermo_len, reactants, reactants_len, &
        t_reactants, products, products_len, out, &
        detail) &
        bind(c, name="rm_combustion_flame_temperature_uv") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: reactants(*)
      integer(c_size_t), value :: reactants_len
      real(c_double), value :: t_reactants
      real(c_double), intent(in) :: products(*)
      integer(c_size_t), value :: products_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_flame_temperature_uv
    ! Closed-vessel explosion pressure ratio.
    function rm_combustion_explosion_pressure_ratio(reactants, reactants_len, t_reactants, products, &
        products_len, t_products, out, detail) &
        bind(c, name="rm_combustion_explosion_pressure_ratio") result(status)
      import
      real(c_double), intent(in) :: reactants(*)
      integer(c_size_t), value :: reactants_len
      real(c_double), value :: t_reactants
      real(c_double), intent(in) :: products(*)
      integer(c_size_t), value :: products_len
      real(c_double), value :: t_products
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_explosion_pressure_ratio
    ! Flame temperature at constant pressure with heat loss.
    function rm_combustion_flame_temperature_hp_loss(thermo, thermo_len, reactants, reactants_len, &
        t_reactants, products, products_len, heat_loss_r, &
        out, detail) &
        bind(c, name="rm_combustion_flame_temperature_hp_loss") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: reactants(*)
      integer(c_size_t), value :: reactants_len
      real(c_double), value :: t_reactants
      real(c_double), intent(in) :: products(*)
      integer(c_size_t), value :: products_len
      real(c_double), value :: heat_loss_r
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_flame_temperature_hp_loss
    ! Reactant temperature for a given flame temperature.
    function rm_combustion_preheat_temperature_hp(thermo, thermo_len, reactants, reactants_len, &
        products, products_len, t_flame, out, &
        detail) &
        bind(c, name="rm_combustion_preheat_temperature_hp") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: reactants(*)
      integer(c_size_t), value :: reactants_len
      real(c_double), intent(in) :: products(*)
      integer(c_size_t), value :: products_len
      real(c_double), value :: t_flame
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_preheat_temperature_hp
    ! Chapman-Jouguet detonation state.
    function rm_combustion_cj_detonation(gamma, q_rt, out, detail) &
        bind(c, name="rm_combustion_cj_detonation") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: q_rt
      type(rm_detonation), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_cj_detonation
    ! Element totals of a species mixture; b receives the totals.
    function rm_combustion_element_totals(formula, formula_len, n, n_len, &
        b, b_len, detail) &
        bind(c, name="rm_combustion_element_totals") result(status)
      import
      real(c_double), intent(in) :: formula(*)
      integer(c_size_t), value :: formula_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_element_totals
    ! Stoichiometric fuel-to-oxidizer ratio.
    function rm_combustion_stoichiometric_ratio(valence, valence_len, fuel, fuel_len, &
        oxidizer, oxidizer_len, out, detail) &
        bind(c, name="rm_combustion_stoichiometric_ratio") result(status)
      import
      real(c_double), intent(in) :: valence(*)
      integer(c_size_t), value :: valence_len
      real(c_double), intent(in) :: fuel(*)
      integer(c_size_t), value :: fuel_len
      real(c_double), intent(in) :: oxidizer(*)
      integer(c_size_t), value :: oxidizer_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_stoichiometric_ratio
    ! Equivalence ratio of a fuel and oxidizer mixture.
    function rm_combustion_equivalence_ratio(valence, valence_len, fuel, fuel_len, &
        oxidizer, oxidizer_len, ratio, out, &
        detail) &
        bind(c, name="rm_combustion_equivalence_ratio") result(status)
      import
      real(c_double), intent(in) :: valence(*)
      integer(c_size_t), value :: valence_len
      real(c_double), intent(in) :: fuel(*)
      integer(c_size_t), value :: fuel_len
      real(c_double), intent(in) :: oxidizer(*)
      integer(c_size_t), value :: oxidizer_len
      real(c_double), value :: ratio
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equivalence_ratio
    ! Reaction enthalpy divided by R.
    function rm_combustion_reaction_h_r(thermo, thermo_len, nu, nu_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_reaction_h_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reaction_h_r
    ! Natural logarithm of the equilibrium constant Kp.
    function rm_combustion_reaction_ln_kp(thermo, thermo_len, nu, nu_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_reaction_ln_kp") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reaction_ln_kp
    ! Reaction entropy divided by R.
    function rm_combustion_reaction_s_r(thermo, thermo_len, nu, nu_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_reaction_s_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reaction_s_r
    ! Reaction heat capacity divided by R.
    function rm_combustion_reaction_cp_r(thermo, thermo_len, nu, nu_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_reaction_cp_r") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reaction_cp_r
    ! Natural logarithm of the concentration equilibrium constant Kc.
    function rm_combustion_reaction_ln_kc(thermo, thermo_len, nu, nu_len, &
        t, p_ref, out, detail) &
        bind(c, name="rm_combustion_reaction_ln_kc") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), value :: t
      real(c_double), value :: p_ref
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reaction_ln_kc
    ! Modified Arrhenius forward rate constant.
    function rm_combustion_arrhenius_rate(a, b, ea_r, t, &
        out, detail) &
        bind(c, name="rm_combustion_arrhenius_rate") result(status)
      import
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: ea_r
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_arrhenius_rate
    ! Reverse rate constant from the forward constant and ln Kc.
    function rm_combustion_reverse_rate_constant(kf, ln_kc, out, detail) &
        bind(c, name="rm_combustion_reverse_rate_constant") result(status)
      import
      real(c_double), value :: kf
      real(c_double), value :: ln_kc
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reverse_rate_constant
    ! Net rate of progress of one reaction.
    function rm_combustion_rate_of_progress(kf, kr, conc, conc_len, &
        nu, nu_len, out, detail) &
        bind(c, name="rm_combustion_rate_of_progress") result(status)
      import
      real(c_double), value :: kf
      real(c_double), value :: kr
      real(c_double), intent(in) :: conc(*)
      integer(c_size_t), value :: conc_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_rate_of_progress
    ! Frozen specific-heat ratio of a mixture.
    function rm_combustion_frozen_gamma(thermo, thermo_len, n, n_len, &
        t, out, detail) &
        bind(c, name="rm_combustion_frozen_gamma") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_frozen_gamma
    ! Frozen sound speed of a mixture.
    function rm_combustion_frozen_sound_speed(thermo, thermo_len, n, n_len, &
        molar_mass, molar_mass_len, t, out, &
        detail) &
        bind(c, name="rm_combustion_frozen_sound_speed") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(in) :: molar_mass(*)
      integer(c_size_t), value :: molar_mass_len
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_frozen_sound_speed
    ! Frozen-composition rocket performance.
    function rm_combustion_rocket_frozen(thermo, thermo_len, n, n_len, &
        molar_mass, molar_mass_len, t_c, pc_pe, &
        out, detail) &
        bind(c, name="rm_combustion_rocket_frozen") result(status)
      import
      type(rm_thermo), intent(in) :: thermo(*)
      integer(c_size_t), value :: thermo_len
      real(c_double), intent(in) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(in) :: molar_mass(*)
      integer(c_size_t), value :: molar_mass_len
      real(c_double), value :: t_c
      real(c_double), value :: pc_pe
      type(rm_rocket), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_rocket_frozen
    ! Characteristic velocity of a perfect gas.
    function rm_combustion_characteristic_velocity(gamma, r_specific, t_c, out, &
        detail) &
        bind(c, name="rm_combustion_characteristic_velocity") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: r_specific
      real(c_double), value :: t_c
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_characteristic_velocity
    ! Thrust coefficient of a perfect gas.
    function rm_combustion_thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio, &
        out, detail) &
        bind(c, name="rm_combustion_thrust_coefficient") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: pe_pc
      real(c_double), value :: pa_pc
      real(c_double), value :: area_ratio
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_thrust_coefficient
    ! Exhaust velocity of a perfect gas.
    function rm_combustion_exhaust_velocity(gamma, r_specific, t_c, pe_pc, &
        out, detail) &
        bind(c, name="rm_combustion_exhaust_velocity") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: r_specific
      real(c_double), value :: t_c
      real(c_double), value :: pe_pc
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_exhaust_velocity
    ! Area ratio at a Mach number.
    function rm_combustion_area_ratio_from_mach(gamma, mach, out, detail) &
        bind(c, name="rm_combustion_area_ratio_from_mach") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_area_ratio_from_mach
    ! Pressure ratio at a Mach number.
    function rm_combustion_pressure_ratio_from_mach(gamma, mach, out, detail) &
        bind(c, name="rm_combustion_pressure_ratio_from_mach") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_pressure_ratio_from_mach
    ! Mach number at an area ratio; supersonic is 0 or 1.
    function rm_combustion_mach_from_area_ratio(gamma, area_ratio, supersonic, out, &
        detail) &
        bind(c, name="rm_combustion_mach_from_area_ratio") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: area_ratio
      integer(c_int32_t), value :: supersonic
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_mach_from_area_ratio
    ! Normal-shock state across a shock.
    function rm_combustion_normal_shock(gamma, mach, out, detail) &
        bind(c, name="rm_combustion_normal_shock") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      type(rm_shock), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_normal_shock
    ! Upstream Mach number from the shock pressure ratio.
    function rm_combustion_mach_from_shock_pressure_ratio(gamma, p2_p1, out, detail) &
        bind(c, name="rm_combustion_mach_from_shock_pressure_ratio") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: p2_p1
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_mach_from_shock_pressure_ratio
    ! Shifting-equilibrium rocket performance.
    function rm_combustion_rocket_shifting(system, molar_mass, molar_mass_len, h_r, &
        pc_ratio, pc_pe, options, n, &
        n_len, work, work_len, out, &
        detail) &
        bind(c, name="rm_combustion_rocket_shifting") result(status)
      import
      type(rm_system), value :: system
      real(c_double), intent(in) :: molar_mass(*)
      integer(c_size_t), value :: molar_mass_len
      real(c_double), value :: h_r
      real(c_double), value :: pc_ratio
      real(c_double), value :: pc_pe
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_rocket), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_rocket_shifting
    ! Lindemann falloff rate constant.
    function rm_combustion_falloff_rate_lindemann(k0, kinf, m, out, &
        detail) &
        bind(c, name="rm_combustion_falloff_rate_lindemann") result(status)
      import
      real(c_double), value :: k0
      real(c_double), value :: kinf
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_falloff_rate_lindemann
    ! Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1.
    function rm_combustion_falloff_rate_troe(k0, kinf, m, t, &
        a, t3, t1, t2, &
        has_t2, out, detail) &
        bind(c, name="rm_combustion_falloff_rate_troe") result(status)
      import
      real(c_double), value :: k0
      real(c_double), value :: kinf
      real(c_double), value :: m
      real(c_double), value :: t
      real(c_double), value :: a
      real(c_double), value :: t3
      real(c_double), value :: t1
      real(c_double), value :: t2
      integer(c_int32_t), value :: has_t2
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_falloff_rate_troe
    ! SRI falloff rate constant.
    function rm_combustion_falloff_rate_sri(k0, kinf, m, t, &
        a, b, c, d, &
        e, out, detail) &
        bind(c, name="rm_combustion_falloff_rate_sri") result(status)
      import
      real(c_double), value :: k0
      real(c_double), value :: kinf
      real(c_double), value :: m
      real(c_double), value :: t
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: c
      real(c_double), value :: d
      real(c_double), value :: e
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_falloff_rate_sri
    ! Equilibrium, derivative, shock and finite-area rocket calls.
    function rm_combustion_equilibrium_condensed_tp(system, gas_species, t, p_ratio, options, n,  &
        n_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_condensed_tp") result(status)
      import
      type(rm_system), value :: system
      integer(c_size_t), value :: gas_species
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_condensed_tp
    function rm_combustion_equilibrium_derivatives(system, t, p_ratio, options, n, n_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_derivatives") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium_derivatives), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_derivatives
    function rm_combustion_equilibrium_ions_tp(system, charges, charges_len, electron, t, p_ratio,  &
        options, n, n_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_ions_tp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), intent(in) :: charges(*)
      integer(c_size_t), value :: charges_len
      integer(c_size_t), value :: electron
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_ions_tp
    function rm_combustion_equilibrium_newton_hp(system, h_r, p_ratio, t_start, options, n, n_len,  &
        work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_newton_hp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: h_r
      real(c_double), value :: p_ratio
      real(c_double), value :: t_start
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_newton_hp
    function rm_combustion_equilibrium_newton_sp(system, s_r, p_ratio, t_start, options, n, n_len,  &
        work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_newton_sp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: s_r
      real(c_double), value :: p_ratio
      real(c_double), value :: t_start
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_newton_sp
    function rm_combustion_equilibrium_newton_tp(system, t, p_ratio, options, n, n_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_newton_tp") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_equilibrium), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_newton_tp
    function rm_combustion_equilibrium_sound_speed(system, t, p_ratio, molar_mass, molar_mass_len,  &
        options, n, n_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_equilibrium_sound_speed") result(status)
      import
      type(rm_system), value :: system
      real(c_double), value :: t
      real(c_double), value :: p_ratio
      real(c_double), intent(in) :: molar_mass(*)
      integer(c_size_t), value :: molar_mass_len
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n(*)
      integer(c_size_t), value :: n_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_equilibrium_sound_speed
    function rm_combustion_reflected_shock(gamma, mach, out, detail) &
        bind(c, name="rm_combustion_reflected_shock") result(status)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      type(rm_reflected_shock), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_reflected_shock
    function rm_combustion_rocket_finite_area(system, molar_mass, molar_mass_len, h_r, pinj_ratio,  &
        pinj_pe, ac_at, n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit,  &
        n_exit_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_rocket_finite_area") result(status)
      import
      type(rm_system), value :: system
      real(c_double), intent(in) :: molar_mass(*)
      integer(c_size_t), value :: molar_mass_len
      real(c_double), value :: h_r
      real(c_double), value :: pinj_ratio
      real(c_double), value :: pinj_pe
      real(c_double), value :: ac_at
      real(c_double), intent(inout) :: n_injector(*)
      integer(c_size_t), value :: n_injector_len
      real(c_double), intent(inout) :: n_combustor(*)
      integer(c_size_t), value :: n_combustor_len
      real(c_double), intent(inout) :: n_exit(*)
      integer(c_size_t), value :: n_exit_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_finite_area_rocket), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_rocket_finite_area
    function rm_combustion_rocket_finite_area_with_options(system, molar_mass, molar_mass_len, h_r,  &
        pinj_ratio, pinj_pe, ac_at, options, n_injector, n_injector_len, n_combustor,  &
        n_combustor_len, n_exit, n_exit_len, work, work_len, out, detail) &
        bind(c, name="rm_combustion_rocket_finite_area_with_options") result(status)
      import
      type(rm_system), value :: system
      real(c_double), intent(in) :: molar_mass(*)
      integer(c_size_t), value :: molar_mass_len
      real(c_double), value :: h_r
      real(c_double), value :: pinj_ratio
      real(c_double), value :: pinj_pe
      real(c_double), value :: ac_at
      type(rm_options), value :: options
      real(c_double), intent(inout) :: n_injector(*)
      integer(c_size_t), value :: n_injector_len
      real(c_double), intent(inout) :: n_combustor(*)
      integer(c_size_t), value :: n_combustor_len
      real(c_double), intent(inout) :: n_exit(*)
      integer(c_size_t), value :: n_exit_len
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_finite_area_rocket), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function rm_combustion_rocket_finite_area_with_options
    ! Returns the low-byte error kind.
    function rm_combustion_error_kind(code) &
        bind(c, name="rm_combustion_error_kind") result(status)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: status
    end function rm_combustion_error_kind
  end interface

  public :: rm_combustion_area_ratio_from_mach
  public :: rm_combustion_arrhenius_rate
  public :: rm_combustion_characteristic_velocity
  public :: rm_combustion_cj_detonation
  public :: rm_combustion_element_totals
  public :: rm_combustion_equilibrium_hp
  public :: rm_combustion_equilibrium_sp
  public :: rm_combustion_equilibrium_tp
  public :: rm_combustion_equilibrium_work_len
  public :: rm_combustion_equilibrium_newton_work_len
  public :: rm_combustion_equilibrium_derivatives_work_len
  public :: rm_combustion_equilibrium_condensed_work_len
  public :: rm_combustion_equilibrium_ions_work_len
  public :: rm_combustion_equivalence_ratio
  public :: rm_combustion_error_kind
  public :: rm_combustion_exhaust_velocity
  public :: rm_combustion_explosion_pressure_ratio
  public :: rm_combustion_falloff_rate_lindemann
  public :: rm_combustion_falloff_rate_sri
  public :: rm_combustion_falloff_rate_troe
  public :: rm_combustion_flame_temperature_hp
  public :: rm_combustion_flame_temperature_hp_loss
  public :: rm_combustion_flame_temperature_uv
  public :: rm_combustion_frozen_gamma
  public :: rm_combustion_frozen_sound_speed
  public :: rm_combustion_mach_from_area_ratio
  public :: rm_combustion_mach_from_shock_pressure_ratio
  public :: rm_combustion_mixture_cp_r
  public :: rm_combustion_mixture_h_r
  public :: rm_combustion_mixture_s_r
  public :: rm_combustion_mixture_u_r
  public :: rm_combustion_normal_shock
  public :: rm_combustion_preheat_temperature_hp
  public :: rm_combustion_pressure_ratio_from_mach
  public :: rm_combustion_rate_of_progress
  public :: rm_combustion_reaction_cp_r
  public :: rm_combustion_reaction_h_r
  public :: rm_combustion_reaction_ln_kc
  public :: rm_combustion_reaction_ln_kp
  public :: rm_combustion_reaction_s_r
  public :: rm_combustion_reverse_rate_constant
  public :: rm_combustion_rocket_frozen
  public :: rm_combustion_rocket_shifting
  public :: rm_combustion_solve_dense
  public :: rm_combustion_stoichiometric_ratio
  public :: rm_combustion_temperature_from_enthalpy
  public :: rm_combustion_temperature_from_entropy
  public :: rm_combustion_thrust_coefficient
  public :: rm_combustion_equilibrium_condensed_tp
  public :: rm_combustion_equilibrium_derivatives
  public :: rm_combustion_equilibrium_ions_tp
  public :: rm_combustion_equilibrium_newton_hp
  public :: rm_combustion_equilibrium_newton_sp
  public :: rm_combustion_equilibrium_newton_tp
  public :: rm_combustion_equilibrium_sound_speed
  public :: rm_combustion_reflected_shock
  public :: rm_combustion_rocket_finite_area
  public :: rm_combustion_rocket_finite_area_with_options
  public :: rm_error_kind_name, rm_version, rm_error_text

contains

  function from_c(text) result(s)
    type(c_ptr), intent(in) :: text
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(text)) then
      s = ""
      return
    end if
    n = int(c_strlen(text))
    call c_f_pointer(text, chars, [n])
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function from_c

  !> Name of the error kind of a status code, for example "InvalidInput".
  function rm_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = from_c(c_error_kind_name(code))
  end function rm_error_kind_name

  !> Version of the C library.
  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = from_c(c_version())
  end function rm_version

  !> One line of text for a failed call: kind name, field and reason.
  function rm_error_text(code, detail) result(s)
    integer(c_int32_t), intent(in) :: code
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    s = rm_error_kind_name(code)
    s = s // " (" // trim_c(detail%field) // ": " // trim_c(detail%reason) // ")"
  end function rm_error_text

  function trim_c(chars) result(s)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: s
    integer :: i, n
    n = 0
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function trim_c

end module ricemath_combustion

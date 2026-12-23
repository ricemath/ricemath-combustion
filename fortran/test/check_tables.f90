! Checks the equilibrium and finite-area functions of the Fortran binding against the reference
! tables of tests/data/ (equilibrium_newton.tsv, equilibrium_derivatives.tsv,
! rocket_finite_area.tsv) at the tolerance of the Rust tests. The species come from
! tests/fixtures/species.tsv; the thermo callback is a NASA 7 polynomial written here.
module tables_support
  use, intrinsic :: iso_c_binding
  use ricemath_combustion
  implicit none
  integer, parameter :: fl = 1536, maxf = 40, maxsp = 64
  type, bind(c) :: nasa7_data
    real(c_double) :: t(3)
    real(c_double) :: c(14)
  end type nasa7_data
  type :: species_row
    character(len=16) :: name = ""
    character(len=64) :: formula = ""
    real(c_double) :: mass = 0
    type(nasa7_data) :: d
  end type species_row
  type(species_row) :: table(maxsp)
  integer :: ntable = 0
  type(nasa7_data), target :: sdata(maxsp)
  type(rm_thermo), target :: th(maxsp)
  real(c_double), target :: formula(maxsp * 8)
  real(c_double), target :: bvec(8)
  integer :: bad = 0, rows = 0

contains

  function nasa_eval(ctx, kind, t) bind(c) result(v)
    type(c_ptr), value :: ctx
    integer(c_int32_t), value :: kind
    real(c_double), value :: t
    real(c_double) :: v, h, s
    type(nasa7_data), pointer :: d
    real(c_double) :: a(7)
    call c_f_pointer(ctx, d)
    if (t < d%t(2)) then
      a = d%c(1:7)
    else
      a = d%c(8:14)
    end if
    h = a(1) + t * (a(2) / 2 + t * (a(3) / 3 + t * (a(4) / 4 + t * (a(5) / 5)))) + a(6) / t
    s = a(1) * log(t) + t * (a(2) + t * (a(3) / 2 + t * (a(4) / 3 + t * (a(5) / 4)))) + a(7)
    select case (kind)
    case (0)
      v = a(1) + t * (a(2) + t * (a(3) + t * (a(4) + t * a(5))))
    case (1)
      v = h
    case (2)
      v = s
    case default
      v = h - s
    end select
  end function nasa_eval

  subroutine fail(text)
    character(len=*), intent(in) :: text
    bad = bad + 1
    if (bad <= 10) print "(a)", "FAIL " // text
  end subroutine fail

  subroutine split(text, sep, f, n)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    character(len=fl), intent(out) :: f(maxf)
    integer, intent(out) :: n
    integer :: a, b
    n = 0
    a = 1
    do
      b = index(text(a:), sep)
      n = n + 1
      if (b == 0) then
        f(n) = text(a:)
        exit
      end if
      f(n) = text(a:a + b - 2)
      a = a + b
      if (n == maxf) exit
    end do
  end subroutine split

  function getkey(inputs, key) result(v)
    character(len=*), intent(in) :: inputs, key
    character(len=:), allocatable :: v, s
    integer :: a, b
    s = ";" // inputs // ";"
    a = index(s, ";" // key // "=")
    if (a == 0) then
      v = ""
      return
    end if
    a = a + len(key) + 2
    b = index(s(a:), ";")
    v = s(a:a + b - 2)
  end function getkey

  real(c_double) function atoms(spec, elem)
    character(len=*), intent(in) :: spec, elem
    character(len=fl) :: f(maxf), g(maxf)
    integer :: n, m, i
    atoms = 0
    call split(trim(spec), ",", f, n)
    do i = 1, n
      call split(trim(f(i)), ":", g, m)
      if (trim(g(1)) == trim(elem)) read (g(2), *) atoms
    end do
  end function atoms

  subroutine open_data(unit, name, ok)
    integer, intent(out) :: unit
    character(len=*), intent(in) :: name
    logical, intent(out) :: ok
    integer :: ios
    open (newunit=unit, file="../" // name, status="old", action="read", iostat=ios)
    if (ios /= 0) open (newunit=unit, file=name, status="old", action="read", iostat=ios)
    ok = ios == 0
    if (.not. ok) call fail("cannot open " // name)
  end subroutine open_data

  subroutine load_species()
    character(len=65536) :: buf
    character(len=fl) :: f(maxf), lo(maxf), hi(maxf), halves(maxf), tt(maxf)
    integer :: unit, ios, n, m, j
    logical :: ok
    call open_data(unit, "tests/fixtures/species.tsv", ok)
    if (.not. ok) return
    do
      read (unit, "(a)", iostat=ios) buf
      if (ios /= 0) exit
      if (buf(1:1) == "#" .or. buf(1:5) == "name" // achar(9)) cycle
      call split(trim(buf), achar(9), f, n)
      if (trim(f(2)) /= "nasa7") cycle
      ntable = ntable + 1
      table(ntable)%name = trim(f(1))
      table(ntable)%formula = trim(f(3))
      read (f(4), *) table(ntable)%mass
      call split(trim(f(5)), ",", tt, m)
      do j = 1, 3
        read (tt(j), *) table(ntable)%d%t(j)
      end do
      call split(trim(f(6)), "|", halves, m)
      call split(trim(halves(1)), ",", lo, m)
      call split(trim(halves(2)), ",", hi, m)
      do j = 1, 7
        read (lo(j), *) table(ntable)%d%c(j)
        read (hi(j), *) table(ntable)%d%c(7 + j)
      end do
    end do
    close (unit)
  end subroutine load_species

  ! Builds the system of a row (the inputs column) and the molar masses.
  subroutine setup(inputs, sys, nsp, masses)
    character(len=*), intent(in) :: inputs
    type(rm_system), intent(out) :: sys
    integer, intent(out) :: nsp
    real(c_double), intent(out) :: masses(maxsp)
    character(len=fl) :: f(maxf), g(maxf)
    character(len=64) :: spform(maxsp)
    integer :: ne, i, j, k
    call split(getkey(inputs, "species"), ",", f, nsp)
    masses = 0
    do j = 1, nsp
      do k = 1, ntable
        if (trim(table(k)%name) == trim(f(j))) exit
      end do
      if (k > ntable) then
        call fail("unknown species " // trim(f(j)))
        k = 1
      end if
      sdata(j) = table(k)%d
      th(j)%ctx = c_loc(sdata(j))
      th(j)%t_low = sdata(j)%t(1)
      th(j)%t_high = sdata(j)%t(3)
      th(j)%eval = c_funloc(nasa_eval)
      masses(j) = table(k)%mass
      spform(j) = table(k)%formula
    end do
    call split(getkey(inputs, "elements"), ",", g, ne)
    do i = 1, ne
      do j = 1, nsp
        formula((i - 1) * nsp + j) = atoms(spform(j), trim(g(i)))
      end do
    end do
    call split(getkey(inputs, "b"), ",", f, k)
    do i = 1, ne
      read (f(i), *) bvec(i)
    end do
    sys%thermo = c_loc(th)
    sys%thermo_len = int(nsp, c_size_t)
    sys%formula = c_loc(formula)
    sys%formula_len = int(ne * nsp, c_size_t)
    sys%b = c_loc(bvec)
    sys%b_len = int(ne, c_size_t)
  end subroutine setup

  function default_options() result(o)
    type(rm_options) :: o
    o%tol = sqrt(epsilon(1.0d0))
    o%max_iter = 200
  end function default_options

  real(c_double) function num(inputs, key)
    character(len=*), intent(in) :: inputs, key
    character(len=64) :: text
    text = getkey(inputs, key)
    read (text, *) num
  end function num
end module tables_support

program check_tables
  use, intrinsic :: iso_c_binding
  use ricemath_combustion
  use tables_support
  implicit none

  call load_species()
  call check_newton()
  call check_derivatives()
  call check_finite_area()
  print "(a,i0,a,i0,a)", "checked ", rows, " rows, ", bad, " failures"
  if (bad /= 0 .or. rows == 0) error stop 1

contains

  subroutine check_newton()
    character(len=65536) :: buf
    character(len=fl) :: f(maxf), names(maxf)
    character(len=:), allocatable :: key, last
    integer :: unit, ios, n, nsp, j, pos
    logical :: ok
    type(rm_system) :: sys
    type(rm_equilibrium) :: eq
    type(rm_error_detail) :: detail
    real(c_double) :: masses(maxsp), nn(maxsp), work(4000), o, bound, got
    integer(c_int32_t) :: status
    character(len=:), allocatable :: in

    call open_data(unit, "tests/data/equilibrium_newton.tsv", ok)
    if (.not. ok) return
    last = ""
    do
      read (unit, "(a)", iostat=ios) buf
      if (ios /= 0) exit
      if (buf(1:1) == "#" .or. buf(1:9) == "function" // achar(9)) cycle
      call split(trim(buf), achar(9), f, n)
      in = trim(f(4))
      key = trim(f(1)) // in
      if (key /= last) then
        call setup(in, sys, nsp, masses)
        nn = 0
        work = 0
        select case (trim(f(1)))
        case ("equilibrium_newton_tp")
          status = rm_combustion_equilibrium_newton_tp(sys, num(in, "t"), num(in, "p_ratio"), &
            default_options(), nn, int(nsp, c_size_t), work, 4000_c_size_t, eq, detail)
        case ("equilibrium_newton_hp")
          status = rm_combustion_equilibrium_newton_hp(sys, num(in, "h_r"), num(in, "p_ratio"), &
            num(in, "t_start"), default_options(), nn, int(nsp, c_size_t), work, 4000_c_size_t, &
            eq, detail)
        case default
          status = rm_combustion_equilibrium_newton_sp(sys, num(in, "s_r"), num(in, "p_ratio"), &
            num(in, "t_start"), default_options(), nn, int(nsp, c_size_t), work, 4000_c_size_t, &
            eq, detail)
        end select
        last = key
        if (status /= RM_COMBUSTION_OK) call fail(trim(f(1)) // " returned a status for " // trim(f(2)))
      end if
      read (f(7), *) o
      read (f(10), *) bound
      read (f(11), *) got
      bound = bound * got
      call split(getkey(in, "species"), ",", names, n)
      if (trim(f(5)) == "t") then
        got = eq%t
      else if (trim(f(5)) == "n_total") then
        got = eq%n_total
      else
        got = 0
        pos = 0
        do j = 1, n
          if ("n:" // trim(names(j)) == trim(f(5))) pos = j
        end do
        if (pos == 0) call fail("no species for " // trim(f(5)))
        if (pos > 0) got = nn(pos)
      end if
      rows = rows + 1
      if (abs(got - o) > bound) call fail(trim(f(1)) // " " // trim(f(5)) // " differs in " // trim(f(2)))
    end do
    close (unit)
  end subroutine check_newton

  subroutine check_derivatives()
    character(len=65536) :: buf
    character(len=fl) :: f(maxf)
    integer :: unit, ios, n, nsp
    logical :: ok
    type(rm_system) :: sys
    type(rm_equilibrium_derivatives) :: der
    type(rm_error_detail) :: detail
    real(c_double) :: masses(maxsp), nn(maxsp), work(4000), o, bound, got, scale, k
    real(c_double) :: speed
    integer(c_int32_t) :: status
    character(len=:), allocatable :: in

    call open_data(unit, "tests/data/equilibrium_derivatives.tsv", ok)
    if (.not. ok) return
    do
      read (unit, "(a)", iostat=ios) buf
      if (ios /= 0) exit
      if (buf(1:1) == "#" .or. buf(1:9) == "function" // achar(9)) cycle
      call split(trim(buf), achar(9), f, n)
      in = trim(f(4))
      call setup(in, sys, nsp, masses)
      nn = 0
      work = 0
      status = rm_combustion_equilibrium_derivatives(sys, num(in, "t"), num(in, "p_ratio"), &
        default_options(), nn, int(nsp, c_size_t), work, 4000_c_size_t, der, detail)
      if (status /= RM_COMBUSTION_OK) then
        call fail("derivatives returned a status for " // trim(f(2)))
        cycle
      end if
      select case (trim(f(5)))
      case ("cp_r")
        got = der%cp_r
      case ("cv_r")
        got = der%cv_r
      case ("dlnv_dlnt")
        got = der%dlnv_dlnt
      case ("dlnv_dlnp")
        got = der%dlnv_dlnp
      case ("gamma_s")
        got = der%gamma_s
      case default
        status = rm_combustion_equilibrium_sound_speed(sys, num(in, "t"), num(in, "p_ratio"), &
          masses, int(nsp, c_size_t), default_options(), nn, int(nsp, c_size_t), work, &
          4000_c_size_t, speed, detail)
        if (status /= RM_COMBUSTION_OK) call fail("sound_speed returned a status for " // trim(f(2)))
        got = speed
      end select
      read (f(7), *) o
      read (f(10), *) scale
      read (f(11), *) k
      bound = scale * k
      rows = rows + 1
      if (abs(got - o) > bound) call fail("derivatives " // trim(f(5)) // " differs in " // trim(f(2)))
    end do
    close (unit)
  end subroutine check_derivatives

  subroutine check_finite_area()
    character(len=65536) :: buf
    character(len=fl) :: f(maxf), v(maxf)
    integer :: unit, ios, n, m, mode, j, nsp
    logical :: ok
    type(rm_system) :: sys
    type(rm_finite_area_rocket) :: fa
    type(rm_error_detail) :: detail
    real(c_double) :: mass(2), ni(2), nc(2), ne(2), work(2000), o(24), got(24), area, h_r, pinj, pe, rtol
    integer(c_int32_t) :: status

    call open_data(unit, "tests/data/rocket_finite_area.tsv", ok)
    if (.not. ok) return
    do
      read (unit, "(a)", iostat=ios) buf
      if (ios /= 0) exit
      if (buf(1:1) == "#" .or. buf(1:9) == "function" // achar(9)) cycle
      call split(trim(buf), achar(9), f, n)
      read (f(2), *) mode
      read (f(3), *) area
      read (f(4), *) h_r
      read (f(5), *) pinj
      read (f(6), *) pe
      read (f(9), *) rtol
      nsp = 1
      sdata(1)%t = [100.0d0, 1000.0d0, 6000.0d0]
      sdata(1)%c = [3.5d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, &
        3.5d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0]
      if (mode == 1) then
        nsp = 2
        sdata(1)%c = [3.5d0, 0.0001d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, &
          3.5d0, 0.0001d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0, 0.0d0]
        sdata(2)%t = sdata(1)%t
        sdata(2)%c = [4.0d0, 0.0002d0, 0.0d0, 0.0d0, 0.0d0, 1000.0d0, -3.0d0, &
          4.0d0, 0.0002d0, 0.0d0, 0.0d0, 0.0d0, 1000.0d0, -3.0d0]
        sdata(2)%c(13:14) = [1000.0d0, -3.0d0]
      end if
      do j = 1, nsp
        th(j)%ctx = c_loc(sdata(j))
        th(j)%t_low = 100.0d0
        th(j)%t_high = 6000.0d0
        th(j)%eval = c_funloc(nasa_eval)
        formula(j) = 1.0d0
      end do
      bvec(1) = 1.0d0
      mass = 0.028d0
      sys%thermo = c_loc(th)
      sys%thermo_len = int(nsp, c_size_t)
      sys%formula = c_loc(formula)
      sys%formula_len = int(nsp, c_size_t)
      sys%b = c_loc(bvec)
      sys%b_len = 1_c_size_t
      ni = 0
      nc = 0
      ne = 0
      work = 0
      status = rm_combustion_rocket_finite_area(sys, mass, int(nsp, c_size_t), h_r, pinj, pe, &
        area, ni, int(nsp, c_size_t), nc, int(nsp, c_size_t), ne, int(nsp, c_size_t), work, &
        2000_c_size_t, fa, detail)
      if (status /= RM_COMBUSTION_OK) then
        call fail("finite_area returned a status for area " // trim(f(3)))
        cycle
      end if
      got(1:9) = [fa%injector%t, fa%injector%p_ratio, fa%injector%velocity, fa%injector%n_total, &
        fa%combustor%t, fa%combustor%p_ratio, fa%combustor%velocity, fa%combustor%n_total, &
        fa%p_inf_ratio]
      got(10:18) = [fa%rocket%t_chamber, fa%rocket%t_throat, fa%rocket%pt_pc, fa%rocket%t_exit, &
        fa%rocket%velocity_exit, fa%rocket%area_ratio, fa%rocket%cstar, fa%rocket%cf, &
        fa%rocket%isp_vacuum]
      got(19:21) = 0
      if (nsp > 1) got(19:21) = [ni(2), nc(2), ne(2)]
      call split(trim(f(7)), ",", v, m)
      if (m /= 21) call fail("finite_area reference row has " // "a wrong count")
      do j = 1, min(m, 21)
        read (v(j), *) o(j)
        if (abs(got(j) - o(j)) > rtol * max(abs(o(j)), 1.0d0)) then
          call fail("finite_area differs at index " // achar(48 + j / 10) // achar(48 + mod(j, 10)) &
            // " for area " // trim(f(3)))
          exit
        end if
      end do
      rows = rows + 1
    end do
    close (unit)
  end subroutine check_finite_area

end program check_tables

! Checks the later functions of the Fortran binding. reflected_shock is compared with the reference
! file tests/data/reflected_shock.tsv at the bound of the Rust test (32 eps scale). Every other
! new function must answer bad input (an empty system) with a status, and the process must go on.
program check_functions
  use, intrinsic :: iso_c_binding
  use ricemath_combustion
  implicit none
  integer :: bad, rows
  character(len=1) :: tab

  tab = achar(9)
  bad = 0
  rows = 0
  call check_reference()
  call check_errors()
  call check_work_len()
  print "(a,i0,a,i0,a)", "checked ", rows, " rows, ", bad, " failures"
  if (bad /= 0) error stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    bad = bad + 1
    if (bad <= 10) print "(a)", "FAIL " // text
  end subroutine fail

  ! Fields of a line cut at a separator; the result holds at most 16 fields.
  subroutine cut(text, sep, f, n)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    character(len=:), allocatable, intent(out) :: f(:)
    integer, intent(out) :: n
    integer :: a, b
    allocate (character(len=max(len(text), 1)) :: f(16))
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
      if (n == 16) exit
    end do
  end subroutine cut

  subroutine four(text, v)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: v(4)
    character(len=:), allocatable :: f(:)
    integer :: n, j
    call cut(text, ",", f, n)
    v = 0
    do j = 1, min(n, 4)
      read (f(j), *) v(j)
    end do
  end subroutine four

  subroutine check_reference()
    character(len=65536) :: buf
    character(len=:), allocatable :: f(:)
    integer :: unit, ios, n
    real(c_double) :: gamma, mach, want(4), scale(4), got(4)
    type(rm_reflected_shock) :: rs
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: status
    integer :: j

    open (newunit=unit, file="../tests/data/reflected_shock.tsv", status="old", action="read", &
      iostat=ios)
    if (ios /= 0) open (newunit=unit, file="tests/data/reflected_shock.tsv", status="old", &
      action="read", iostat=ios)
    if (ios /= 0) then
      call fail("cannot open tests/data/reflected_shock.tsv")
      return
    end if
    do
      read (unit, "(a)", iostat=ios) buf
      if (ios /= 0) exit
      if (buf(1:15) /= "reflected_shock") cycle
      call cut(trim(buf), tab, f, n)
      read (f(2), *) gamma
      read (f(3), *) mach
      call four(trim(f(4)), want)
      call four(trim(f(5)), scale)
      status = rm_combustion_reflected_shock(gamma, mach, rs, detail)
      rows = rows + 1
      if (status /= RM_COMBUSTION_OK) then
        call fail("reflected_shock returned a status for " // trim(f(2)) // " " // trim(f(3)))
        cycle
      end if
      got = [rs%mach, rs%p_ratio, rs%rho_ratio, rs%t_ratio]
      do j = 1, 4
        if (abs(got(j) - want(j)) > 32.0d0 * epsilon(1.0d0) * scale(j)) then
          call fail("reflected_shock differs from the reference at gamma " // trim(f(2)))
          exit
        end if
      end do
    end do
    close (unit)
    if (rows == 0) call fail("no reflected_shock row was read")
  end subroutine check_reference

  subroutine check_errors()
    type(rm_error_detail) :: detail
    type(rm_system) :: sys
    type(rm_options) :: opt
    type(rm_equilibrium) :: eq
    type(rm_equilibrium_derivatives) :: der
    type(rm_reflected_shock) :: rs
    type(rm_finite_area_rocket) :: fa
    real(c_double) :: nan, n(4), work(4), mm(4), ch(4), out
    integer(c_int32_t) :: status

    nan = transfer(int(z"7FF8000000000000", c_int64_t), nan)
    n = 0
    work = 0
    mm = 1
    ch = 0
    opt%tol = 1.0d-10
    opt%max_iter = 50
    status = rm_combustion_reflected_shock(nan, 2.0d0, rs, detail)
    if (iand(status, 255) /= RM_COMBUSTION_INVALID_INPUT) call fail("NaN gamma is not InvalidInput")
    status = rm_combustion_reflected_shock(1.4d0, 0.5d0, rs, detail)
    if (status == RM_COMBUSTION_OK) call fail("Mach below one is accepted")
    status = rm_combustion_equilibrium_condensed_tp(sys, 1_c_size_t, 300.0d0, 1.0d0, opt, n, &
      4_c_size_t, work, 4_c_size_t, eq, detail)
    if (status == RM_COMBUSTION_OK) call fail("condensed_tp accepts an empty system")
    status = rm_combustion_equilibrium_derivatives(sys, 300.0d0, 1.0d0, opt, n, 4_c_size_t, &
      work, 4_c_size_t, der, detail)
    if (status == RM_COMBUSTION_OK) call fail("derivatives accepts an empty system")
    status = rm_combustion_equilibrium_ions_tp(sys, ch, 4_c_size_t, 1_c_size_t, 300.0d0, 1.0d0, &
      opt, n, 4_c_size_t, work, 4_c_size_t, eq, detail)
    if (status == RM_COMBUSTION_OK) call fail("ions_tp accepts an empty system")
    status = rm_combustion_equilibrium_newton_tp(sys, 300.0d0, 1.0d0, opt, n, 4_c_size_t, work, &
      4_c_size_t, eq, detail)
    if (status == RM_COMBUSTION_OK) call fail("newton_tp accepts an empty system")
    status = rm_combustion_equilibrium_newton_hp(sys, 0.0d0, 1.0d0, 300.0d0, opt, n, 4_c_size_t, work, &
      4_c_size_t, eq, detail)
    if (status == RM_COMBUSTION_OK) call fail("newton_hp accepts an empty system")
    status = rm_combustion_equilibrium_newton_sp(sys, 0.0d0, 1.0d0, 300.0d0, opt, n, 4_c_size_t, work, &
      4_c_size_t, eq, detail)
    if (status == RM_COMBUSTION_OK) call fail("newton_sp accepts an empty system")
    status = rm_combustion_equilibrium_sound_speed(sys, 300.0d0, 1.0d0, mm, 4_c_size_t, opt, n, &
      4_c_size_t, work, 4_c_size_t, out, detail)
    if (status == RM_COMBUSTION_OK) call fail("sound_speed accepts an empty system")
    status = rm_combustion_rocket_finite_area(sys, mm, 4_c_size_t, 0.0d0, 1.0d0, 1.0d0, 2.0d0, &
      n, 4_c_size_t, n, 4_c_size_t, n, 4_c_size_t, work, 4_c_size_t, fa, detail)
    if (status == RM_COMBUSTION_OK) call fail("finite_area accepts an empty system")
    status = rm_combustion_rocket_finite_area_with_options(sys, mm, 4_c_size_t, 0.0d0, 1.0d0, &
      1.0d0, 2.0d0, opt, n, 4_c_size_t, n, 4_c_size_t, n, 4_c_size_t, work, 4_c_size_t, fa, detail)
    if (status == RM_COMBUSTION_OK) call fail("finite_area_with_options accepts an empty system")
    rows = rows + 10
  end subroutine check_errors

  ! Given the lengths that the Rust core documents, when each function is called, then it gives
  ! the same length for each pair of counts.
  subroutine check_work_len()
    type(rm_error_detail) :: detail
    integer(c_size_t) :: out
    integer(c_size_t) :: cases(2, 3), e, s, m, e1, e2
    integer :: k
    integer(c_int32_t) :: status

    cases = reshape([0_c_size_t, 0_c_size_t, 1_c_size_t, 2_c_size_t, 3_c_size_t, 7_c_size_t], [2, 3])
    do k = 1, 3
      e = cases(1, k)
      s = cases(2, k)
      m = e + s + 2
      e1 = e + 1
      e2 = e + 2
      rows = rows + 4
      status = rm_combustion_equilibrium_newton_work_len(e, s, out, detail)
      if (status /= RM_COMBUSTION_OK .or. out /= e2 * e2 + e2 + 2 * s) call fail("newton_work_len")
      status = rm_combustion_equilibrium_derivatives_work_len(e, s, out, detail)
      if (status /= RM_COMBUSTION_OK .or. out /= 2 * e1 * e1 + 2 * e1 + 2 * s) call fail("derivatives_work_len")
      status = rm_combustion_equilibrium_condensed_work_len(e, s, out, detail)
      if (status /= RM_COMBUSTION_OK .or. out /= m * m + m + 4 * s) call fail("condensed_work_len")
      status = rm_combustion_equilibrium_ions_work_len(e, s, out, detail)
      if (status /= RM_COMBUSTION_OK .or. out /= m * m + m + 4 * s) call fail("ions_work_len")
    end do
  end subroutine check_work_len

end program check_functions

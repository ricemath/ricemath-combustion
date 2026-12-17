! Replays the R lines of the fixture results file (RICEMATH_COMBUSTION_RESULTS) through the Fortran
! binding for every function whose inputs are plain numbers and arrays, and compares status,
! result bits and the name of the failing field. Then it checks that bad input returns a status.
program check_replay
  use, intrinsic :: iso_c_binding
  use ricemath_combustion
  implicit none

  integer, parameter :: maxv = 4096
  integer :: unit, ios, rows, bad, i, k
  integer, parameter :: nnames = 13
  character(len=32) :: names(nnames) = [character(len=32) :: &
    "arrhenius_rate", "reverse_rate_constant", "rate_of_progress", "cj_detonation", &
    "characteristic_velocity", "thrust_coefficient", "exhaust_velocity", "area_ratio_from_mach", &
    "pressure_ratio_from_mach", "mach_from_area_ratio", "normal_shock", &
    "mach_from_shock_pressure_ratio", "solve_dense"]
  integer :: seen(nnames)
  character(len=:), allocatable :: path, line
  character(len=1) :: tab
  character(len=65536) :: buf

  tab = achar(9)
  seen = 0
  rows = 0
  bad = 0
  call get_environment_variable("RICEMATH_COMBUSTION_RESULTS", buf, status=ios)
  if (ios /= 0) then
    print "(a)", "RICEMATH_COMBUSTION_RESULTS is not set"
    error stop 1
  end if
  path = trim(buf)
  open (newunit=unit, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print "(a)", "cannot open " // path
    error stop 1
  end if
  do
    read (unit, "(a)", iostat=ios) buf
    if (ios /= 0) exit
    line = trim(buf)
    if (line(1:2) /= "R" // tab) cycle
    call replay(line)
  end do
  close (unit)

  do k = 1, nnames
    if (seen(k) == 0) then
      print "(a)", "no row replayed for " // trim(names(k))
      bad = bad + 1
    end if
  end do
  call check_errors()
  print "(a,i0,a,i0,a)", "replayed ", rows, " rows, ", bad, " failures"
  if (bad /= 0) error stop 1
  i = 0

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    bad = bad + 1
    if (bad <= 10) print "(a)", "FAIL " // text
  end subroutine fail

  ! Split text at a separator into at most maxn fields; n receives the number of fields.
  subroutine split(text, sep, fields, n)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    character(len=:), allocatable, intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: a, b, w
    w = max(len(text), 1)
    allocate (character(len=w) :: fields(maxv))
    n = 0
    a = 1
    do
      b = index(text(a:), sep)
      n = n + 1
      if (b == 0) then
        fields(n) = text(a:)
        exit
      end if
      fields(n) = text(a:a + b - 2)
      a = a + b
    end do
  end subroutine split

  function to_real(hex) result(x)
    character(len=*), intent(in) :: hex
    real(c_double) :: x
    integer(c_int64_t) :: bits
    read (hex, "(z16)") bits
    x = transfer(bits, x)
  end function to_real

  subroutine reals(text, v, n)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: v(:)
    integer, intent(out) :: n
    character(len=:), allocatable :: f(:)
    integer :: j
    if (text == "-") then
      n = 0
      allocate (v(0))
      return
    end if
    call split(text, ",", f, n)
    allocate (v(n))
    do j = 1, n
      v(j) = to_real(trim(f(j)))
    end do
  end subroutine reals

  ! Rows with few inputs still index the first values, so keep at least 8 elements.
  subroutine pad(v)
    real(c_double), allocatable, intent(inout) :: v(:)
    real(c_double), allocatable :: w(:)
    if (size(v) >= 8) return
    allocate (w(8))
    w = 0
    w(1:size(v)) = v
    call move_alloc(w, v)
  end subroutine pad

  logical function same(a, b)
    real(c_double), intent(in) :: a, b
    same = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function same

  subroutine replay(row)
    character(len=*), intent(in) :: row
    character(len=:), allocatable :: f(:)
    real(c_double), allocatable :: x(:), want(:)
    real(c_double), allocatable :: got(:)
    type(rm_error_detail) :: detail
    type(rm_detonation) :: det
    type(rm_shock) :: sh
    integer :: nf, nx, nw, status, expect, k, m, n, la, lb
    integer(c_int32_t) :: sup
    real(c_double), allocatable :: a(:), b(:)

    call split(row, tab, f, nf)
    if (trim(f(2)) /= "f64") return
    call reals(trim(f(5)), x, nx)
    call pad(x)
    call reals(trim(f(6)), want, nw)
    read (f(7), *) expect
    if (allocated(got)) deallocate (got)
    allocate (got(max(8, nx * nx + nx + 8)))
    got = 0
    status = -1
    k = 0
    select case (trim(f(3)))
    case ("arrhenius_rate")
      k = 1
      status = rm_combustion_arrhenius_rate(x(1), x(2), x(3), x(4), got(1), detail)
      m = 1
    case ("reverse_rate_constant")
      k = 2
      status = rm_combustion_reverse_rate_constant(x(1), x(2), got(1), detail)
      m = 1
    case ("rate_of_progress")
      k = 3
      ! row layout: kf, kr, n, conc(1:n), nu(1:n)
      n = max(min(nint(x(3)), (nx - 3) / 2), 0)
      status = rm_combustion_rate_of_progress(x(1), x(2), x(4:3 + n), int(n, c_size_t), &
        x(4 + n:3 + 2 * n), int(n, c_size_t), got(1), detail)
      m = 1
    case ("cj_detonation")
      k = 4
      status = rm_combustion_cj_detonation(x(1), x(2), det, detail)
      got(1:4) = [det%mach, det%p_ratio, det%rho_ratio, det%t_ratio]
      m = 4
    case ("characteristic_velocity")
      k = 5
      status = rm_combustion_characteristic_velocity(x(1), x(2), x(3), got(1), detail)
      m = 1
    case ("thrust_coefficient")
      k = 6
      status = rm_combustion_thrust_coefficient(x(1), x(2), x(3), x(4), got(1), detail)
      m = 1
    case ("exhaust_velocity")
      k = 7
      status = rm_combustion_exhaust_velocity(x(1), x(2), x(3), x(4), got(1), detail)
      m = 1
    case ("area_ratio_from_mach")
      k = 8
      status = rm_combustion_area_ratio_from_mach(x(1), x(2), got(1), detail)
      m = 1
    case ("pressure_ratio_from_mach")
      k = 9
      status = rm_combustion_pressure_ratio_from_mach(x(1), x(2), got(1), detail)
      m = 1
    case ("mach_from_area_ratio")
      k = 10
      sup = int(x(3), c_int32_t)
      status = rm_combustion_mach_from_area_ratio(x(1), x(2), sup, got(1), detail)
      m = 1
    case ("normal_shock")
      k = 11
      status = rm_combustion_normal_shock(x(1), x(2), sh, detail)
      got(1:5) = [sh%mach, sh%p_ratio, sh%rho_ratio, sh%t_ratio, sh%p0_ratio]
      m = 5
    case ("mach_from_shock_pressure_ratio")
      k = 12
      status = rm_combustion_mach_from_shock_pressure_ratio(x(1), x(2), got(1), detail)
      m = 1
    case ("solve_dense")
      k = 13
      n = nint(x(1))
      la = nint(x(2))
      la = max(la, 0)
      lb = max(nx - 2 - la, 0)
      allocate (a(la), b(lb))
      a = 0
      b = 0
      k = min(la, max(nx - 2, 0))
      if (k > 0) a(1:k) = x(3:2 + k)
      k = min(lb, max(nx - 2 - la, 0))
      if (k > 0) b(1:k) = x(3 + la:2 + la + k)
      k = 13
      status = rm_combustion_solve_dense(int(n, c_size_t), a, int(la, c_size_t), b, &
        int(lb, c_size_t), detail)
      m = n * n + n
      if (status == 0 .and. la == n * n .and. lb == n) then
        got(1:n * n) = a
        got(n * n + 1:m) = b
      end if
    case default
      return
    end select
    rows = rows + 1
    seen(k) = seen(k) + 1
    if (iand(status, 255) /= expect) then
      call fail(trim(f(3)) // " " // trim(f(4)) // ": status differs")
      return
    end if
    if (expect /= 0) then
      if (trim(f(8)) /= "-" .and. trim(f(8)) /= trim(trim_c_text(detail%field))) then
        call fail(trim(f(3)) // " " // trim(f(4)) // ": error field differs")
      end if
      return
    end if
    if (nw /= m) then
      call fail(trim(f(3)) // " " // trim(f(4)) // ": result length differs")
      return
    end if
    do n = 1, m
      if (.not. same(got(n), want(n))) then
        call fail(trim(f(3)) // " " // trim(f(4)) // ": result bits differ")
        exit
      end if
    end do
  end subroutine replay

  function trim_c_text(chars) result(s)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: s
    integer :: j, n
    n = 0
    do j = 1, size(chars)
      if (chars(j) == c_null_char) exit
      n = j
    end do
    allocate (character(len=n) :: s)
    do j = 1, n
      s(j:j) = chars(j)
    end do
  end function trim_c_text

  ! Bad input must come back as a status with the process still running.
  subroutine check_errors()
    type(rm_error_detail) :: detail
    real(c_double) :: out, nan
    real(c_double) :: a(1), b(1)
    integer(c_int32_t) :: status

    nan = transfer(int(z"7FF8000000000000", c_int64_t), nan)
    status = rm_combustion_area_ratio_from_mach(nan, 2.0d0, out, detail)
    if (iand(status, 255) /= RM_COMBUSTION_INVALID_INPUT) call fail("NaN gamma is not InvalidInput")
    if (len(rm_error_kind_name(status)) == 0) call fail("error kind name is empty")
    if (len(rm_error_text(status, detail)) == 0) call fail("error text is empty")
    status = rm_combustion_thrust_coefficient(1.4d0, -1.0d0, 0.0d0, 4.0d0, out, detail)
    if (status == RM_COMBUSTION_OK) call fail("negative pressure ratio is accepted")
    a(1) = 0.0d0
    b(1) = 1.0d0
    status = rm_combustion_solve_dense(1_c_size_t, a, 1_c_size_t, b, 1_c_size_t, detail)
    if (iand(status, 255) /= RM_COMBUSTION_SINGULAR) call fail("zero matrix is not Singular")
    if (len(rm_version()) == 0) call fail("version is empty")
    rows = rows + 4
  end subroutine check_errors

end program check_replay

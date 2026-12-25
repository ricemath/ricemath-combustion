! Replays the Troe and SRI rows of tests/data/falloff.tsv through the generic names with numbers
! that have an uncertainty, and gives one invalid input to each. Written by hand.
program check_falloff_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_combustion_uncertain
  implicit none
  integer :: bad, rows, unit, ios, nf, p, q
  character(len=1) :: tab
  character(len=4096) :: buf
  character(len=512) :: f(8)
  real(c_double) :: x(9), want, pv(4), tol
  type(measured) :: m(9)
  type(measured_result) :: r
  type(rm_error_detail) :: detail
  integer(c_int32_t) :: st
  integer :: i, np, has

  tab = achar(9)
  bad = 0
  rows = 0
  open (newunit=unit, file="../tests/data/falloff.tsv", status="old", action="read", iostat=ios)
  if (ios /= 0) open (newunit=unit, file="tests/data/falloff.tsv", status="old", &
      action="read", iostat=ios)
  if (ios /= 0) error stop 2
  do
    read (unit, "(a)", iostat=ios) buf
    if (ios /= 0) exit
    if (buf(1:1) == "#" .or. buf(1:4) == "name") cycle
    f = ""
    nf = 0
    p = 1
    do
      q = index(buf(p:), tab)
      nf = nf + 1
      if (nf > 8) exit
      if (q == 0) then
        f(nf) = trim(buf(p:))
        exit
      end if
      f(nf) = buf(p:p + q - 2)
      p = p + q
    end do
    if (nf < 7) cycle
    if (trim(f(1)) /= "falloff_rate_troe" .and. trim(f(1)) /= "falloff_rate_sri") cycle
    read (f(2), *) x(1)
    read (f(3), *) x(2)
    read (f(4), *) x(3)
    read (f(5), *) x(4)
    read (f(7), *) want
    pv = 0.0_c_double
    np = 1
    do i = 1, len_trim(f(6))
      if (f(6)(i:i) == ",") np = np + 1
    end do
    read (f(6), *) pv(1:np)
    tol = 1.0e-12_c_double * abs(want)
    do i = 1, 4
      m(i) = measured(x(i), 0.0_c_double)
    end do
    if (trim(f(1)) == "falloff_rate_troe") then
      x(5:7) = pv(1:3)
      has = 0
      x(8) = 0.0_c_double
      if (np == 4) then
        x(8) = pv(4)
        has = 1
      end if
      do i = 5, 8
        m(i) = measured(x(i), 0.0_c_double)
      end do
      st = rm_combustion_falloff_rate_troe(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), &
          has, r, detail)
    else
      x(5:9) = pv(1:np)
      do i = 5, 9
        m(i) = measured(x(i), 0.0_c_double)
      end do
      st = rm_combustion_falloff_rate_sri(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), &
          m(9), r, detail)
    end if
    if (st /= 0) then
      call fail("status " // trim(f(1)))
    else if (abs(r%value - want) > 1.0e-9_c_double * abs(want)) then
      call fail("value " // trim(f(1)))
    end if
    rows = rows + 1
  end do
  close (unit)

  ! One invalid input each: a negative low-pressure rate constant is an error.
  m(1) = measured(-1.0_c_double, 0.0_c_double)
  m(2) = measured(2.0e6_c_double, 0.0_c_double)
  m(3) = measured(40.0_c_double, 0.0_c_double)
  m(4) = measured(1000.0_c_double, 0.0_c_double)
  m(5) = measured(0.6_c_double, 0.0_c_double)
  m(6) = measured(100.0_c_double, 0.0_c_double)
  m(7) = measured(2000.0_c_double, 0.0_c_double)
  m(8) = measured(5000.0_c_double, 0.0_c_double)
  m(9) = measured(0.0_c_double, 0.0_c_double)
  st = rm_combustion_falloff_rate_troe(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), 1_c_int32_t, &
      r, detail)
  if (st == 0) call fail("troe invalid input")
  st = rm_combustion_falloff_rate_sri(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), m(9), r, &
      detail)
  if (st == 0) call fail("sri invalid input")
  print "(a,i0,a,i0,a)", "checked ", rows, " uncertain falloff rows, ", bad, " failures"
  if (bad /= 0 .or. rows == 0) error stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    bad = bad + 1
    if (bad <= 10) print "(a)", "FAIL " // text
  end subroutine fail

end program check_falloff_uncertain

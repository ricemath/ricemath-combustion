! Given the two C headers, when the Fortran sources are read, then each C function (f32 forms
! are the same Fortran name) has a bind(c) interface or a generic interface of the uncertain
! module, or a reason below. The test runs in the folder fortran/ (as fpm test does).
program check_header_names
  implicit none
  integer, parameter :: width = 400
  character(len=width), allocatable :: src(:), header(:)
  character(len=width), allocatable :: all_src(:)
  character(len=44), parameter :: excepted(1) = [character(len=44) :: "none"]
  integer :: bad, seen, k, i
  character(len=width) :: name
  character(len=width), allocatable :: fake_src(:)

  bad = 0
  seen = 0
  ! Self-test: a source without falloff_rate_sri must be named.
  allocate (fake_src(1))
  fake_src(1) = '  bind(c, name="rm_combustion_other")'
  if (covered("falloff_rate_sri", fake_src)) error stop "self-test: a missing name is covered"
  if (covered("falloff_rate_sri_u", fake_src)) error stop "self-test: a missing uncertain name is covered"
  fake_src(1) = '  interface rm_combustion_falloff_rate_sri'
  if (.not. covered("falloff_rate_sri_propagate", fake_src)) error stop "self-test: generic not found"

  call read_lines("src/ricemath_combustion.f90", src)
  call read_lines("src/ricemath_combustion_uncertain.f90", all_src)
  src = [src, all_src]
  do k = 1, 2
    if (k == 1) call read_lines("../capi/include/ricemath_combustion.h", header)
    if (k == 2) call read_lines("../capi/include/ricemath_combustion_uncertain.h", header)
    do i = 1, size(header)
      name = c_name(header(i))
      if (len_trim(name) == 0) cycle
      seen = seen + 1
      if (is_excepted(trim(name))) then
        if (covered(trim(name), src)) then
          print "(a)", trim(name) // ": Fortran has it, so remove its reason"
          bad = bad + 1
        end if
      else if (.not. covered(trim(name), src)) then
        print "(a)", trim(name) // ": in the C header, not in Fortran, and no reason"
        bad = bad + 1
      end if
    end do
  end do
  if (seen < 80) error stop "read too few C names"
  if (bad /= 0) error stop 1
  print "(a,i0,a)", "fortran C header coverage PASS: ", seen, " names"

contains

  logical function is_excepted(name)
    character(len=*), intent(in) :: name
    integer :: m
    is_excepted = .false.
    do m = 1, size(excepted)
      if (trim(name) == trim(excepted(m))) is_excepted = .true.
    end do
  end function is_excepted

  ! The C name after "rm_combustion_" of a declaration line, without a prefix and without "_f32".
  function c_name(line) result(name)
    character(len=*), intent(in) :: line
    character(len=width) :: name
    integer :: a, b, p
    name = ""
    a = index(line, "rm_combustion_")
    b = index(line, "(")
    if (a == 0 .or. b <= a) return
    if (index(line(1:a - 1), "#") > 0 .or. index(line(1:a - 1), "*") > 0 .and. index(line(1:a - 1), "/") > 0) return
    name = line(a + 14:b - 1)
    p = index(name, "_f32")
    do while (p > 0)
      name = name(1:p - 1) // name(p + 4:)
      p = index(name, "_f32")
    end do
  end function c_name

  recursive logical function covered(name, lines) result(found)
    character(len=*), intent(in) :: name
    character(len=width), intent(in) :: lines(:)
    character(len=width) :: base
    integer :: n, i, j
    n = len_trim(name)
    ! The number forms of this language come with their own task.
    if (n > 6) then
      if (name(n - 5:n) == "_ratio") then
        found = covered(name(1:n - 6), lines)
        if (found) return
      end if
    end if
    if (n > 4) then
      if (name(n - 3:n) == "_i64") then
        found = covered(name(1:n - 4), lines)
        if (found) return
      end if
    end if
    base = name
    found = .false.
    if (n > 2) then
      if (name(n - 1:n) == "_u") base = name(1:n - 2)
    end if
    if (n > 10) then
      if (name(n - 9:n) == "_propagate") base = name(1:n - 10)
    end if
    if (trim(base) /= trim(name)) then
      do i = 1, size(lines)
        j = index(lines(i), "interface rm_combustion_" // trim(base))
        if (j > 0) then
          if (len_trim(lines(i)) == j - 1 + 10 + 14 + len_trim(base)) found = .true.
        end if
      end do
    else
      do i = 1, size(lines)
        if (index(lines(i), 'name="rm_combustion_' // trim(name) // '"') > 0) found = .true.
      end do
    end if
  end function covered

  subroutine read_lines(path, lines)
    character(len=*), intent(in) :: path
    character(len=width), allocatable, intent(out) :: lines(:)
    integer :: unit, count, status, i
    character(len=width) :: line
    open (newunit=unit, file=path, status="old", action="read", iostat=status)
    if (status /= 0) error stop "cannot open " // path
    count = 0
    do
      read (unit, "(a)", iostat=status) line
      if (status /= 0) exit
      count = count + 1
    end do
    rewind (unit)
    allocate (lines(count))
    do i = 1, count
      read (unit, "(a)") lines(i)
    end do
    close (unit)
  end subroutine read_lines
end program check_header_names

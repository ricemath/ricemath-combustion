# Numbers with an uncertainty: objects of the S3 class `uncertain` are accepted under the same names.
# The test class below has the accessors and the operators + - * and tracks a linear dependence
# on independent sources, so a correlation between two calls shows in the std_dev.

new_unc <- function(nominal, std_dev, parts = NULL) {
  id <- paste0("s", sprintf("%.0f", runif(1) * 1e12))
  if (is.null(parts)) parts <- setNames(list(std_dev), id)
  structure(list(nominal = nominal, std_dev = std_dev, parts = parts), class = "uncertain")
}
combine_parts <- function(a, b, k) {
  keys <- union(names(a), names(b))
  out <- lapply(keys, function(key) {
    x <- if (is.null(a[[key]])) 0 else a[[key]]
    y <- if (is.null(b[[key]])) 0 else b[[key]]
    x + k * y
  })
  setNames(out, keys)
}
Ops.uncertain <- function(e1, e2) {
  lift <- function(x) if (inherits(x, "uncertain")) x else new_unc(x, 0, list())
  if (.Generic == "+" || .Generic == "-") {
    k <- if (.Generic == "+") 1 else -1
    a <- lift(e1)
    b <- lift(e2)
    return(new_unc(a$nominal + k * b$nominal, 0, combine_parts(a$parts, b$parts, k)))
  }
  if (.Generic == "*") {
    u <- if (inherits(e1, "uncertain")) e1 else e2
    f <- if (inherits(e1, "uncertain")) e2 else e1
    return(new_unc(u$nominal * f, 0, lapply(u$parts, function(p) p * f)))
  }
  stop("operator not supported")
}
registerS3method("Ops", "uncertain", Ops.uncertain)
sigma <- function(x) sqrt(sum(unlist(x$parts)^2))

test_that("a plain call is unchanged and a measured call has the plain value", {
  plain <- area_ratio_from_mach(1.4, 2)
  expect_type(plain, "double")
  got <- area_ratio_from_mach(1.4, new_unc(2, 0.1))
  expect_identical(got$nominal, plain)
  expect_equal(sigma(got), abs(0.1 * (area_ratio_from_mach(1.4, 2 + 1e-6) - plain) / 1e-6), tolerance = 1e-5)
  expect_error(area_ratio_from_mach("x", 2), class = "ricemath_combustion_error")
})

test_that("one input in two calls keeps its correlation", {
  mach <- new_unc(2, 0.1)
  a <- area_ratio_from_mach(1.4, mach)
  b <- area_ratio_from_mach(1.4, mach)
  expect_equal(sigma(a - b), 0, tolerance = 1e-12)
  expect_gt(sigma(a - area_ratio_from_mach(1.4, new_unc(2, 0.1))), 0.01)
})

test_that("a multi-output function gives an uncertain value in each field", {
  shock <- normal_shock(1.4, new_unc(2, 0.1))
  expect_s3_class(shock$p_ratio, "uncertain")
  expect_identical(shock$p_ratio$nominal, normal_shock(1.4, 2)$p_ratio)
  expect_length(shock$unavailable, 0)
})

test_that("errors name the input and near a limit a warning names it", {
  expect_error(area_ratio_from_mach(1.4, new_unc(2, -1)), "std_dev", class = "ricemath_combustion_error")
  expect_error(area_ratio_from_mach(1.4, new_unc(-2, 0.1)), "mach", class = "ricemath_combustion_error")
  expect_warning(
    got <- area_ratio_from_mach(1.4, new_unc(0.15, 0.1)),
    class = "ricemath_near_limit"
  )
  expect_identical(got$nominal, area_ratio_from_mach(1.4, 0.15))
  w <- tryCatch(area_ratio_from_mach(1.4, new_unc(0.15, 0.1)), warning = function(w) w)
  expect_match(conditionMessage(w), "mach")
})

# Compares with the C library (r/tests/c_results.c) and tests the errors.

species_of <- function(cp, h, s) {
  list(t_low = 200, t_high = 6000, eval = function(kind, t) {
    enthalpy <- cp + h / t
    entropy <- cp * log(t) + s
    c(cp, enthalpy, entropy, enthalpy - entropy)[kind + 1L]
  })
}
th <- list(species_of(3.5, -1000, 2), species_of(4.5, -3000, 1))
reactants <- c(1, 0)
products <- c(0, 1)
nu <- c(-1, 1)

test_that("functions without fixture rows agree with the C library", {
  lines <- readLines(Sys.getenv("RICEMATH_COMBUSTION_C_RESULTS"))
  c_result <- lapply(strsplit(lines, " "), function(x) as.numeric(x[-1]))
  names(c_result) <- vapply(strsplit(lines, " "), function(x) x[1], character(1))
  got <- list(
    flame_temperature_hp_loss = flame_temperature_hp_loss(th, reactants, 300, products, 500),
    preheat_temperature_hp = preheat_temperature_hp(th, reactants, products, 4000),
    reaction_s_r = reaction_s_r(th, nu, 1000),
    reaction_cp_r = reaction_cp_r(th, nu, 1000),
    reaction_ln_kc = reaction_ln_kc(th, nu, 1000, 100000),
    arrhenius_rate = arrhenius_rate(1e6, 0.5, 1000, 800),
    reverse_rate_constant = reverse_rate_constant(10, 2),
    rate_of_progress = rate_of_progress(3, 0.25, c(2, 0.5), nu),
    mach_from_shock_pressure_ratio = mach_from_shock_pressure_ratio(1.4, 4.5),
    falloff_rate_lindemann = falloff_rate_lindemann(2, 5, 3),
    falloff_rate_troe = falloff_rate_troe(2, 5, 3, 1000, 0.6, 100, 1500, 5000),
    falloff_rate_sri = falloff_rate_sri(2, 5, 3, 1000, 0.5, 100, 1500, 1, 0),
    cj_detonation = unlist(cj_detonation(1.4, 10), use.names = FALSE),
    normal_shock = unlist(normal_shock(1.4, 2), use.names = FALSE)
  )
  expect_setequal(names(got), c_checked)
  for (name in c_checked) {
    expect_equal(got[[name]], c_result[[name]], tolerance = 1e-12, info = name)
  }
})

test_that("rejected input raises a condition and R goes on", {
  e <- expect_error(characteristic_velocity(1, 287, 3000), class = "ricemath_combustion_error")
  expect_identical(e$kind, "InvalidInput")
  expect_identical(e$field, "gamma")
  expect_error(characteristic_velocity("a", 287, 3000), class = "ricemath_combustion_error")
  expect_error(solve_dense(-1, 1, 1), class = "ricemath_combustion_error")
  broken <- list(list(t_low = 200, t_high = 6000, eval = function(kind, t) stop("no data")))
  # A failing callback gives NaN to the library: R goes on, with an error or a non-finite result.
  capture.output(
    got <- tryCatch(mixture_cp_r(broken, 1, 300), ricemath_combustion_error = function(e) e),
    type = "message"
  )
  expect_true(inherits(got, "ricemath_combustion_error") || !all(is.finite(got)))
  expect_identical(solve_dense(2, c(2, 0, 0, 4), c(6, 8)), c(3, 2))
  expect_true(nzchar(library_version()))
})



test_that("reflected shock and FAC agree with expansion references in both precisions", {
  root <- normalizePath(file.path(Sys.getenv("RICEMATH_COMBUSTION_FIXTURES"), "../../.."))
  for (single in c(FALSE, TRUE)) {
    suffix <- if (single) "_f32" else ""
    epsilon <- if (single) 2^-23 else .Machine$double.eps
    read <- function(name) read.delim(file.path(root, "tests/data", paste0(name, suffix, ".tsv")), comment.char = "#", check.names = FALSE)
    numbers <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
    rows <- read("reflected_shock")
    # R's decimal parser overflows on the exact finite endpoint in these generated rows.
    rows$mach[is.infinite(rows$mach)] <- .Machine$double.xmax
    for (i in seq_len(nrow(rows))) {
      r <- reflected_shock(rows$gamma[i], rows$mach[i], single = single)
      actual <- unlist(r, use.names = FALSE)
      expect_true(all(abs(actual - numbers(rows$oracle[i])) <= 32 * epsilon * numbers(rows$scale[i])))
    }
    expect_error(reflected_shock(1.4, 0, single = single))
    rows <- read("rocket_finite_area")
    for (i in seq_len(nrow(rows))) {
      coefficients <- if (rows$mode[i] == 0) list(c(3.5, 0, 0, 0)) else list(c(3.5, .0001, 0, 0), c(4, .0002, 1000, -3))
      species <- lapply(coefficients, function(a) {
        if (single) a <- readBin(writeBin(a, raw(), size = 4), "numeric", n = length(a), size = 4)
        list(t_low = 100, t_high = 6000, eval = function(kind, t) {
          cp <- a[1] + a[2] * t
          h <- a[1] + a[2] * t / 2 + a[3] / t
          entropy <- a[1] * log(t) + a[2] * t + a[4]
          c(cp, h, entropy, h - entropy)[kind + 1]
        })
      })
      args <- list(species = species, formula = rep(1, length(species)), b = 1, molar_mass = rep(.028, length(species)), h_r = rows$h_r[i], pinj_ratio = rows$pinj[i], pinj_pe = rows$pinj_pe[i], ac_at = rows$area[i], single = single)
      first <- NULL
      for (name in c("rocket_finite_area", "rocket_finite_area_with_options")) {
        result <- do.call(get(name), args)
        actual <- c(unlist(result[c("injector", "combustor", "p_inf_ratio", "rocket")], use.names = FALSE), vapply(result[c("n_injector", "n_combustor", "n_exit")], function(n) if (length(n) > 1) n[2] else 0, 0))
        oracle <- numbers(rows$o[i])
        expect_true(all(abs(actual - oracle) <= rows$rtol[i] * pmax(1, abs(oracle))))
        if (!is.null(first)) expect_identical(actual, first)
        first <- actual
        bad <- args
        bad$ac_at <- 0
        expect_error(do.call(get(name), bad))
      }
    }
  }
})

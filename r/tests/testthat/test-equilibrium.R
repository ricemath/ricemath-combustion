# Given the expansion references, when R calls the new solvers, then their values
# satisfy the same bounds as the Rust replay tests.
expansion_root <- normalizePath(file.path(Sys.getenv("RICEMATH_COMBUSTION_FIXTURES"), "../../.."))
expansion_rows <- function(name) {
  read.delim(file.path(expansion_root, "tests/data", paste0(name, ".tsv")),
    comment.char = "#", colClasses = "character", check.names = FALSE)
}
equilibrium_checked <- c(
  "equilibrium_newton_work_len", "equilibrium_derivatives_work_len",
  "equilibrium_condensed_work_len", "equilibrium_ions_work_len",
  "equilibrium_newton_tp", "equilibrium_newton_hp", "equilibrium_newton_sp",
  "equilibrium_derivatives", "equilibrium_sound_speed", "equilibrium_condensed_tp",
  "equilibrium_ions_tp"
)

# The phases tests in Rust use this caller-supplied constant Gibbs model.
constant_gibbs <- function(g) {
  list(t_low = 200, t_high = 6000, eval = function(kind, t) {
    c(0, 0, -g, g)[kind + 1L]
  })
}

test_that("Given phase references when R equilibrates then both precisions meet Rust bounds", {
  for (single in c(FALSE, TRUE)) {
    rows <- expansion_rows("equilibrium_condensed")
    for (i in seq_len(nrow(rows))) {
      row <- as.list(as.numeric(rows[i, -1]))
      names(row) <- names(rows)[-1]
      species <- lapply(c(0, 0, row$gc), constant_gibbs)
      result <- equilibrium_condensed_tp(species, c(1, 0, 1, 0, 1, 0),
        c(row$bx, row$by), 2, 1000, row$p, single = single)
      bound <- row[[if (single) "tol32" else "tol64"]] * (row$bx + row$by)
      expect_true(all(abs(result$n - c(row$nx, row$by, row$nc)) <= bound))
      expect_true(abs(result$n_total - sum(result$n[1:2])) <= bound)
      expect_error(equilibrium_condensed_tp(species, c(1, 0, 1, 0, 1, 0),
        c(row$bx, row$by), 0, 1000, row$p, single = single),
        class = "ricemath_combustion_error")
    }
    rows <- expansion_rows("equilibrium_ions")
    for (i in seq_len(nrow(rows))) {
      row <- as.list(as.numeric(rows[i, -1]))
      names(row) <- names(rows)[-1]
      species <- lapply(c(0, row$gi, row$ge), constant_gibbs)
      result <- equilibrium_ions_tp(species, c(1, 1, 0), row$b,
        c(0, 1, -1), 2, 1000, row$p, single = single)
      tol <- row[[if (single) "tol32" else "tol64"]]
      expect_true(abs(result$n[1] - row$n0) <= tol * row$b)
      expect_true(all(abs(result$n[2:3] - row$x) <= tol * row$x))
      expect_true(abs(result$n[2] - result$n[3]) <= tol * row$x)
      expect_error(equilibrium_ions_tp(species, c(1, 1, 0), row$b,
        c(0, 1, -1), 0, 1000, row$p, single = single),
        class = "ricemath_combustion_error")
    }
  }
})

test_that("Given Newton references when R solves then every reference row meets its bound", {
  rows <- expansion_rows("equilibrium_newton")
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    fn <- getExportedValue("ricemathcombustion", row[["function"]])
    result <- do.call(fn, arguments(fn, row, FALSE))
    expect_true(abs(pick(result, row) - as.numeric(row$o)) <=
      as.numeric(row$k) * as.numeric(row$scale), info = paste(row$case, row$index))
  }
})

test_that("Given derivative references when R solves then heat and sound meet their bounds", {
  rows <- expansion_rows("equilibrium_derivatives")
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    fn <- if (row$index == "sound_speed") equilibrium_sound_speed else equilibrium_derivatives
    args <- arguments(equilibrium_derivatives, row, FALSE)
    if (row$index == "sound_speed") {
      species <- parts(inputs_of(row$inputs)$species)
      args$molar_mass <- as.numeric(species_table$molar_mass[match(species, species_table$name)])
    }
    result <- do.call(fn, args)
    value <- if (row$index == "sound_speed") result$value else result[[row$index]]
    expect_true(length(value) == 1 && abs(value - as.numeric(row$o)) <=
      as.numeric(row$k) * as.numeric(row$scale), info = paste(row$case, row$index))
  }
})

test_that("Given invalid equilibrium inputs when R calls then errors name the fields", {
  sp <- list(constant_gibbs(0))
  for (single in c(FALSE, TRUE)) {
    for (fn in list(equilibrium_newton_tp, equilibrium_newton_hp, equilibrium_newton_sp,
      equilibrium_derivatives, equilibrium_sound_speed)) {
      args <- list(species = sp, formula = 1, b = 1, p_ratio = 0, single = single)
      if ("t" %in% names(formals(fn))) args$t <- 1000
      if ("h_r" %in% names(formals(fn))) args$h_r <- 0
      if ("s_r" %in% names(formals(fn))) args$s_r <- 0
      if ("t_start" %in% names(formals(fn))) args$t_start <- 1000
      if ("molar_mass" %in% names(formals(fn))) args$molar_mass <- .02
      error <- expect_error(do.call(fn, args), class = "ricemath_combustion_error")
      expect_identical(error$field, "p_ratio")
    }
    for (fn in list(equilibrium_newton_work_len, equilibrium_derivatives_work_len,
      equilibrium_condensed_work_len, equilibrium_ions_work_len)) {
      expect_gt(fn(2, 3, single = single), 0)
      expect_error(fn(-1, 3, single = single), class = "ricemath_combustion_error")
    }
  }
})

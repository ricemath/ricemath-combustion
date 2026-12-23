# Replays the generated fixtures of go/testdata/fixtures through the R functions.
# RICEMATH_COMBUSTION_FIXTURES names that folder.

folder <- Sys.getenv("RICEMATH_COMBUSTION_FIXTURES")
if (!nzchar(folder)) stop("set RICEMATH_COMBUSTION_FIXTURES to go/testdata/fixtures")
read_table <- function(name) {
  read.delim(file.path(folder, name), comment.char = "#", colClasses = "character", quote = "",
    check.names = FALSE)
}
species_table <- read_table("species.tsv")

parts <- function(text, sep = ",") strsplit(text, sep, fixed = TRUE)[[1]]
numbers <- function(text) if (text %in% c("", "-")) numeric(0) else as.numeric(parts(text))

# A NASA7 species from one row of species.tsv, in the arithmetic of the fixtures.
nasa7 <- function(name, single) {
  row <- species_table[species_table$name == name, ]
  stopifnot(nrow(row) == 1, row$kind == "nasa7")
  bounds <- numbers(row$t)
  sets <- lapply(parts(row$coef, "|"), numbers)
  eval <- function(kind, t) {
    a <- if (t > bounds[2]) sets[[2]] else sets[[1]]
    switch(kind + 1L,
      a[1] + t * (a[2] + t * (a[3] + t * (a[4] + t * a[5]))),
      a[1] + t * (a[2] / 2 + t * (a[3] / 3 + t * (a[4] / 4 + t * (a[5] / 5)))) + a[6] / t,
      a[1] * log(t) + t * (a[2] + t * (a[3] / 2 + t * (a[4] / 3 + t * (a[5] / 4)))) + a[7],
      a[1] * (1 - log(t)) - t * (a[2] / 2 + t * (a[3] / 6 + t * (a[4] / 12 + t * (a[5] / 20)))) +
        a[6] / t - a[7]
    )
  }
  list(t_low = bounds[1], t_high = bounds[3], eval = eval)
}

formula_of <- function(names, elements) {
  # Row-major: one row for each element, one column for each species.
  unlist(lapply(elements, function(e) {
    vapply(names, function(n) {
      pairs <- strsplit(parts(species_table$formula[species_table$name == n]), ":", fixed = TRUE)
      hit <- Filter(function(p) p[1] == e, pairs)
      if (length(hit)) as.numeric(hit[[1]][2]) else 0
    }, numeric(1))
  }), use.names = FALSE)
}

inputs_of <- function(text) {
  pairs <- parts(text, ";")
  keys <- sub("=.*", "", pairs)
  setNames(as.list(sub("^[^=]*=?", "", pairs)), keys)
}

arguments <- function(fn, row, single) {
  given <- inputs_of(row$inputs)
  names <- if (is.null(given$species)) character(0) else parts(given$species)
  args <- list()
  for (a in setdiff(names(formals(fn)), "single")) {
    args[a] <- list(switch(a,
      elements = if (!is.null(given$n_elements)) as.numeric(given$n_elements) else numbers(given$elements),
      species = if (!is.null(given$n_species)) as.numeric(given$n_species) else
        lapply(names, nasa7, single = single),
      formula = if (!is.null(given$formula)) numbers(given$formula) else {
        out <- formula_of(names, parts(given$elements))
        if (row$variant == "short_formula") head(out, -1) else out
      },
      n = if (!is.null(given$size) && is.null(given$n)) as.numeric(given$size) else numbers(given$n),
      tol = rm_tol(single),
      max_iter = if (row$variant == "max_iter_1") 1 else 200,
      t2 = if (is.null(given$t2) || given$t2 %in% c("", "-")) NULL else as.numeric(given$t2),
      {
        if (is.null(given[[a]])) stop("no fixture input ", a, " for ", row$inputs)
        numbers(given[[a]])
      }
    ))
  }
  c(args, single = single)
}
rm_tol <- function(single) sqrt(if (single) 2^-23 else .Machine$double.eps)

# The value that the fixture column `index` names.
pick <- function(out, row) {
  index <- row$index
  names <- parts(c(inputs_of(row$inputs)$species, "")[1])
  if (grepl("^[xb]:", index)) {
    values <- if (is.list(out)) out$b else out
    key <- sub("^.:", "", index)
    values[if (startsWith(index, "x:")) as.integer(key) + 1 else match(key, parts(inputs_of(row$inputs)$elements))]
  } else if (startsWith(index, "n:")) {
    out$n[match(sub("^n:", "", index), names)]
  } else if (is.list(out)) {
    out[[index]]
  } else {
    out
  }
}

error_of <- function(condition) {
  if (condition$kind %in% c("InvalidInput", "OutOfRange")) {
    paste0(condition$kind, ":", condition$field)
  } else {
    condition$kind
  }
}

run_file <- function(file, single) {
  rows <- read_table(file)
  exported <- getNamespaceExports("ricemathcombustion")
  epsilon <- if (single) 2^-23 else .Machine$double.eps
  for (function_name in intersect(unique(rows[["function"]]), exported)) {
    test_that(paste(file, function_name, "agrees with the fixtures"), {
      fn <- getExportedValue("ricemathcombustion", function_name)
      some <- rows[rows[["function"]] == function_name, ]
      # The R functions make the output and work buffers, so a caller cannot make them short.
      # The length of each R vector is its own length, so a vector that is short for the species
      # list (case "short") cannot be made either.
      some <- some[!some$variant %in% c("short_n", "short_work") & some$case != "short", ]
      failures <- character(0)
      for (i in seq_len(nrow(some))) {
        row <- some[i, ]
        got <- tryCatch(do.call(fn, arguments(fn, row, single)),
          ricemath_combustion_error = function(e) e)
        ok <- if (inherits(got, "ricemath_combustion_error")) {
          row$error != "-" && error_of(got) == row$error
        } else if (row$error != "-") {
          FALSE
        } else {
          y <- pick(got, row)
          o <- as.numeric(row$o)
          u <- if (row$unit == "eps") epsilon else 1
          bound <- as.numeric(row$k) * u * as.numeric(row$scale)
          near <- length(y) == 1 && !is.na(y) && abs(y - o) <= bound
          if (near && row$x != "-") {
            x <- as.numeric(row$x)
            near <- abs(y - x) <= bound + abs(x - o)
          }
          near
        }
        if (!ok) {
          said <- if (inherits(got, "ricemath_combustion_error")) conditionMessage(got) else
            format(pick(got, row), digits = 17)
          failures <- c(failures, paste(row$case, row$variant, row$index, row$error, row$o, "got", said))
        }
      }
      expect_gt(nrow(some), 0)
      expect_identical(head(failures, 5), character(0), info = paste(length(failures), "failed rows"))
    })
  }
}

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


run_file("cases.tsv", FALSE)
run_file("cases_f32.tsv", TRUE)

test_that("every library function that has no fixture rows is known", {
  rows <- read_table("cases.tsv")
  untested <- setdiff(getNamespaceExports("ricemathcombustion"), c(rows[["function"]], "library_version"))
  # These have C results in test-functions.R.
  expect_setequal(untested, c(c_checked, equilibrium_checked, "reflected_shock", "rocket_finite_area", "rocket_finite_area_with_options"))
})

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

# Given the generated user page, when its R equilibrium examples run, then
# their exact printed output is the text block that follows each example.
test_that("Given the R page when equilibrium examples run then documented output matches", {
  page <- readLines(file.path(expansion_root, "r/README.md"))
  starts <- which(page == "# Equilibrium example")
  expect_length(starts, length(equilibrium_checked) + 1)
  env <- new.env(parent = asNamespace("ricemathcombustion"))
  for (start in starts) {
    end <- start + which(page[(start + 1):length(page)] == "```")[1]
    code <- paste(page[(start + 1):(end - 1)], collapse = "\n")
    got <- capture.output(eval(parse(text = code), envir = env))
    if (length(got)) {
      marker <- end + which(page[(end + 1):length(page)] == "```text")[1]
      close <- marker + which(page[(marker + 1):length(page)] == "```")[1]
      expect_identical(got, page[(marker + 1):(close - 1)])
    }
  }
})

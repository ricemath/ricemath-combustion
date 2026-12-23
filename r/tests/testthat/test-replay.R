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

run_file("cases.tsv", FALSE)
run_file("cases_f32.tsv", TRUE)

test_that("every library function that has no fixture rows is known", {
  rows <- read_table("cases.tsv")
  untested <- setdiff(getNamespaceExports("ricemathcombustion"), c(rows[["function"]], "library_version"))
  # These have C results in test-functions.R.
  expect_setequal(untested, c(c_checked, "reflected_shock", "rocket_finite_area", "rocket_finite_area_with_options"))
})

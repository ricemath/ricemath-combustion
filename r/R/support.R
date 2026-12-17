# Input checks, the error condition and the .Call bridge.

rm_stop <- function(kind, field, reason, code = NA_integer_, index = NA_real_) {
  message <- paste0(kind, if (nzchar(field)) paste0(" (", field, ")"), ": ", reason)
  stop(structure(
    class = c("ricemath_combustion_error", "error", "condition"),
    list(message = message, call = NULL, kind = kind, field = field, reason = reason,
         code = code, index = index)
  ))
}

rm_bad <- function(field, reason) rm_stop("InvalidInput", field, reason)

rm_numbers <- function(x, name) {
  if (!is.numeric(x)) rm_bad(name, "must be numeric")
  as.double(x)
}

rm_number <- function(x, name) {
  if (!is.numeric(x) || length(x) != 1L) rm_bad(name, "must be one number")
  as.double(x)
}

rm_count <- function(x, name) {
  x <- rm_number(x, name)
  if (!is.finite(x) || x < 0 || x != floor(x) || x > 2147483647) {
    rm_bad(name, "must be a whole number from 0 to 2147483647")
  }
  x
}

rm_flag <- function(x, name) {
  if (length(x) != 1L || !(isTRUE(x == 1) || isTRUE(x == 0))) rm_bad(name, "must be TRUE or FALSE")
  as.integer(x)
}

rm_single <- function(single) rm_flag(single, "single") == 1L

# The default is not in the C header; like go/options.go it is the square root of epsilon.
rm_default_tol <- function(single) sqrt(if (isTRUE(single)) 2^-23 else .Machine$double.eps)

rm_species <- function(species) {
  ok <- is.list(species) && all(vapply(species, function(s) {
    is.list(s) && is.numeric(s$t_low) && length(s$t_low) == 1L &&
      is.numeric(s$t_high) && length(s$t_high) == 1L && is.function(s$eval)
  }, logical(1)))
  if (!ok) rm_bad("species", "must be a list of list(t_low, t_high, eval = function(kind, t))")
  lapply(species, function(s) list(as.double(s$t_low), as.double(s$t_high), s$eval))
}

rm_call <- function(symbol, ...) {
  out <- .Call(symbol, ..., PACKAGE = "ricemathcombustion")
  if (!is.null(out$error_code)) {
    # The C names are like invalid_input; the condition uses InvalidInput as the fixtures do.
    kind <- gsub("(^|_)([a-z])", "\\U\\2", out$kind, perl = TRUE)
    rm_stop(kind, out$field, out$reason, out$error_code, out$index)
  }
  out
}

#' Version of the C library.
library_version <- function() .Call("w_version", PACKAGE = "ricemathcombustion")

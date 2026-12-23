# Numbers with an uncertainty (S3 class `uncertain`).
# The package only knows the class name and the accessors `nominal` and `std_dev`: a function of
# that name on the search path, else the list element of that name. It does not import the class.
# A plain call never reaches this file: rm_any_measured() is the first check of a function that
# accepts measured numbers, and it looks at the class only.

rm_is_measured <- function(x) inherits(x, "uncertain")

rm_any_measured <- function(...) {
  for (x in list(...)) if (rm_is_measured(x)) return(TRUE)
  FALSE
}

rm_accessor <- function(x, what) {
  f <- get0(what, mode = "function")
  if (is.function(f)) as.double(f(x)) else as.double(x[[what]])
}

rm_fields <- list(
  cj_detonation = c("mach", "p_ratio", "rho_ratio", "t_ratio"),
  normal_shock = c("mach", "p_ratio", "rho_ratio", "t_ratio", "p0_ratio")
)

# Correlation of the measured inputs: 1 for the same object twice, else covariance() when the
# class has it, else 0. NULL means the identity.
rm_correlation <- function(args, sd) {
  n <- length(args)
  corr <- diag(1, n)
  cov_fn <- get0("covariance", mode = "function")
  for (i in seq_len(n)) {
    for (j in seq_len(n)) {
      if (i < j && rm_is_measured(args[[i]]) && rm_is_measured(args[[j]]) && sd[i] > 0 && sd[j] > 0) {
        r <- 0
        if (identical(args[[i]], args[[j]])) {
          r <- 1
        } else if (is.function(cov_fn)) {
          r <- as.double(cov_fn(args[[i]], args[[j]])) / (sd[i] * sd[j])
        }
        corr[i, j] <- r
        corr[j, i] <- r
      }
    }
  }
  if (identical(corr, diag(1, n))) NULL else as.double(corr)
}

rm_measured_call <- function(short, args, single = FALSE, flag = NULL) {
  keys <- names(args)
  nominal <- as.double(mapply(function(x, k) {
    if (rm_is_measured(x)) rm_accessor(x, "nominal") else rm_number(x, k)
  }, args, keys))
  sd <- as.double(vapply(args, function(x) if (rm_is_measured(x)) rm_accessor(x, "std_dev") else 0, numeric(1)))
  if (any(is.na(sd) | is.infinite(sd) | sd < 0)) {
    rm_stop("BadStdDev", "std_dev", "must be finite and not negative")
  }
  out <- rm_call("w_propagate", short, rm_single(single), nominal, sd, rm_correlation(args, sd),
                 if (is.null(flag)) 0L else rm_flag(flag, "supersonic"))
  fields <- if (is.null(rm_fields[[short]])) "value" else rm_fields[[short]]
  grad <- matrix(out$grad, nrow = length(fields), byrow = TRUE)
  result <- vector("list", length(fields))
  names(result) <- fields
  unavailable <- list()
  warned <- integer()
  for (k in seq_along(fields)) {
    note <- out$note[k]
    where <- if (note %/% 256L > 0L) keys[note %/% 256L] else "an input"
    if (note %% 256L == 2L) {
      unavailable[[fields[k]]] <- paste0("not available (input ", where, ")")
      result[[k]] <- NA_real_
      next
    }
    if (note %% 256L == 1L && !(note %in% warned)) {
      warned <- c(warned, note)
      warning(structure(
        class = c("ricemath_near_limit", "ricemath_combustion_warning", "warning", "condition"),
        list(message = paste0("near_limit: input ", where, " is within 2 std_dev of its limit"),
             call = NULL, field = where)
      ))
    }
    total <- NULL
    for (i in seq_along(args)) {
      if (rm_is_measured(args[[i]])) {
        term <- grad[k, i] * (args[[i]] - nominal[i])
        total <- if (is.null(total)) term else total + term
      }
    }
    result[[k]] <- if (is.null(total)) out$value[k] else out$value[k] + total
  }
  if (length(fields) == 1L) return(result[[1L]])
  structure(c(result, list(unavailable = unavailable)), class = c("ricemath_uncertain_result", "list"))
}

print.ricemath_uncertain_result <- function(x, ...) {
  for (k in setdiff(names(x), "unavailable")) {
    if (is.null(x$unavailable[[k]])) {
      cat(k, ": ", sep = "")
      print(x[[k]])
    } else {
      cat(k, ": unavailable, ", x$unavailable[[k]], "\n", sep = "")
    }
  }
  if (length(x$unavailable)) cat("unavailable:", paste(names(x$unavailable), collapse = ", "), "\n")
  invisible(x)
}

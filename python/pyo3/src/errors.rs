//! The exception classes of the module and the one mapping from a crate error to a class.
//!
//! The classes have the names, bases, fields and status numbers of the ctypes layer
//! (`python/pyrmathcombustion/_errors.py`). The table [`CLASSES`] is the only source of the names
//! and the status numbers in this module.

use pyo3::prelude::*;
use pyo3::types::PyDict;
use ricemath_combustion::Error;

/// One exception class: its C status number, its name and its second base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class {
    /// The C status kind (the low byte of the C status).
    pub status: i32,
    /// The class name.
    pub name: &'static str,
    /// `true`: the second base is `ValueError`; `false`: it is `ArithmeticError`.
    pub value_error: bool,
}

const fn class(status: i32, name: &'static str, value_error: bool) -> Class {
    Class {
        status,
        name,
        value_error,
    }
}

/// The exception classes in the order of their C status numbers 1 to 8.
pub const CLASSES: [Class; 8] = [
    class(1, "InvalidInput", true),
    class(2, "OutOfRange", true),
    class(3, "NoSolution", false),
    class(4, "NoConvergence", false),
    class(5, "Singular", false),
    class(6, "NullPointer", true),
    class(7, "Panic", false),
    class(8, "UnknownError", false),
];

/// The class for a status kind that is not in [`CLASSES`] (as in the ctypes layer).
pub const FALLBACK: Class = class(8, "UnknownError", false);

/// The C status kind of a crate error (the C library gives the same kind for the same error).
#[must_use]
pub const fn status_of(error: &Error) -> i32 {
    match error {
        Error::InvalidInput { .. } => 1,
        Error::OutOfRange { .. } => 2,
        Error::NoSolution { .. } => 3,
        Error::NoConvergence { .. } => 4,
        Error::Singular => 5,
        _ => FALLBACK.status,
    }
}

/// The class of a C status: the class of its low byte, or [`FALLBACK`].
#[must_use]
pub fn class_for_status(status: i32) -> Class {
    let kind = status & 255;
    CLASSES
        .iter()
        .copied()
        .find(|class| class.status == kind)
        .unwrap_or(FALLBACK)
}

/// The class of a crate error: the class that the ctypes layer raises for the same C status.
#[must_use]
pub fn class_for_error(error: &Error) -> Class {
    class_for_status(status_of(error))
}

/// The Python source of the classes. It runs in the namespace of the module, with `_CLASSES`
/// set from [`CLASSES`]. The constructor takes the decoded C detail, and the fields are those of
/// the ctypes class.
const SOURCE: &core::ffi::CStr = cr#"
class CombustionError(Exception):
    """A native status with its caller-owned diagnostic fields."""

    def __init__(self, status, kind_name, name, reason, **present):
        """Keep only the numeric fields given as present."""
        self.status = status
        self.kind = status & 255
        self.kind_name = kind_name
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >> 8 else None
        for field in "expected found index expected_value found_value".split():
            if field in present:
                setattr(self, field, present[field])
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = {}
for _status, _name, _value_error in _CLASSES:
    _base = ValueError if _value_error else ArithmeticError
    _doc = f"Native {_name} failure."
    ERRORS[_status] = type(
        _name, (CombustionError, _base), {"__doc__": _doc, "__module__": __name__}
    )
    globals()[_name] = ERRORS[_status]
del _status, _name, _value_error, _base, _doc, _CLASSES
"#;

/// The name of the class of a C status (the Rust mapping, for the tests of the module).
#[pyfunction]
#[must_use]
pub fn class_name(status: i32) -> &'static str {
    class_for_status(status).name
}

/// Adds the exception classes, `ERRORS` and [`class_name`] to the module.
///
/// # Errors
///
/// A Python error of the class source or of the module dictionary.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let table: Vec<(i32, &str, bool)> = CLASSES
        .iter()
        .map(|class| (class.status, class.name, class.value_error))
        .collect();
    let namespace: Bound<'_, PyDict> = module.dict();
    namespace.set_item("_CLASSES", table)?;
    module.py().run(SOURCE, Some(&namespace), None)?;
    module.add_function(wrap_pyfunction!(class_name, module)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text between `start` and the next `end` after it, in `text`.
    fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
        let (_, rest) = text.split_once(start)?;
        Some(rest.split_once(end)?.0)
    }

    #[test]
    fn status_to_class_matches_ctypes_table() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../pyrmathcombustion/_errors.py"
        );
        let source = std::fs::read_to_string(path).unwrap_or_default();
        let names = between(&source, "ERROR_NAMES = (\n    \"", "\"").unwrap_or_default();
        let value_kinds: Vec<i32> = between(&source, "if kind in {", "}")
            .unwrap_or_default()
            .split(',')
            .filter_map(|kind| kind.trim().parse().ok())
            .collect();
        let fallback: i32 = between(&source, "ERRORS.get(code & 255, ERRORS[", "]")
            .and_then(|kind| kind.parse().ok())
            .unwrap_or_default();
        let expected: Vec<(i32, &str, bool)> = names
            .split_whitespace()
            .zip(1..)
            .map(|(name, status)| (status, name, value_kinds.contains(&status)))
            .collect();
        let rust: Vec<(i32, &str, bool)> = CLASSES
            .iter()
            .map(|class| (class.status, class.name, class.value_error))
            .collect();
        assert_eq!(expected, rust);
        assert_eq!(fallback, FALLBACK.status);
        assert!(CLASSES.contains(&FALLBACK));
        for class in CLASSES {
            assert_eq!(class_for_status(class.status), class);
            assert_eq!(class_for_status(class.status | (3 << 8)), class);
        }
        for status in [0, 12, 200, 255, 0x0c | (1 << 8)] {
            assert_eq!(class_for_status(status), FALLBACK);
        }
        let errors = [
            (
                Error::InvalidInput {
                    name: "t",
                    reason: "r",
                },
                "InvalidInput",
            ),
            (Error::OutOfRange { name: "t" }, "OutOfRange"),
            (Error::NoSolution { reason: "r" }, "NoSolution"),
            (Error::NoConvergence { iterations: 3 }, "NoConvergence"),
            (Error::Singular, "Singular"),
        ];
        for (error, name) in errors {
            assert_eq!(class_for_error(&error).name, name);
        }
    }
}

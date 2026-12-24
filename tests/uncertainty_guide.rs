//! Runs each Rust example of `docs/guide/numbers-with-an-uncertainty.md` and compares its output
//! with the text block on the page. The README section and the guide order are checked too.
use core::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// This macro takes the place of `println!`, so that a test can read the text that an example prints.
macro_rules! println {
    ($($arg:tt)*) => {
        {
            let text = format!($($arg)*);
            $crate::OUT.with(|out| {
                out.borrow_mut().push_str(&text);
                out.borrow_mut().push('\n');
            })
        }
    };
}

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const README: &str = include_str!("../README.md");

// Each example below is a copy of one Rust block of the guide page.
mod plain_call {
    use ricemath_combustion::{Error, reaction::arrhenius_rate};

    fn main() -> Result<(), Error> {
        let k = arrhenius_rate(1e10_f64, 0.5, 8000.0, 1000.0)?;
        println!("k = {k:.6e}");
        Ok(())
    }
    pub(crate) fn run() {
        main().unwrap();
    }
}

mod uncertain_call {
    use ricemath_combustion::reaction::arrhenius_rate;
    use ricemath_combustion::reaction::arrhenius_rate_u;
    use ricemath_combustion::uncertain::Measured;

    fn main() -> Result<(), ricemath_combustion::uncertain::UncertainError> {
        let k = arrhenius_rate_u(
            Measured::exact(1e10_f64),
            Measured::exact(0.5),
            Measured::exact(8000.0),
            Measured::new(1000.0, 10.0)?,
        )?;
        let plain = arrhenius_rate(1e10_f64, 0.5, 8000.0, 1000.0)?;
        println!("k = {:.6e} +/- {:.3e}", k.value, k.std_dev);
        println!(
            "same bits as the plain call: {}",
            k.value.to_bits() == plain.to_bits()
        );
        Ok(())
    }
    pub(crate) fn run() {
        main().unwrap();
    }
}

mod warning_call {
    use ricemath_combustion::reaction::arrhenius_rate_u;
    use ricemath_combustion::uncertain::Measured;

    fn main() -> Result<(), ricemath_combustion::uncertain::UncertainError> {
        // The temperature 300 K with 200 K std_dev: 2 std_dev reach below 0 K.
        let k = arrhenius_rate_u(
            Measured::exact(1e10_f64),
            Measured::exact(0.5),
            Measured::exact(8000.0),
            Measured::new(300.0, 200.0)?,
        )?;
        if let Some(w) = k.warning {
            println!("warning: {w}");
        }
        println!("k = {:.6e}", k.value);
        Ok(())
    }
    pub(crate) fn run() {
        main().unwrap();
    }
}

mod correlated_call {
    use ricemath_combustion::reaction::arrhenius_rate_propagate;

    fn main() -> Result<(), ricemath_combustion::uncertain::UncertainError> {
        let x = [1e10_f64, 0.5, 8000.0, 1000.0];
        let sd = [0.0, 0.0, 400.0, 10.0];
        let mut r = [[0.0; 4]; 4];
        for (i, row) in r.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        let independent = arrhenius_rate_propagate(x, sd, Some(&r))?;
        r[2][3] = 0.9;
        r[3][2] = 0.9;
        let linked = arrhenius_rate_propagate(x, sd, Some(&r))?;
        println!("independent: std_dev = {:.3e}", independent.output.std_dev);
        println!("linked: std_dev = {:.3e}", linked.output.std_dev);
        Ok(())
    }
    pub(crate) fn run() {
        main().unwrap();
    }
}

type Example = (&'static str, fn());
const EXAMPLES: [Example; 4] = [
    ("plain_call", plain_call::run),
    ("uncertain_call", uncertain_call::run),
    ("warning_call", warning_call::run),
    ("correlated_call", correlated_call::run),
];

fn printed(run: fn()) -> String {
    OUT.with(|out| out.borrow_mut().clear());
    run();
    OUT.with(|out| out.borrow().clone())
}

fn compact(text: &str) -> String {
    text.split_whitespace().collect()
}

// Given each Rust example of the guide, when it runs, then it prints the text block after it.
#[test]
fn guide_examples_run() {
    let source = compact(include_str!("uncertainty_guide.rs"));
    let chunks: Vec<_> = GUIDE.split("```rust\n").skip(1).collect();
    assert_eq!(chunks.len(), EXAMPLES.len());
    for (chunk, (name, run)) in chunks.iter().zip(EXAMPLES) {
        let (code, after) = chunk.split_once("```\n").unwrap();
        let shown = after.split_once("```text\n").unwrap().1;
        let shown = shown.split("```").next().unwrap();
        assert!(source.contains(&compact(code)), "example drift: {name}");
        assert_eq!(printed(run), shown, "printed result differs: {name}");
    }
}

// Given the examples, when this test is run with --ignored, then it prints each result for the guide.
#[test]
#[ignore = "prints the results that the guide shows"]
fn dump_example_outputs() {
    for (name, run) in EXAMPLES {
        print!("@@@ {name}\n{}", printed(run));
    }
}

// Given the guide, when the headers are read, then the second section is the one on plain calls.
#[test]
fn guide_second_section_is_no_change() {
    let heads: Vec<_> = GUIDE
        .lines()
        .filter(|l| l.starts_with("# ") || l.starts_with("## "))
        .collect();
    assert_eq!(
        heads.get(1),
        Some(&"## Without uncertainty nothing changes")
    );
    let plain = GUIDE.find("arrhenius_rate(").unwrap();
    let first_u = GUIDE.find("arrhenius_rate_u").unwrap();
    assert!(plain < first_u, "the plain call comes first");
}

// Given the README, when it is read, then the plain call comes before the uncertain section, which
// links to the guide.
#[test]
fn readme_uncertain_section_is_late() {
    let section = README.find("## Numbers with an uncertainty").unwrap();
    let quick = README.find("## Quick start").unwrap();
    let functions = README.find("## Functions").unwrap();
    assert!(quick < functions && functions < section);
    assert!(
        !README[..section].contains("uncertain"),
        "nothing about uncertainty before the section"
    );
    let tail = &README[section..];
    assert!(tail.contains("docs/guide/numbers-with-an-uncertainty.md"));
    let end = tail[3..].find("\n## ").map_or(tail.len(), |n| n + 3);
    assert!(tail[..end].lines().count() <= 24, "the section is short");
}

// Given the function reference, when each function in scope is read, then it names the uncertain
// form, the warnings and the unavailable outputs.
#[test]
fn functions_page_names_uncertain_form() {
    let page = include_str!("../docs/pages/functions.md");
    let scope = include_str!("../docs/uncertainty-scope.md");
    for line in scope.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        let (name, kind) = (cells[1].trim_matches('`'), cells[3]);
        if kind != "in scope" && kind != "not in scope" {
            continue;
        }
        let head = format!("### {name}\n");
        let Some(start) = page.find(&head) else {
            continue;
        };
        let body = &page[start + head.len()..];
        let body = &body[..body.find("\n### ").unwrap_or(body.len())];
        let line = body
            .lines()
            .find(|l| l.starts_with("**With uncertainty:**"));
        let line = line.unwrap_or_else(|| panic!("no uncertainty line for {name}"));
        if kind == "in scope" {
            assert!(
                line.contains(&format!("{name}_u")),
                "{name}: the uncertain form"
            );
            assert!(line.contains("Warning:"), "{name}: warnings");
            assert!(line.contains("Unavailable:"), "{name}: unavailable outputs");
        } else {
            assert!(line.contains("plain numbers only"), "{name}: plain only");
        }
    }
}

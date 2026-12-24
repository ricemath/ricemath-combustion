//! Given/When/Then checks for the function explanations and drawing.
use std::fs;
use std::path::Path;

fn page() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md"))
        .expect("read function page")
}

fn functions(text: &str) -> Vec<(&str, &str)> {
    text.split("\n### ")
        .skip(1)
        .map(|s| s.split_once('\n').expect("function heading"))
        .collect()
}

fn paragraph<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(label)
        .expect("required paragraph")
        .1
        .trim_start()
        .split("\n\n")
        .next()
        .expect("paragraph text")
}

// Given public calls, when the group map is read, then it follows the glossary and connects the groups.
#[test]
fn function_group_map() {
    let text = page();
    let start = text
        .find("\n## How the parts fit together\n")
        .expect("group map");
    let before = &text[..start];
    assert_eq!(
        before
            .rsplit_once("\n## ")
            .expect("glossary")
            .1
            .lines()
            .next(),
        Some("Words to know")
    );
    let map = text[start..]
        .split("\n## Species data")
        .next()
        .expect("map body");
    for name in [
        "element_totals",
        "mixture_h_r",
        "equilibrium_hp",
        "rocket_frozen",
        "rocket_shifting",
        "rate_of_progress",
        "normal_shock",
    ] {
        assert!(
            map.contains(&format!("](#{name})")),
            "missing map call: {name}"
        );
    }
    assert!(map.lines().filter(|s| s.starts_with("- ")).count() >= 6);
}

// Given the base function facts, when additions are excluded, then every labeled paragraph remains byte-identical.
#[test]
fn preserve_function_facts_and_synchronized_wording() {
    let text = page();
    let body = text.split_once("### ").expect("functions").1;
    let original = body
        .split("\n\n")
        .map(str::trim)
        .filter(|s| {
            s.starts_with("**")
                && !s.starts_with("**[")
                && !s.starts_with("**More detail:**")
                && !s.starts_with("**How it fits:**")
                && !s.starts_with("**With uncertainty:**")
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let fingerprint = original
        .bytes()
        .fold(14_695_981_039_346_656_037_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
        });
    assert_eq!(fingerprint, ORIGINAL_FACTS);
    assert_eq!(functions(&text).len(), 58);
}

// Given every function, when its detail is read, then it follows plain words and explains a method in 2 to 6 sentences.
#[test]
fn explain_every_function_result_and_method() {
    let text = page();
    for (name, body) in functions(&text) {
        let plain = body.find("**In plain words:**").expect("plain words");
        let detail = body.find("**More detail:**").expect(name);
        let fits = body.find("**How it fits:**").expect(name);
        assert!(plain < detail && detail < fits, "{name}");
        assert_eq!(body.matches("**More detail:**").count(), 1, "{name}");
        let p = paragraph(body, "**More detail:**");
        assert!(
            (2..=6).contains(&(p.matches(". ").count() + 1)),
            "{name}: {p}"
        );
        assert!(
            p.contains("https://en.wikipedia.org/wiki/"),
            "{name}: method link"
        );
    }
}

// Given each function, when related calls are followed, then at least one other function anchor exists.
#[test]
fn related_function_navigation() {
    let text = page();
    let all = functions(&text);
    for target in text.split("](#").skip(1) {
        let anchor = target.split(')').next().expect("anchor");
        assert!(
            all.iter()
                .any(|(n, _)| n.replace(':', "").to_lowercase() == anchor),
            "broken page link: {anchor}"
        );
    }
    for (name, body) in &all {
        let p = paragraph(body, "**How it fits:**");
        assert!((1..=3).contains(&(p.matches(". ").count() + 1)), "{name}");
        assert!(p.contains("](#"), "{name}");
        for target in p.split("](#").skip(1) {
            let anchor = target.split(')').next().expect("anchor");
            assert!(
                all.iter()
                    .any(|(n, _)| n.replace(':', "").to_lowercase() == anchor),
                "{anchor}"
            );
            assert_ne!(
                name.replace(':', "").to_lowercase(),
                anchor,
                "self link only: {name}"
            );
        }
    }
}

// Given technical vocabulary, when first-use aids are inspected, then the glossary covers the added concepts.
#[test]
fn page_wide_terminology_coverage() {
    let text = page();
    let glossary = text
        .split_once("## Words to know\n")
        .expect("glossary")
        .1
        .split("\n## ")
        .next()
        .expect("glossary body");
    for term in [
        "Gibbs",
        "Newton",
        "Illinois",
        "Golden-section",
        "Mass action",
        "Concentration",
        "Derivative",
        "Condensed phase",
        "Ion",
        "Stagnation",
        "Logarithm",
        "Matrix",
        "Valence",
        "Isentropic",
        "Characteristic velocity",
        "Thrust coefficient",
        "Specific impulse",
        "Activation energy",
    ] {
        assert!(glossary.contains(term), "{term}");
    }
    assert!(text.contains("reading aids"));
    assert!(!text.contains("http://en.wikipedia.org"));
    assert!(!text.contains("https://wikipedia.org"));
}

fn drawings(text: &str) -> Vec<(&str, &str, String)> {
    text.split("![")
        .skip(1)
        .map(|s| {
            let (alt, rest) = s.split_once("](").expect("image alt");
            let path = rest.split(')').next().expect("image path");
            assert!(
                path.starts_with("../images/")
                    && Path::new(path).extension().is_some_and(|ext| ext == "svg")
            );
            let file = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("docs/pages")
                .join(path);
            (alt, path, fs::read_to_string(file).expect("read drawing"))
        })
        .collect()
}

// Given SVG files, when their markup is inspected, then they are small, local and accessible.
#[test]
fn safe_accessible_svg_files() {
    let text = page();
    let images = drawings(&text);
    assert!((1..=4).contains(&images.len()));
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/images");
    let count = fs::read_dir(folder)
        .expect("image folder")
        .map(|e| e.expect("image entry").path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "svg"))
        .count();
    assert_eq!(count, images.len(), "every drawing must be referenced");
    for (_, _, svg) in images {
        assert!(svg.len() <= 40 * 1024);
        for required in ["<title", "<desc", "role=\"img\"", "aria-labelledby="] {
            assert!(svg.contains(required), "{required}");
        }
        let lower = svg.to_lowercase();
        for forbidden in [
            "<script",
            "href=",
            "<image",
            "<foreignobject",
            "<!entity",
            "<!doctype",
            "@font",
            "url(",
            "<style",
        ] {
            assert!(!lower.contains(forbidden), "{forbidden}");
        }
        for token in lower.split_whitespace().filter(|s| s.contains('=')) {
            assert!(!token.starts_with("on"), "event attribute {token}");
        }
    }
}

// Given each image, when its presentation is checked, then alt text, fixed contrast and readable type are present.
#[test]
fn readable_and_supported_illustrations() {
    let text = page();
    let channel = |c: u8| {
        let v = f64::from(c) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = |rgb: [u8; 3]| {
        rgb.into_iter()
            .zip([0.2126, 0.7152, 0.0722])
            .map(|(c, weight)| channel(c) * weight)
            .sum::<f64>()
    };
    for background in [[255, 255, 255], [237, 243, 250]] {
        let contrast = (luminance(background) + 0.05) / (luminance([23, 43, 77]) + 0.05);
        assert!(contrast >= 4.5, "text contrast: {contrast}");
    }
    for (alt, _, svg) in drawings(&text) {
        assert!(alt.split_whitespace().count() >= 8);
        assert!(
            svg.contains("fill=\"#ffffff\""),
            "opaque white background on both themes"
        );
        assert!(svg.contains("#172b4d"), "dark text and lines on white");
        for size in svg.split("font-size=\"").skip(1) {
            let px = size
                .split('"')
                .next()
                .expect("size")
                .parse::<u32>()
                .expect("pixel size");
            assert!(px >= 12);
        }
        assert!(svg.contains("font-size=\""));
    }
    assert!(text.contains("Illustration, not to scale."));
}

// Given this documentation row, when checks run, then no application-state or Petri operations are needed.
#[test]
fn function_documentation_execution_guardrails() {
    let start = std::time::Instant::now();
    let text = page();
    assert_eq!(functions(&text).len(), 58);
    assert!(start.elapsed().as_secs() < 60);
}

const ORIGINAL_FACTS: u64 = 7_273_857_436_507_556_461;

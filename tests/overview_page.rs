//! Checks the overview and glossary of `docs/pages/functions.md`.

use ricemath_combustion::{equivalence_ratio, stoichiometric_ratio};
use std::fs;
use std::path::Path;

fn page() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md");
    fs::read_to_string(path).expect("read functions page")
}

fn section(text: &str, heading: &str) -> String {
    let start = text.find(heading).expect("heading exists") + heading.len();
    let rest = &text[start..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    rest[..end].to_string()
}

fn bullets_after(block: &str, title: &str) -> Vec<String> {
    let start = block.find(title).expect("list title exists") + title.len();
    block[start..]
        .lines()
        .skip(1)
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| l.starts_with("- "))
        .map(str::to_string)
        .collect()
}

// Given the page, when the overview is read, then it opens with 1 or 2 sentences and has the three headings.
#[test]
fn overview_opens_plainly_and_has_headings() {
    let overview = section(&page(), "## In plain words");
    let first = overview.trim().lines().next().expect("first paragraph");
    let sentences = first.matches(". ").count() + 1;
    assert!((1..=2).contains(&sentences), "{first}");
    for title in [
        "**What you can do with it**",
        "**Who uses it**",
        "**Main topics**",
    ] {
        assert!(overview.contains(title), "{title}");
    }
}

// Given the function sections, when the task list is read, then it has 3 to 8 items and every link resolves.
#[test]
fn task_links_point_to_real_sections() {
    let text = page();
    let overview = section(&text, "## In plain words");
    let tasks = bullets_after(&overview, "**What you can do with it**");
    assert!((3..=8).contains(&tasks.len()), "{tasks:?}");
    for line in &tasks {
        assert!(line.contains("](#"), "function link: {line}");
        for rest in line.split("](#").skip(1) {
            let name = &rest[..rest.find(')').expect("close")];
            assert!(text.contains(&format!("\n### {name}\n")), "{name}");
            assert!(line.contains(&format!("[`{name}`](#{name})")), "{line}");
        }
    }
}

// Given users and topics, when read, then users number 2 to 5 and every topic links to English Wikipedia.
#[test]
fn users_and_topics_are_listed() {
    let overview = section(&page(), "## In plain words");
    let users = bullets_after(&overview, "**Who uses it**");
    assert!((2..=5).contains(&users.len()), "{users:?}");
    let topics = bullets_after(&overview, "**Main topics**");
    assert!(topics.len() >= 6);
    for topic in [
        "Flame temperature",
        "Equilibrium",
        "Rocket flow",
        "Heat properties",
        "Reaction speed",
        "Shock waves",
    ] {
        assert!(topics.iter().any(|line| line.contains(topic)), "{topic}");
    }
    for t in &topics {
        assert!(t.contains("](https://en.wikipedia.org/wiki/"), "{t}");
    }
}

// Given the worked example, when run on the library, then the stated results hold.
#[test]
fn worked_example_matches_the_library() {
    let valence = [4.0_f64, 1.0, -2.0];
    let fuel = [1.0, 4.0, 0.0];
    let oxidizer = [0.0, 0.0, 2.0];
    let ratio = stoichiometric_ratio(&valence, &fuel, &oxidizer).expect("ratio");
    assert!((ratio - 2.0).abs() < 1e-12, "{ratio}");
    let phi = equivalence_ratio(&valence, &fuel, &oxidizer, 4.0).expect("phi");
    assert!((phi - 0.5).abs() < 1e-12, "{phi}");
    let overview = section(&page(), "## In plain words");
    assert!(overview.contains("returns 2.") && overview.contains("returns 0.5"));
}

fn visible(text: &str) -> String {
    // Drop code spans and link targets so only reader-facing words remain.
    let mut out = String::new();
    let mut skip_to: Option<char> = None;
    let mut prev = ' ';
    let mut tag = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        if in_tag {
            tag.push(c);
            if c == '>' {
                if tag.starts_with("<abbr ") {
                    out.push_str("<abbr>");
                } else if tag == "</abbr>" {
                    out.push_str("</abbr>");
                }
                tag.clear();
                in_tag = false;
            }
        } else if let Some(end) = skip_to {
            if c == end {
                skip_to = None;
            }
        } else if c == '<' {
            in_tag = true;
            tag.push(c);
        } else if c == '`' {
            skip_to = Some('`');
        } else if c == '(' && prev == ']' {
            skip_to = Some(')');
        } else {
            out.push(c);
        }
        prev = c;
    }
    out
}

// Given the glossary, when the overview is read, then each glossary term used there is first wrapped in a hover or link.
#[test]
fn terms_have_first_use_help_and_glossary_links() {
    let text = page();
    let glossary = section(&text, "## Words to know");
    let overview = section(&text, "## In plain words");
    let shown = visible(&overview);
    assert!(overview.contains("<abbr title=\"a fixed, very large count of molecules\">mol</abbr>"));
    assert!(glossary.contains("**<abbr title=\"a flame that moves faster than sound and pushes a shock wave in front of it\">Detonation</abbr>:**"));
    for line in glossary.lines().filter(|l| l.starts_with("- **")) {
        let inner = &line[4..line.find(":**").expect("term end")];
        let name = if let Some(link) = inner.strip_prefix('[') {
            link.split(']').next().expect("link label")
        } else {
            inner
                .split("\">")
                .nth(1)
                .expect("hover label")
                .split("</abbr>")
                .next()
                .expect("hover end")
        }
        .to_lowercase();
        if name.is_empty() {
            continue;
        }
        assert!(
            line.contains("<abbr title=\"") || line.contains("](https://en.wikipedia.org/wiki/"),
            "{line}"
        );
        if let Some(at) = shown.to_lowercase().find(&name) {
            let before = &shown[..at];
            let open = before
                .rfind("<abbr")
                .is_some_and(|a| !before[a..].contains("</abbr>"));
            assert!(open, "first use of {name} has no hover definition");
        }
    }
}

// Given every Wikipedia link in the sections, when parsed, then each is an English article URL.
#[test]
fn wikipedia_links_are_english_articles() {
    let text = page();
    let both = format!(
        "{}{}",
        section(&text, "## In plain words"),
        section(&text, "## Words to know")
    );
    let mut count = 0;
    for part in both.split("](https://").skip(1) {
        let url = &part[..part.find(')').unwrap_or(part.len())];
        if url.starts_with("en.wikipedia.org/wiki/") {
            count += 1;
            assert!(!url.contains(' '), "{url}");
        }
    }
    assert!(count >= 10, "{count}");
    assert!(!text.contains("Wikipedia entry"), "no citation entry");
}

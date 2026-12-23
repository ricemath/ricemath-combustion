//! Writes `tests/data/plain_api.txt` again. Run from the repository root:
//!
//! `cargo test --offline --locked --test plain_api_write -- --ignored`
//!
//! Run it only when a signature or a result is meant to change. `plain_api_unchanged.rs`
//! never writes the data.

mod plain_api;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run it by hand"]
fn write_plain_api_data() -> Result<(), Box<dyn core::error::Error>> {
    // Given the sources, when run, then the data file holds one line per pinned item.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut text = plain_api::all_lines(root)?.join("\n");
    text.push('\n');
    std::fs::write(root.join("tests/data/plain_api.txt"), text)?;
    Ok(())
}

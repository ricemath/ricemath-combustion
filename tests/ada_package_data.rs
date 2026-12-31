//! Checks the fixed author and maintainer fields of the Ada package file `ada/alire.toml`.
//! The file is read at run time. The crate package has no ada/ folder, so the test prints a
//! message and passes when the folder is not there.

use std::fs;
use std::path::Path;

#[test]
fn ada_alire_author_fields_are_fixed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ada = root.join("ada");
    if !ada.is_dir() {
        eprintln!("ada_package_data skipped: ada/ is not in this package");
        return;
    }
    let path = ada.join("alire.toml");
    let text = fs::read_to_string(&path).expect("ada/alire.toml must exist when ada/ exists");
    assert!(
        text.lines()
            .any(|l| l.trim() == r#"authors = ["Kevin J. Rice"]"#),
        "ada/alire.toml must contain exactly authors = [\"Kevin J. Rice\"]"
    );
    assert!(
        text.lines()
            .any(|l| l.trim() == r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "ada/alire.toml must contain exactly maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
}

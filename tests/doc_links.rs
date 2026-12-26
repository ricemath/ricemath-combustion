//! Links of `README.md` and of the guide pages. It reads repository files that the crate package
//! does not hold.

// Given README and guide pages, when links are followed, then each local target exists and the index lists every page.
#[test]
fn readme_and_guide_links_resolve() {
    let mut files = vec![std::path::PathBuf::from("README.md")];
    for entry in std::fs::read_dir("docs/guide").unwrap() {
        files.push(entry.unwrap().path());
    }
    let index = std::fs::read_to_string("docs/guide/index.md").unwrap();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let base = file.parent().unwrap().to_path_buf();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap();
            assert!(base.join(path).exists(), "broken link {target} in {file:?}");
        }
        let name = file.file_name().unwrap().to_str().unwrap();
        if name != "index.md" && file.starts_with("docs/guide") {
            assert!(
                index.contains(&format!("]({name})")),
                "not in index: {name}"
            );
        }
    }
}

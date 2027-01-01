//! Coverage of the C number forms against the shared index.
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn every_index_form_has_a_binding_or_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let coverage = fs::read_to_string(root.join("docs/c-number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_combustion.h")).unwrap();
    let rows: BTreeMap<_, _> = coverage
        .lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            ((fields[0], fields[1]), fields)
        })
        .collect();
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let row = rows.get(&(fields[0], fields[1])).unwrap();
        for (source, target) in [(3, 2), (5, 3), (6, 4)] {
            if fields[source] == "-" {
                assert_eq!(row[target], "-");
            } else if row[target] == "-" {
                assert!(!row[5].is_empty(), "{} has no reason", fields[1]);
            } else {
                assert!(header.contains(&format!(" {}(", row[target])));
            }
        }
    }
    for page in ["docs/c-api.md", "capi/README.md"] {
        assert!(
            fs::read_to_string(root.join(page))
                .unwrap()
                .contains("c-number-forms.tsv")
        );
    }
}

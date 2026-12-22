//! Shared reader of `tests/data/*.tsv` rows and of the synthetic species (test helper).
use ricemath_combustion::Nasa7;
use std::collections::HashMap;

/// One value row: function, case, index, the inputs, the oracle value and its bound.
pub(crate) struct Row {
    pub(crate) function: String,
    pub(crate) index: String,
    pub(crate) inputs: HashMap<String, String>,
    pub(crate) o: f64,
    pub(crate) bound: f64,
}

impl Row {
    pub(crate) fn num(&self, key: &str) -> f64 {
        self.inputs[key].parse().unwrap()
    }
    pub(crate) fn list(&self, key: &str) -> Vec<f64> {
        self.inputs[key]
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect()
    }
    pub(crate) fn names(&self, key: &str) -> Vec<String> {
        self.inputs[key].split(',').map(str::to_string).collect()
    }
}

/// Reads a data file; the bound is `scale * k`.
pub(crate) fn rows(text: &str) -> Vec<Row> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 12);
            Row {
                function: f[0].to_string(),
                index: f[4].to_string(),
                inputs: f[3]
                    .split(';')
                    .map(|s| {
                        let (k, v) = s.split_once('=').unwrap();
                        (k.to_string(), v.to_string())
                    })
                    .collect(),
                o: f[6].parse().unwrap(),
                bound: f[9].parse::<f64>().unwrap() * f[10].parse::<f64>().unwrap(),
            }
        })
        .collect()
}

fn table() -> Vec<Vec<&'static str>> {
    include_str!("../fixtures/species.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect()
}

fn floats(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

/// The `Nasa7` species, formula matrix (row per element) and molar masses of the inputs.
pub(crate) fn system_data(row: &Row) -> (Vec<Nasa7<f64>>, Vec<f64>, Vec<f64>) {
    let table = table();
    let names = row.names("species");
    let mut thermo = Vec::new();
    let mut masses = Vec::new();
    let mut atoms: Vec<HashMap<String, f64>> = Vec::new();
    for name in &names {
        let f = table.iter().find(|f| f[0] == name).unwrap();
        let [lo, mid, hi]: [f64; 3] = floats(f[4]).try_into().unwrap();
        let (low, high) = f[5].split_once('|').unwrap();
        thermo.push(
            Nasa7::new(
                lo,
                mid,
                hi,
                floats(low).try_into().unwrap(),
                floats(high).try_into().unwrap(),
            )
            .unwrap(),
        );
        masses.push(f[3].parse().unwrap());
        atoms.push(
            f[2].split(',')
                .map(|p| {
                    let (e, k) = p.split_once(':').unwrap();
                    (e.to_string(), k.parse().unwrap())
                })
                .collect(),
        );
    }
    let formula = row
        .names("elements")
        .iter()
        .flat_map(|e| {
            atoms
                .iter()
                .map(|a| a.get(e).copied().unwrap_or(0.0))
                .collect::<Vec<_>>()
        })
        .collect();
    (thermo, formula, masses)
}

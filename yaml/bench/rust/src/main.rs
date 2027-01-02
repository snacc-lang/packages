//! The work of `../../main.sn`.

use saphyr::LoadableYamlNode;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Record {
    id: i64,
    name: String,
    active: bool,
    score: f64,
    tags: Vec<String>,
    owner: Owner,
}

#[derive(Serialize, Deserialize)]
struct Owner {
    login: String,
    since: i64,
}

fn typed(src: &str) -> Vec<Record> {
    serde_saphyr::from_str(src).expect("it is YAML")
}

fn values(src: &str) -> i64 {
    let all = saphyr::Yaml::load_from_str(src).expect("it is YAML");
    let one = &all[0];
    let len = one.as_sequence().map(Vec::len).or_else(|| one.as_mapping().map(|all| all.len()));
    len.unwrap_or(0) as i64
}

fn main() {
    let mut bench = peer::Bench::from_args();
    let small = bench.text("small.yaml");
    let large = bench.text("records.yaml");
    let long = bench.text("texts.yaml");
    let json = bench.text("flow.yaml");
    bench.case("typed.small", "serde-saphyr", || typed(&small).len() as i64);
    bench.case("typed.records", "serde-saphyr", || typed(&large).len() as i64);
    bench.case("value.records", "saphyr", || values(&large));
    bench.case("value.texts", "saphyr", || values(&long));
    bench.case("value.flow", "saphyr", || values(&json));
    let all = typed(&large);
    // Reading it back is in both, so that what is printed is known to be right.
    bench.case("print.records", "serde-saphyr", || {
        typed(&serde_saphyr::to_string(&all).expect("it prints")).len() as i64
    });
    bench.print();
}

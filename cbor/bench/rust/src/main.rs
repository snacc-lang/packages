//! The work of `../../main.sn`.

use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Serialize, Deserialize)]
struct Record {
    id: i64,
    name: String,
    active: bool,
    score: f64,
    tags: Vec<String>,
    #[serde(with = "serde_bytes")]
    blob: Vec<u8>,
    seen: Option<i64>,
}

fn printed<T: Serialize>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out).expect("it prints");
    out
}

fn parsed<T: DeserializeOwned>(src: &[u8]) -> T {
    ciborium::from_reader(src).expect("it is CBOR")
}

fn values(src: &[u8]) -> i64 {
    let value: ciborium::Value = parsed(src);
    value.as_array().map_or(0, Vec::len) as i64
}

fn main() {
    let mut bench = peer::Bench::from_args();
    let small = bench.bytes("small.bin");
    let large = bench.bytes("records.bin");
    let ints = bench.bytes("ints.bin");
    let blob = bench.bytes("blob.bin");
    let few: Vec<Record> = parsed(&small);
    let many: Vec<Record> = parsed(&large);
    let numbers: Vec<i64> = parsed(&ints);
    let octets = serde_bytes::ByteBuf::from(parsed::<serde_bytes::ByteBuf>(&blob).into_vec());
    bench.case("print.small", "ciborium", || printed(&few).len() as i64);
    bench.case("print.records", "ciborium", || printed(&many).len() as i64);
    bench.case("print.ints", "ciborium", || printed(&numbers).len() as i64);
    bench.case("print.blob", "ciborium", || printed(&octets).len() as i64);
    bench.case("parse.small", "ciborium", || parsed::<Vec<Record>>(&small).len() as i64);
    bench.case("parse.records", "ciborium", || parsed::<Vec<Record>>(&large).len() as i64);
    bench.case("parse.ints", "ciborium", || parsed::<Vec<i64>>(&ints).len() as i64);
    bench.case("parse.blob", "ciborium", || parsed::<serde_bytes::ByteBuf>(&blob).len() as i64);
    bench.case("value.records", "ciborium", || values(&large));
    bench.case("value.ints", "ciborium", || values(&ints));
    bench.print();
}

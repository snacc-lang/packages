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
    rmp_serde::to_vec_named(value).expect("it prints")
}

fn parsed<T: DeserializeOwned>(src: &[u8]) -> T {
    rmp_serde::from_slice(src).expect("it is MessagePack")
}

fn values(mut src: &[u8]) -> i64 {
    let value = rmpv::decode::read_value(&mut src).expect("it is MessagePack");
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
    bench.case("print.small", "rmp-serde", || printed(&few).len() as i64);
    bench.case("print.records", "rmp-serde", || printed(&many).len() as i64);
    bench.case("print.ints", "rmp-serde", || printed(&numbers).len() as i64);
    bench.case("print.blob", "rmp-serde", || printed(&octets).len() as i64);
    bench.case("parse.small", "rmp-serde", || parsed::<Vec<Record>>(&small).len() as i64);
    bench.case("parse.records", "rmp-serde", || parsed::<Vec<Record>>(&large).len() as i64);
    bench.case("parse.ints", "rmp-serde", || parsed::<Vec<i64>>(&ints).len() as i64);
    bench.case("parse.blob", "rmp-serde", || parsed::<serde_bytes::ByteBuf>(&blob).len() as i64);
    bench.case("value.records", "rmpv", || values(&large));
    bench.case("value.ints", "rmpv", || values(&ints));
    bench.print();
}

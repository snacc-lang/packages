//! The work of `../../main.sn`.

use quick_xml::NsReader;
use quick_xml::XmlVersion;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::hint::black_box;

#[derive(Serialize, Deserialize)]
#[serde(rename = "feed")]
struct Feed {
    entry: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    #[serde(rename = "@id")]
    id: i64,
    title: String,
    link: String,
    summary: String,
    score: f64,
}

/// With namespaces resolved, names checked and attributes read, as the library does.
fn events(src: &str) -> i64 {
    let mut reader = NsReader::from_str(src);
    let mut count = 0;
    loop {
        match reader.read_resolved_event().expect("it is XML") {
            (space, Event::Start(tag) | Event::Empty(tag)) => {
                black_box(space);
                for attr in tag.attributes() {
                    let attr = attr.expect("an attribute");
                    black_box(reader.resolver().resolve_attribute(attr.key));
                    black_box(attr.normalized_value(XmlVersion::Implicit1_0).expect("a value"));
                }
                count += 1;
            }
            (_, Event::Text(text)) => {
                black_box(text.xml10_content());
            }
            (_, Event::Eof) => return count,
            _ => {}
        }
    }
}

fn tree(src: &str) -> i64 {
    let doc = roxmltree::Document::parse(src).expect("it is XML");
    doc.root_element().children().filter(roxmltree::Node::is_element).count() as i64
}

fn records(src: &str) -> Feed {
    quick_xml::de::from_str(src).expect("it is XML")
}

fn main() {
    let mut bench = peer::Bench::from_args();
    let small = bench.text("small.xml");
    let large = bench.text("feed.xml");
    let marks = bench.text("dense.xml");
    bench.case("events.small", "quick-xml", || events(&small));
    bench.case("events.feed", "quick-xml", || events(&large));
    bench.case("events.dense", "quick-xml", || events(&marks));
    bench.case("tree.feed", "roxmltree", || tree(&large));
    bench.case("tree.dense", "roxmltree", || tree(&marks));
    bench.case("records.small", "quick-xml", || records(&small).entry.len() as i64);
    bench.case("records.feed", "quick-xml", || records(&large).entry.len() as i64);
    let all = records(&large);
    bench.case("print.records", "quick-xml", || {
        (quick_xml::se::to_string(&all).expect("it prints").len() / 1000) as i64
    });
    bench.print();
}

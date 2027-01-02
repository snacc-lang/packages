//! The work of `../../main.sn`.

use mail_builder::MessageBuilder;
use mail_parser::{MessageParser, MimeHeaders};
use std::hint::black_box;

fn parse(bytes: &[u8]) -> i64 {
    let got = MessageParser::default().parse(bytes).expect("a message");
    let files: usize = got.attachments().count();
    for one in got.attachments() {
        black_box((one.attachment_name(), one.contents().len()));
    }
    (files + got.subject().unwrap_or_default().len()) as i64
}

fn made(size: usize) -> Vec<u8> {
    let body: Vec<u8> = (0..size).map(|i| (i * 31 + i / 251) as u8).collect();
    MessageBuilder::new()
        .from(("Ann Müller", "ann@example.org"))
        .to(vec![("Bob", "bob@example.com"), ("", "eve@example.com")])
        .subject("Grüße from the quarterly report, with a subject long enough to be folded")
        .text_body("A line of the text, with an umlaut: ü.\r\n".repeat(40))
        .html_body("<p>A line of the page, with an umlaut: ü.</p>\r\n".repeat(40))
        .attachment("application/octet-stream", "report.bin", body)
        .write_to_vec()
        .expect("a message")
}

fn main() {
    let mut bench = peer::Bench::from_args();
    let small = bench.bytes("small.eml");
    let large = bench.bytes("large.eml");
    let many = bench.bytes("headers.eml");
    bench.case("parse.small", "mail-parser", || parse(&small));
    bench.case("parse.large", "mail-parser", || parse(&large));
    bench.case("parse.headers", "mail-parser", || parse(&many));
    bench.case("write.small", "mail-builder", || i64::from(made(1_000).len() > 1_000));
    bench.case("write.large", "mail-builder", || i64::from(made(1_000_000).len() > 1_000_000));
    bench.print();
}

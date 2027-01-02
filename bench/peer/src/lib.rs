//! `DIR OURS [ONLY [ROUNDS]]`: the inputs, what `../measure` printed, which cases, and for a profile
//! how often each runs without the clock.

use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

struct Ours {
    least: f64,
    answer: i64,
}

struct Row {
    case: String,
    peer: &'static str,
    least: f64,
    answer: i64,
}

pub struct Bench {
    dir: String,
    ours: HashMap<String, Ours>,
    only: String,
    rounds: u32,
    rows: Vec<Row>,
}

impl Bench {
    pub fn from_args() -> Self {
        let mut args = std::env::args().skip(1);
        let (Some(dir), Some(ours)) = (args.next(), args.next()) else {
            eprintln!("usage: peer DIR OURS [ONLY [ROUNDS]]");
            std::process::exit(2);
        };
        let ours = std::fs::read_to_string(ours).expect("what the program in snacc wrote");
        let ours = ours
            .lines()
            .map(|line| {
                let parts: Vec<&str> = line.split(' ').collect();
                let [name, least, _, answer] = parts[..] else { panic!("{line}") };
                let least = least.parse::<f64>().expect("a time") / 1000.0;
                let answer = answer.parse().expect("an answer");
                (name.to_owned(), Ours { least, answer })
            })
            .collect();
        let only = args.next().unwrap_or_default();
        let rounds = args.next().map_or(0, |text| text.parse().expect("a number of rounds"));
        Self { dir, ours, only, rounds, rows: Vec::new() }
    }

    pub fn bytes(&self, name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/{name}", self.dir)).expect("an input")
    }

    pub fn text(&self, name: &str) -> String {
        String::from_utf8(self.bytes(name)).expect("an input of text")
    }

    /// Measures `run`, done with the crate `peer`.
    pub fn case(&mut self, name: &str, peer: &'static str, mut run: impl FnMut() -> i64) {
        if !name.contains(&self.only) || !self.ours.contains_key(name) {
            return;
        }
        let answer = run();
        let mut timed = |rounds: u32| {
            let began = Instant::now();
            for _ in 0..rounds {
                black_box(run());
            }
            began.elapsed().as_nanos() as f64
        };
        if self.rounds > 0 {
            timed(self.rounds);
            return;
        }
        let mut rounds = 1;
        let mut took = timed(rounds);
        while took < 200e3 {
            rounds *= 2;
            took = timed(rounds);
        }
        let samples = ((100e6 / took) as usize).clamp(7, 20_000);
        let least = (0..samples).map(|_| timed(rounds)).fold(f64::MAX, f64::min) / f64::from(rounds);
        self.rows.push(Row { case: name.to_owned(), peer, least, answer });
    }

    /// One line of a Markdown table for each case and peer.
    pub fn print(self) {
        if self.rows.is_empty() {
            return;
        }
        println!("| Case | snacc, us | other, us | which | times |\n|---|---|---|---|---|");
        for row in self.rows {
            let ours = &self.ours[&row.case];
            let differs = if ours.answer == row.answer {
                String::new()
            } else {
                format!(" ({} and {})", ours.answer, row.answer)
            };
            println!(
                "| {}{differs} | {:.2} | {:.2} | {} | {:.2} |",
                row.case,
                ours.least / 1000.0,
                row.least / 1000.0,
                row.peer,
                ours.least / row.least
            );
        }
    }
}

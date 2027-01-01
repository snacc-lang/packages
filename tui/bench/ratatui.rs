// The same frames as `main.sn`.
use ratatui::style::{Color, Style};
use std::io::{self, Write};
use std::time::Instant;

const WARM: usize = 10;
const COUNTED: usize = 300;

fn mark(name: &str) -> io::Result<()> {
    let mut out = io::stdout();
    write!(out, "\x1b]0;{name}\x07")?;
    out.flush()
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let mut said = String::new();
    for (what, whole) in [("full", true), ("cell", false)] {
        let (mut drawn, mut shown) = (Vec::new(), Vec::new());
        for turn in 0..WARM + COUNTED {
            if turn == WARM {
                mark("from")?;
            }
            let began = Instant::now();
            let mut middle = began;
            terminal.draw(|frame| {
                let area = frame.area();
                let buffer = frame.buffer_mut();
                let shift = if whole { turn } else { 0 };
                for y in 0..area.height {
                    let line: String = (0..area.width as usize)
                        .map(|x| (b'a' + ((x + y as usize + shift) % 26) as u8) as char)
                        .collect();
                    let color = Color::Indexed(1 + (y % 6) as u8);
                    buffer.set_string(0, y, line, Style::new().fg(color));
                }
                if !whole {
                    let sign = if turn % 2 == 0 { "X" } else { "Y" };
                    buffer.set_string(100, 30, sign, Style::new());
                }
                middle = Instant::now();
            })?;
            let ended = Instant::now();
            if turn >= WARM {
                drawn.push(middle - began);
                shown.push(ended - middle);
            }
        }
        drawn.sort();
        shown.sort();
        let (draw, show) = (drawn[COUNTED / 2].as_micros(), shown[COUNTED / 2].as_micros());
        said += &format!("times {what} draw {draw} us show {show} us\n");
        mark(what)?;
    }
    ratatui::restore();
    print!("{said}");
    Ok(())
}

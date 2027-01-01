# tui

Terminal interfaces for snacc: lists, inputs and live views.

```sh
snacc package add https://github.com/snacc-lang/packages --dir tui
```

```
use std.io
use std.terminal
use tui

main := (sys: System) -> Result((), io.Error) {
    mut screen := tui.open(&sys.stdin, &sys.stdout, &sys.env, &sys.clock)?
    mut name := tui.Field()
    while {
        mut frame := screen.frame()
        inside := tui.Block("who are you?").draw(&mut frame, &frame.area().middle(40, 3))
        name.draw(&mut frame, &inside, placeholder = "your name")
        screen.show!(frame)?
        Some(event) := screen.next!()? else => continue
        Typed(press) := event else => continue
        press.key is {
            terminal.Enter | terminal.Escape => return Ok(())
            _ => { _ = name.press!(&press) }
        }
    }
}
```

Each round draws the whole picture into a frame, shows it, and waits for one event. Only the cells that changed are written. There is no callback and no hidden state: what a widget has to keep, your program keeps. The terminal is as before when `screen` is gone, also after a panic or a signal.

Larger programs: [a todo list](examples/todo/main.sn), [a file browser](examples/files/main.sn) and [a log viewer](examples/log/main.sn) with search.

## The screen

| | |
|---|---|
| `tui.open(&input, &output, &env, &clock, mouse = False)` | `Result(Screen, io.Error)`, which takes the whole screen. `io.Unsupported` without a terminal |
| `frame()` | an empty `Frame` as large as the screen |
| `show!(frame)` | puts it on the screen |
| `next!(timeout = None)` | `Result(Option(Event), io.Error)`, `None` after that many nanoseconds |
| `every!(period)`, `after!(wait)`, `cancel!(id)` | timers, by the number that the first two give |
| `redraw!()` | writes all of the next frame, after something else wrote to the terminal |

An `Event` is `Typed(press)`, a key or a paste as `std.terminal` has them, `Mouse(pointer)`, `Resized(width, height)` or `Timer(id)`. `Pointer`, `Button` and `Act` are those of `std.terminal`, and so is what ends the terminal. Ctrl-C is a key, so a program says itself how it ends.

## Drawing

| | |
|---|---|
| `frame.write!(x, y, text, style, most)` | a line from a place on, cut at the edge; gives its cells |
| `frame.fill!(&area, style, sign)`, `frame.paint!(&area, &style)` | a character everywhere, or a style over what is there |
| `frame.cursor` | `Option((x, y))`, where the cursor is shown |
| `area.rows(&sizes, gap)`, `area.columns(&sizes, gap)` | the parts of a `Rect` |
| `area.inner(across, down)`, `area.middle(width, height)` | a margin, or the middle |
| `area.right()`, `area.bottom()` | the first column and row behind it |

For a popup, `fill!` an area from `middle` and draw into that: what is drawn last is on top.

A size is `Fixed(cells)`, `Percent(of_a_hundred)`, `Fill(weight)` or `Least(cells)`. Cells that are asked for come first, in order. What is left is shared by weight, and a `Least` has a weight of 1.

A `Style` has `fg`, `bg`, `bold`, `dim`, `italic`, `underline` and `reverse`. A color is `tui.red` and its like, `tui.named(ansi.Red)`, `.Index(n)` of 256 or `.Rgb(r, g, b)`. A terminal with fewer colors gets the nearest one, and with `NO_COLOR` none, while bold and reverse stay.

## Widgets

| | Is drawn by |
|---|---|
| `Block(title, border, style, heading, pad)` | `draw(&mut frame, &area)`, which gives the room inside |
| `Text(text, style, align, wrap, top)` | `draw`, which gives the number of lines, or `scroll(&mut frame, &area, &mut scroll)` |
| `spans(&mut frame, &area, row, &pieces)` | itself: pieces of several styles in one line |
| `Menu(items, chosen, empty)` | `draw(&mut frame, &area, &mut selection)` |
| `Table(columns, rows, chosen, heading, empty)` | the same. A `Column` has `name`, `size`, `side`, `cut` |
| `Field(text, at)` | `draw(&mut frame, &area, style, placeholder, focused)`, after `press!(&press)` |
| `Gauge(part, whole, label, style, rest)` | `draw(&mut frame, &area)` |
| `Keys([(key, what it does)], key, style)` | `draw(&mut frame, &area)`, and leaves out those without room |
| `scrollbar(&mut frame, &area, top, total, style)` | itself, in the last column |

A `Selection` is the row that is selected and how far a list is scrolled. `press!(&press, len)` moves it by the arrows, and `click!(&pointer, len)` by the mouse, on the rows that were drawn last.

A `Scroll` is the same without a selected row, for a text: `press!(&press, len)`, and `wheel!(&pointer, len)` for the mouse. Who draws rows of their own, such as the few that are seen of a million, calls `scroll.reveal!(len, &area)` first and then draws from `scroll.top` on. `scroll.is_end(len)` says whether the last row is seen. A `Menu`, a `Table` and a `Text` go through all that they are given for each picture.

## Text

What stands in one cell is a character with its marks: `é` written in two parts, an emoji with a shade of skin, a joined emoji or a flag. Chinese, Japanese, Korean and most pictures take two cells, as `tui.width(text)` says. Control characters come as `�`. What only steers the layout, such as the marks that turn the direction of a text and blanks of no width, is left out. So a file name can be written as it is. Where terminals may differ in width, the cursor is placed anew and the rest of the row is written again, so it stands right. A terminal that turns Arabic and Hebrew around by itself still does that with the row.

## Tests

A `Frame` needs no terminal, and `str()` is the text on it. An event is a value that a test makes.

```test
use std.terminal
use tui

Counter := (count: int = 0) {
    update! := (&mut self, event: &tui.Event) {
        if event is Typed(press) and press.key == terminal.Up { self.count += 1 }
    }
    view := (&self, frame: &mut tui.Frame) {
        inside := tui.Block("count").draw(frame, &frame.area())
        _ = tui.Text("{self.count}", align = .End).draw(frame, &inside)
    }
}

test "up counts" {
    mut counter := Counter()
    counter.update!(&.Typed(tui.Press(terminal.Up)))
    mut frame := tui.Frame.new(11, 3)
    counter.view(&mut frame)
    frame.str() == "╭ count ──╮\n│       1 │\n╰─────────╯"
}
```

Every other name:

```test
use std.ansi
use std.layout
use std.terminal
use tui

test "tui" {
    mut frame := tui.Frame.new(30, 6, ascii = True)
    parts := frame.area().rows(&[.Fixed(1), .Fill(1), .Fixed(1)])
    tui.spans(&mut frame, &parts[0], 0, &[tui.Span("a "), tui.Span("b", tui.Style(bold = True))])
    mut at := tui.Selection()
    columns := [tui.Column("name"), tui.Column("size", .Fixed(4), layout.Right, layout.Whole)]
    tui.Table(columns, [[tui.Span("x"), tui.Span("1")]]).draw(&mut frame, &parts[1], &mut at)
    tui.Gauge(1, 1).draw(&mut frame, &parts[2])
    tui.scrollbar(&mut frame, &parts[1], at.top, 100)
    frame.cell(2, 0).style.bold
    tui.Menu([tui.Span("y", tui.Style(fg = tui.named(ansi.Cyan), bg = tui.black))]).draw(
        &mut frame
        &tui.Rect(0, 5, 3, 1)
        &mut at
    )
    at.click!(&tui.Pointer(0, 5, .Click(.Primary)), 1)
    frame.fill!(&tui.Rect(0, 0, 30, 1), tui.Style(bg = .Rgb(0, 0, 0)), "-")
    frame.paint!(&frame.area(), &tui.Style(underline = True))
    frame.str().view(0, 5) == "-----"
    mut scroll := tui.Scroll()
    tui.Text("a\nb\nc").scroll(&mut frame, &tui.Rect(0, 0, 9, 2), &mut scroll) == 3
    tui.Keys([("q", "quit")]).draw(&mut frame, &parts[2])
    tui.width("語") == 2
}
```

## Speed

At 200 by 60 on an aarch64 machine, a frame where every cell changes is filled in 41 µs and shown in 170 µs or less. [ratatui](https://ratatui.rs) 0.30 takes 93 and 305 there. With one changed cell it is 37 and 17 µs against 92 and 82. `sh bench/run.sh` measures yours.

## On each system

A new size of the window comes as soon as the system says it, on all three. `snacc test` runs the tests, `snacc run tests` those that need a terminal. Only `std`, no `raw`.

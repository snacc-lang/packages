# tui

Terminal interfaces for snacc: lists, trees, tables, text, charts and a command line that explains itself.

```text
╭ ./src ─────────────╮╭ main.sn ─────────────────╮
│  main.sn     14 B  ││ main := () { }           │
│                    ││                          │
╰────────────────────╯╰──────────────────────────╯
 ↵ open   ⌫ back   q quit
```

`snacc package add https://github.com/snacc-lang/packages --dir tui` adds it.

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
        screen.show(frame)?
        Some(event) := screen.next()? else => continue
        Typed(press) := event else => continue
        press.key is {
            terminal.Enter | terminal.Escape => return Ok(())
            _ => { _ = name.press(&press) }
        }
    }
}
```

Each round draws the whole picture into a frame, shows it, and waits for one event. Only the cells that changed are written. There is no callback and no hidden state: what a widget has to keep, your program keeps. The terminal is as before when `screen` is gone, also after a panic or a signal.

Larger programs: [a todo list](examples/todo/main.sn), [a file browser](examples/files/main.sn) and [a log viewer](examples/log/main.sn) with search.

## The screen

| | |
|---|---|
| `tui.open(&input, &output, &env, &clock, view, theme)` | `Result(Screen, io.Error)`, and `io.Unsupported` without a terminal |
| `frame()`, `show(frame)` | an empty `Frame` as large as there is room, and what puts it on the screen |
| `next(timeout = None)` | `Result(Option(Event), io.Error)`. `None` after that many nanoseconds, or when something in the picture moves: then draw again |
| `every(period)`, `after(wait)`, `cancel(id)` | timers, by the number that the first two give |
| `clip(text)` | puts a text into the clipboard, where the terminal allows it |
| `redraw()` | writes all of the next frame, after something else wrote to the terminal |

A `view` is `.Whole(mouse = False)`, or `.Below(rows)` for a program of some rows under the prompt, which stay there at its end. `print(line)` puts a line above those, such as what is done by now.

An `Event` is `Typed(press)`, a key or a paste as `std.terminal` has them, `Mouse(pointer)`, `Resized(width, height)` or `Timer(id)`. Ctrl-C is a key, so a program says itself how it ends.

## Colors

`open` asks the terminal for its colors and makes a `Theme` of them, which fits a dark and a light one. It is `frame.theme`, and all widgets draw with it: `strong`, `muted`, `faint`, `accent`, `chosen`, `idle`, `raised`, `good`, `warning`, `wrong`, `found`, `code`, `block`, and `series(i)`. Your own is `tui.Theme(accent = ..)` or `tui.Theme.from(&tui.Colors(back, text, ..))`, given to `open`. With `NO_COLOR` bold, underline and reverse do the work, and without UTF-8 all signs are ASCII.

A `Style` has `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `strike` and `reverse`. A color is `tui.red` and its like, `.Index(n)` of 256 or `.Rgb(r, g, b)`. A terminal with fewer colors gets the nearest one.

## Drawing

| | |
|---|---|
| `frame.write(x, y, text, style, most)` | a line from a place on, cut at the edge; gives its cells |
| `frame.fill(&area, style, sign)`, `frame.paint(&area, &style)` | a character everywhere, or a style over what is there |
| `frame.link(&area, url)`, `frame.cursor` | a link, and where the cursor is shown |
| `frame.paste(&other, &area, top)` | a part of a higher frame, to scroll anything |
| `frame.again(wait)`, `frame.now` | asks for another picture, and its time: what moves is drawn with these two |
| `area.rows(&sizes, gap)`, `area.columns(&sizes, gap)` | the parts of a `Rect` |
| `area.inner(across, down)`, `area.middle(width, height)`, `area.row(i)` | a margin, the middle, one row |
| `area.beside(&anchor, width, height)` | where a popup next to something has room |

A size is `Fixed(cells)`, `Percent(of_a_hundred)`, `Fill(weight)` or `Least(cells)`. What is asked for comes first, in order, and the rest is shared by weight. What is drawn last is on top, so a popup is `tui.Block(raised = True)` after all others.

## Widgets

What changes by keys is a value that your program keeps: it has `press(&press)` and `click(&pointer)`, which say whether that was for them, and lists take their length too.

| | |
|---|---|
| `Block(title, note, border, focused, raised, pad)` | a frame around something; `draw` gives the room inside |
| `Line([Span(text, style, link)], end)`, `Text(text, ..)` | pieces of several styles, and a text that is wrapped |
| `Menu(empty, focused)`, `Table(columns, order, empty, focused)` | `draw(&mut frame, &area, &mut selection, len, (i) { .. })` asks for each row that is seen |
| `Selection`, `Scroll` | the row that is selected, and how far a text is scrolled |
| `Tree.new()`, `Tabs.new()` | `draw(.., (key) { .. })` asks for the `Node`s below one that is open |
| `Field()`, `Editor.new(text)` | a line, also a `secret` one, and a text with selection, undo, wrapping, numbers and marks for a language |
| `Picker.new()` | a field that searches a list as one types, `fits(&wanted, &text)` being how |
| `Page.new(text)`, `Markdown.new(text)` | long texts that are broken into rows once |
| `Gauge(part, whole, label)`, `Spinner(label)`, `Toasts.new()` | what takes time, and what was done |
| `Chart(series, low, high, from, to)`, `Spark(values)` | numbers over time |
| `Canvas.new(&area)`, `pixels(&mut frame, &area, (x, y) { .. })` | lines of dots, and pictures in halves of cells |
| `Commands([Command(act, name, keys, group, on, quiet)])` | `find(&press)` gives the act, `draw` the line of keys that work now and `help` a page of all |
| `Focus.new(part)` | `lay(places)` says who can have the keys; Tab and a click move it |

None of them uses anything that your own could not.

## Text

What stands in one cell is a character with its marks: `é` written in two parts, a joined emoji or a flag. Chinese, Japanese, Korean and most pictures take two cells, as `tui.width(text)` says. Control characters come as `�`, and marks that turn the direction of a text are left out, so a file name can be written as it is.

## Tests

A `Trial` runs a program without a terminal. What it needs are `update`, which says whether it goes on, and `view`.

```test
use std.terminal
use tui

Counter := (count: int = 0) {
    update := (&mut self, event: &tui.Event) -> bool {
        event is {
            Typed(press) => { if press.key == terminal.Up { self.count += 1 } }
            Mouse(pointer) => { if pointer.act is Click(_) { self.count = 0 } }
            _ => ()
        }
        True
    }
    view := (&mut self, frame: &mut tui.Frame) {
        inside := tui.Block("count").draw(frame, &frame.area())
        _ = tui.Text("{self.count}", align = .End).draw(frame, &inside)
    }
}

test "up counts" {
    mut trial := tui.Trial(Counter(), 11, 3)
    trial.key(terminal.Up)
    trial.shows() == "╭ count ──╮\n│       1 │\n╰─────────╯"
    trial.click("count")
    trial.program.count == 0
}
```

## Speed and systems

At 200 by 60 on a busy x86-64 machine, a frame where every cell changes is filled in 48 µs and shown in 361 µs. [ratatui](https://ratatui.rs) 0.30 takes 162 and 520 there. With one changed cell it is 47 and 22 µs against 158 and 117. `sh bench/run.sh` measures yours.

It runs on Linux, macOS and Windows. `snacc test` runs the tests, `snacc run tests` those that need a terminal. Only `std`, no `raw`.

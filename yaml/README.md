# yaml

YAML 1.2.2 for snacc, to and from any type.

```sh
snacc package add https://github.com/snacc-lang/packages --dir yaml
```

```
use yaml

Server := (host: str, port: u16 = 80, paths: List(str) = [])

again := (text: &str) -> Result(str) {
    servers: List(Server) = yaml.parse(text)?
    Ok(yaml.print(&servers)?)
}
```

| | |
|---|---|
| `parse(&text, depth = 128, aliases = 100_000, merge = False)` | `Result(T, yaml.Error)`, one document, where `T` is what is expected |
| `parse_all(&text, ...)` | `Result(List(T), yaml.Error)`, every document |
| `print(&value, depth = 128)` | `Result(str, yaml.PrintError)` |
| `print_all(&values, depth = 128)` | the same, with `---` between them |
| `set(&text, path, &value, document = 0)` | `Result(str, yaml.Error)`, the text with one value changed |
| `insert(&text, path, &value, document = 0)` | the text with one key or item more |
| `remove(&text, path, document = 0)` | the text with one key or item less |
| `value(&of)`, `from(&value)` | any value as a `yaml.Value`, and back |
| `events(&text, depth = 128)` | what the text holds node by node, as the test suite writes it |

## What is wrong, and where

```text
2:3: [0]: unknown member titel, did you mean title?
  2 |   titel: a
    |   ^
```

An `Error` has `line`, `column`, counted in characters, `path`, `problem`, and the line itself, cut around the place and without anything that a terminal would obey.

## Types

- A record is a mapping with the names of its fields, a variant is its name or a mapping of one. `@json.Key`, `@json.Ignored` and `@json.Omitted` count here too, and are `@yaml.Key` and so on.
- A map has `str`, `int` or `yaml.Value` keys.
- A `date.Date` is its text, and so is a type marked with `@record.Text`, such as `uuid.Uuid`.
- `yaml.Value` holds any document: `Null`, `Bool`, `Number` as it was written, `String`, `Array`, `Object` with keys of any kind, and `Tagged`.
- Nothing converts: `port: "80"` is no number and `version: 1.10` is no string. The message says to add or drop the quotes.

## YAML 1.1

A plain scalar is read by the core schema of 1.2: `null`, `true`, `false`, numbers with `0x` and `0o`, `.inf` and `.nan`. All else is a string, so `no`, `on`, `1:30`, `1_000` and `2026-01-02` are strings, and `017` is seventeen.

- There is no switch back. A `bool` that finds `yes` says: ``expected true or false, found `yes`, a string since YAML 1.2: write true``.
- What `print` writes, a reader of 1.1 reads the same: strings such as `"no"`, `"1:30"` or `"2026-01-02"` are quoted, and floats are written `1.0e+23`.
- `<<` is a key like any other. `merge = True` merges the mappings it names; a key of the mapping itself wins, then an earlier one.

## What is refused

- Two keys that are the same: `1`, `0x1` and `!!int 1` are, as are `a` and `!!str a`; `1` and `"1"` are not. Earlier versions took some of these.
- Nesting deeper than `depth`.
- More than `aliases` nodes reached through aliases, which stops a text that names billions of nodes in a few lines. A text of a scalar counts as one more node for each KiB. The fields of a variant behind an alias count too.
- An alias inside of what it names, since no value of a type holds itself.
- A tag that the core schema does not have, when a type is read. `yaml.Value` keeps it as `Tagged`. Nothing drops a tag without saying so.
- Comments are read and not kept, except by `set`, `insert` and `remove`.

## Writing

Blocks with two spaces, lists indented below their key, fields in the order of the type and maps in the order of their keys. Text is plain where that is safe and quoted where it would be read as something else, and text of several lines is a `|` block.

## Changing a file

`set`, `insert` and `remove` change what a JSON pointer such as `/jobs/test/steps/0` leads to. Comments, quotes and layout stay, and so does every line that the change is not about.

```test
use yaml

test "a step more in a workflow, and a key less" {
    file := "jobs:\n  test:\n    timeout: 10  # minutes\n    steps:\n      - run: make\n"
    more := yaml.insert(&file, "/jobs/test/steps/-", &(run = "make check"))?
    more == "{file}      - run: make check\n"
    yaml.remove(&more, "/jobs/test/timeout")
        == Ok("jobs:\n  test:\n    steps:\n      - run: make\n      - run: make check\n")
}
```

- `insert` adds a key behind the others and refuses one that is there. In a list it puts the item in front of the number that the path ends in, and `-` is behind the last.
- What `insert` writes is laid out as the file is: in blocks, lists under their keys or not, or between brackets inside of brackets.
- `remove` takes the lines of the entry, with the comments on them and inside. Comments above it stay. A collection that loses its last member becomes `[]` or `{}`.
- `set` writes a collection between brackets. It refuses to replace one with comments inside or a tag of your own.
- All three refuse to change what would show in other places too, as a value with an anchor does. The text they return has been read again and differs from the old one by the change alone.

## How it was checked

- All 402 cases of the [official test suite](tests/suite/README.md): what is to be refused is, and what is to be read gives the same events, and the same value as the JSON of the case. Two of them, `2JQS` and `X38W`, say a key twice: `events` gives them as the suite does, and `parse` refuses them.
- 3000 random values written by this package are read back the same by it, by PyYAML, by Go's `yaml.v3` and by Rust's `saphyr`.
- Of 20 000 random documents, none is read differently from what all three of those agree on.

Where readers differ, this one follows the specification: a `:` without brackets around needs a blank behind it, and every line of a quoted string or of brackets stands deeper than the block around it. One thing is not as the specification counts: at the top of a document the number in `|2` counts from the start of the line, as all three do it.

## Every name

```test
use yaml

// `yaml.Unknown` and `yaml.Absent` are what these two make.
@yaml.Ignored
Loose := (id: int)
@yaml.Omitted
Sparse := (@yaml.Key("n") name: Option(str))

test "yaml" {
    got: Result(Loose, yaml.Error) = yaml.parse("id: 7\nmore: x\n")
    got == Ok(Loose(7))
    yaml.print(&Sparse(None)) == Ok("\{\}\n")
    all: Result(List(Loose), yaml.Error) = yaml.parse_all("id: 1\n---\nid: 2\n")
    all == Ok([Loose(1), Loose(2)])
    yaml.print_all(&[1, 2]) == Ok("1\n---\n2\n")
    item: yaml.Value = yaml.parse("a: [1, !x y]")?
    item.get("a").map((a) { a.at(0) is Some(Number("1")) }) == Some(True)
    item.pointer("/a/1") is Some(Tagged("!x", _))
    yaml.value(&[True])? == yaml.Value.Array([yaml.Value.Bool(True)])
    back: Result(List(bool), yaml.Error) = yaml.from(&yaml.value(&[True])?)
    back == Ok([True])
    yaml.set("a: 1  # one\nb: 2\n", "/a", &10) == Ok("a: 10  # one\nb: 2\n")
    yaml.events("a") == Ok("+STR\n+DOC\n=VAL :a\n-DOC\n-STR\n")
    wrong: Result(int, yaml.Error) = yaml.parse("x")
    wrong is Err(error) and error.line == 1 and error.problem is Std(_)
}
```

`snacc test` runs the tests, and those in `tests` run one file at a time. It uses nothing but `std`, and no `raw`.

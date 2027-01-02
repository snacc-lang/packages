# cbor

CBOR (RFC 8949) for snacc, to and from any type.

```sh
snacc package add https://github.com/snacc-lang/packages --dir cbor
```

```
use cbor

Task := (id: int, title: str, tags: List(str) = [])

again := (bytes: &List(u8)) -> Result(List(u8)) {
    tasks: List(Task) = cbor.parse(bytes)?
    Ok(cbor.print(&tasks)?)
}
```

| | |
|---|---|
| `parse(&bytes, depth = 128)` | `Result(T, cbor.Error)`, where `T` is what is expected |
| `print(&value)` | `Result(List(u8), cbor.Error)` |
| `first(&bytes, depth = 128)` | `Result(Option((T, int)), cbor.Error)`, the first item and its length, `None` when the bytes end inside of it. For bytes that you have |
| `reader(&stream, depth = 128, most = 16 MiB)` | `cbor.Reader`, whose `next` gives one item of a stream after the other, each as a `T` |
| `print_diag(&bytes, indent = 0)` | `Result(str, cbor.Error)`, the bytes as somebody can read them |
| `parse_diag(&text)` | `Result(List(u8), cbor.DiagError)`, and back |
| `is_deterministic(&bytes)` | whether they are one item as `print` writes it, |

An `Error` has `at`, the byte, `path`, the way through the value, and `problem`: `byte 12: [0].title: expected a text, found an integer`.

- A record is a map with the names of its fields, a variant is its name or a map of one. `@json.Key`, `@json.Ignored` and `@json.Omitted` count here too, and are `@cbor.Key` and so on as well.
- A `List(u8)` is a byte string, integers go up to `u64`, and a map can have `int` keys as well as `str`.
- Input is not trusted: a length that the bytes cannot hold is refused before room is made for it, nothing stands deeper than `depth`, and a key that comes twice is an error.
- `print` is deterministic, RFC 8949, 4.2: the shortest form of each number and length, and the pairs of a map in the order of the bytes of their keys. For records that order is worked out while compiling. A bignum in a `Value` that has a shorter form is written in that one (earlier versions kept the bignum), so it reads back as an integer, and `is_deterministic` is false for the longer form. `parse` also takes what is not so, open lengths too.
- A `date.Date` is tag 0 and its text. A type marked with `@record.Text`, such as `uuid.Uuid`, is its text. Other tags are passed over when a type is read.
- `cbor.Value` holds any item, tags, `undefined` and simple values too, with `get(name)` and `at(place)`. Of a float that is no number it does not keep which one.
- What `@cbor.Ignored` leaves out is not looked at, so a key that comes twice in there is no error.
- For COSE, CTAP and others that sign what they send, ask `is_deterministic` before you believe a message: else there are many forms of one.

## To look at it

Diagnostic notation is CBOR as text (RFC 8949, 8), for a log or a test and not to send:

```test
use cbor

test "a message" {
    bytes := cbor.print(&(id = 7, key = [u8(1), 2]))?
    cbor.print_diag(&bytes) == Ok("\{\"id\": 7, \"key\": h'0102'\}")
    cbor.parse_diag("\{\"id\": 7, / what it opens / \"key\": h'01 02'\}") == Ok(bytes)
}
```

`print_diag` loses nothing. Where an item was longer than it had to be it says so: `1_0` is a 1 in two bytes, `[_ 1, 2]` a list of open length, `(_ "a", "b")` a text in two pieces and `float'7e01'` a float by its bits. `parse_diag` takes those and what people write by hand: comments in `/ /` and behind `#`, `0x10`, `0b1`, `'text'`, `b64''`, `b32''`, `h32''` and `<<1, 2>>` for the bytes of other items. It makes wrong CBOR too, such as a key that comes twice, to try a parser with.

A [draft](https://datatracker.ietf.org/doc/draft-ietf-cbor-edn-literals/) is about to change the notation. What is only in there is not here yet: `dt''`, `ip''`, raw strings, floats in base 16, and lists without commas.

Use `first` when the bytes are all there or come in a few pieces. It begins at the first byte each time, so an item of many values that arrives in small pieces costs far more than its size. For bytes that come in pieces use `feed`: `add` each piece, take items by `next` until it gives `None`, and ask `end` when no more will come. `reader` does the same for an `io.Reader`, and keeps its place and looks at each byte once: use it for a socket or a file, with `most` as the bound on one item.

Every name, in one test:

```test
use cbor
use std.encoding.json
use std.testing

// `cbor.Unknown` and `cbor.Absent` are what these two make.
@cbor.Ignored
Loose := (id: int)
@cbor.Omitted
Sparse := (@cbor.Key("n") name: Option(str))

test "cbor" {
    bytes := cbor.print(&(id = 7, more = "x"))?
    got: Result(Loose, cbor.Error) = cbor.parse(&bytes)
    got == Ok(Loose(7))
    cbor.print(&Sparse(None)) == Ok([0xA0])
    item: cbor.Value = cbor.parse(&bytes)?
    item.get("more") is Some(Text(text)) and text == "x"
    list: cbor.Value = cbor.parse(&cbor.print(&[1, 2])?)?
    list.at(1) is Some(Int(2))
    one: Result(Option((Loose, int)), cbor.Error) = cbor.first(&bytes)
    one == Ok(Some((Loose(7), bytes.len())))
    source := testing.input(str.from(&bytes), chunk = 2)
    mut items: cbor.Reader(Loose, testing.Input) = cbor.reader(&source)
    items.next() == Some(Ok(Loose(7))) and items.next() == None
    wrong: Result(int, cbor.Error) = cbor.parse(&bytes)
    wrong is Err(error) and error.at == 0
    cbor.is_deterministic(&bytes)
    note := cbor.print_diag(&bytes, indent = 2)?
    cbor.parse_diag(&note) == Ok(bytes)
    bad: Result(List(u8), cbor.DiagError) = cbor.parse_diag("[1 2]")
    bad is Err(error) and error.column == 4
}
```

`snacc test` runs the tests, and `snacc test tests/samples.sn` has the samples of RFC 8949. It uses nothing but `std`, and no `raw`.

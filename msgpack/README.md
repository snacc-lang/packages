# msgpack

MessagePack for snacc, to and from any type.

```sh
snacc package add https://github.com/snacc-lang/packages --dir msgpack
```

```
use msgpack

Task := (id: int, title: str, tags: List(str) = [])

again := (bytes: &List(u8)) -> Result(List(u8)) {
    tasks: List(Task) = msgpack.parse(bytes)?
    Ok(msgpack.print(&tasks)?)
}
```

| | |
|---|---|
| `parse(&bytes, depth = 128)` | `Result(T, msgpack.Error)`, where `T` is what is expected |
| `print(&value)` | `Result(List(u8), msgpack.Error)` |
| `first(&bytes, depth = 128)` | `Result(Option((T, int)), msgpack.Error)`, the first item and its length, `None` when the bytes end inside of it. For bytes that you have |
| `reader(&stream, depth = 128, most = 16 MiB)` | `msgpack.Reader`, whose `next` gives one item of a stream after the other, each as a `T` |
| `timestamp(at)`, `value.timestamp()` | a time as other libraries write it, in nanoseconds since 1970 as `sys.clock.now()` gives them |

An `Error` has `at`, the byte, `path`, the way through the value, and `problem`: `byte 12: [0].title: expected a text, found an integer`.

- A record is a map with the names of its fields, a variant is its name or a map of one. `@json.Key`, `@json.Ignored` and `@json.Omitted` count here too, and are `@msgpack.Key` and so on as well.
- A `List(u8)` is a byte string, integers go up to `u64`, and a map can have `int` keys as well as `str`.
- Input is not trusted: a length that the bytes cannot hold is refused before room is made for it, nothing stands deeper than `depth`, and a key that comes twice is an error, whatever the key is. `print` does not write a `Value` that has one. Earlier versions took and wrote a key twice that was no text.
- `print` gives the shortest form of each number and length, and keeps the order of the fields.
- A `date.Date` is its text, and so is a type marked with `@record.Text`, such as `uuid.Uuid`. `msgpack.Value` holds any item, with `get(name)` and `at(place)`. An `Extension` in it is what other libraries write timestamps as.

Use `first` when the bytes are all there or come in a few pieces. It begins at the first byte each time, so an item of many values that arrives in small pieces costs far more than its size. For bytes that come in pieces use `feed`: `add` each piece, take items by `next` until it gives `None`, and ask `end` when no more will come. `reader` does the same for an `io.Reader`, and keeps its place and looks at each byte once: use it for a socket or a file, with `most` as the bound on one item.

Every name, in one test:

```test
use msgpack
use std.encoding.json
use std.testing

// `msgpack.Unknown` and `msgpack.Absent` are what these two make.
@msgpack.Ignored
Loose := (id: int)
@msgpack.Omitted
Sparse := (@msgpack.Key("n") name: Option(str))

test "msgpack" {
    bytes := msgpack.print(&(id = 7, more = "x"))?
    got: Result(Loose, msgpack.Error) = msgpack.parse(&bytes)
    got == Ok(Loose(7))
    msgpack.print(&Sparse(None)) == Ok([0x80])
    item: msgpack.Value = msgpack.parse(&bytes)?
    item.get("more") is Some(Text(text)) and text == "x"
    list: msgpack.Value = msgpack.parse(&msgpack.print(&[1, 2])?)?
    list.at(1) is Some(Int(2))
    one: Result(Option((Loose, int)), msgpack.Error) = msgpack.first(&bytes)
    one == Ok(Some((Loose(7), bytes.len())))
    source := testing.input(str.from(&bytes), chunk = 2)
    mut items: msgpack.Reader(Loose, testing.Input) = msgpack.reader(&source)
    items.next() == Some(Ok(Loose(7))) and items.next() == None
    wrong: Result(int, msgpack.Error) = msgpack.parse(&bytes)
    wrong is Err(error) and error.at == 0
    stamp := msgpack.timestamp(1_000_000_000)
    stamp.timestamp() == Some(1_000_000_000)
}
```

`snacc test` runs the tests. It uses nothing but `std`, and no `raw`.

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

An `Error` has `at`, the byte, `path`, the way through the value, and `problem`: `byte 12: [0].title: expected a text, found an integer`.

- A record is a map with the names of its fields, a variant is its name or a map of one. `@json.Key`, `@json.Ignored` and `@json.Omitted` count here too, and are `@cbor.Key` and so on as well.
- A `List(u8)` is a byte string, integers go up to `u64`, and a map can have `int` keys as well as `str`.
- Input is not trusted: a length that the bytes cannot hold is refused before room is made for it, nothing stands deeper than `depth`, and a key that comes twice is an error.
- `print` is deterministic, RFC 8949, 4.2: the shortest form of each number and length, and the pairs of a map in the order of the bytes of their keys. For records that order is worked out while compiling. `parse` also takes what is not so, open lengths too.
- A `date.Date` is tag 0 and its text. Other tags are passed over when a type is read. `cbor.Value` holds any item, tags too, with `get(name)` and `at(place)`.

`snacc test` runs the tests. It uses nothing but `std`, and no `raw`.

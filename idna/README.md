# idna

Host names in every script for snacc: `bücher.de` is `xn--bcher-kva.de`.

```sh
snacc package add https://github.com/snacc-lang/packages --dir idna
```

```
use idna
use std.net

connect := (sys: &System, name: str) -> Result(net.Stream) {
    Ok(sys.net.host(idna.ascii(&name)?, 443).connect()?)
}
```

| | |
|---|---|
| `idna.ascii(&name)` | `Result(str, idna.Error)`, the name as it goes over the wire |
| `idna.display(&name)` | the name as people read it |
| `idna.encode_label(&text)`, `idna.decode_label(&text)` | Punycode (RFC 3492) of one label, without `xn--` and without any rule for names |

Both take a name in either form, so you can give them what somebody typed. An `Error` has `label`, which counts from 1, and `problem`: `label 2 is empty`.

It is UTS 46 of Unicode 18.0.0, the version that `std.unicode` has:

- **Many ways to write a name become one.** Upper case, the wide letters and dots of East Asia, and letters in two parts (`u` and `¨`) are all the same name afterwards.
- `ß` stays `ß`, as in browsers. Under IDNA2003 it became `ss`. UTS 46 calls that transitional and has given it up, so it is not here.
- A name that runs from right to left has to follow RFC 5893, and a joiner that nobody can see is only right where it changes something.
- Of ASCII a name has letters, digits, `-` and `_`. A label has at most 63 bytes, and a name 253. One dot at the end stays.

## Looking a name up, or registering it

Without more it takes what browsers look up: `☃.net` and `r3---sn.example` are names. A registry wants less. `strict = True` is IDNA2008 and refuses symbols, `_`, a `-` at either end or as third and fourth, and signs such as `·` outside of the words that have them:

```
use idna

can_register := (name: str) -> bool { idna.ascii(&name, strict = True) is Ok(_) }
```

## Good to know

- **Names can look alike.** `аpple.com` with a Cyrillic `а` is a good name and another one. Nothing here looks at that. Where it counts, show the form of `ascii`.
- Compare two names in the form of `ascii`, and never as they were typed.
- It takes a name and nothing around it. Cut off the blanks that somebody typed, and take an address such as `https://bücher.de/a` apart first.
- It is for host names, and not for the part of a mail address in front of `@`.

Every name, in one test:

```test
use idna
use std.strings

test "idna" {
    idna.ascii("Bücher.de") == Ok("xn--bcher-kva.de")
    idna.display("xn--bcher-kva.de") == Ok("bücher.de")
    idna.encode_label("bücher") == Some("bcher-kva")
    idna.decode_label("bcher-kva") == Some("bücher")
    idna.ascii("a..b") == Err(idna.Error(Some(2), idna.Problem.Empty))
    idna.ascii("-a") is Ok(_)
    idna.ascii("-a", strict = True) is Err(why) and why.str().starts_with("label 1 begins")
}
```

`snacc test` holds it against `NormalizationTest.txt` of Unicode, and `snacc test tests/samples.sn` against `IdnaTestV2.txt`. It uses nothing but `std`, and no `raw`.

## To a newer Unicode

`idna/make` writes the files in `tables`, and says in its first lines which files it wants. Take the version that `std.unicode` has, and the two test files with it: a test compares them.

## License

[Boost Software License 1.0](LICENSE). The tables are made from files of Unicode, under the [Unicode License v3](https://www.unicode.org/license.txt).

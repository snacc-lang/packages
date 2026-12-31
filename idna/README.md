# idna

Host names in every script for snacc: `bücher.de` is `xn--bcher-kva.de`.

```sh
snacc package add https://github.com/snacc-lang/packages --dir idna
```

```
use idna

wire := (name: str) -> Result(str) { Ok(idna.ascii(&name)?) }
```

| | |
|---|---|
| `idna.ascii(&name)` | `Result(str, idna.Problem)`, the name as it goes over the wire |
| `idna.display(&name)` | the name as people read it |
| `idna.encode_label(&text)`, `decode_label(&text)` | Punycode (RFC 3492) of one label, without `xn--` and without any rule for names |

It is a part of UTS 46: case is folded, wide ASCII and the dots of East Asia are read, and a label holds letters, marks, digits, `-` and `_`.

**It does not normalize**: the text has to be in NFC, as what people type is. It has no table of the other mappings, checks neither direction nor joiners, and says nothing about names that look alike.

`snacc test` runs the tests. It uses nothing but `std`, and no `raw`.

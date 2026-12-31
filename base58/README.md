# base58

Base58 and Base58Check for snacc, as Bitcoin writes keys and addresses.

```sh
snacc package add https://github.com/snacc-lang/packages --dir base58
```

```
use base58

address := (bytes: &List(u8)) -> str { base58.print(bytes, check = True) }
```

| | |
|---|---|
| `base58.print(&bytes, check = False)` | the text. Each zero byte in front is a `1` |
| `base58.parse(&text, check = False, limit = 4096)` | `Option(List(u8))`, `None` for another character, a wrong check sum and a longer text |

`check` puts four bytes of SHA-256 of SHA-256 behind the bytes, and looks at them. The work grows with the square of the length: this is for keys, not for files.

`snacc test` runs the tests. It uses nothing but `std`, and no `raw`.

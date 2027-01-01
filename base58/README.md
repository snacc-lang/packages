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
| `base58.parse(&text, check = False, limit = 4096)` | `Result(List(u8), Problem)`: another character, a wrong check sum or a longer text |

Both take `alphabet`: `base58.Alphabet.Bitcoin`, which it is when nothing is said, `Ripple` or `Flickr`.

`check` puts four bytes of SHA-256 of SHA-256 behind the bytes, and looks at them. The work grows with the square of the length: this is for keys, not for files.

A private key is safe here: how long `print` and `parse` take says how long the bytes and the text are, and nothing else. `snacc test --secrets` shows it.

Every name, in one test:

```test
use base58

test "base58" {
    text := base58.print(&[0, 1, 2], check = True, alphabet = base58.Alphabet.Ripple)
    base58.parse(&text, check = True, alphabet = base58.Alphabet.Ripple) == Ok([0, 1, 2])
    base58.parse("0") == Err(base58.Digit(0))
}
```

`snacc test` runs the tests, and `snacc test --secrets` shows that a key does not change how long it takes. It uses nothing but `std`, and no `raw`.

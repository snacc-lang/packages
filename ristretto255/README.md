# ristretto255

A group of prime order for snacc, RFC 9496, to build protocols from: blind signatures, OPRFs, proofs. **To sign or to agree on a key, take `std.crypto.ed25519` and `std.crypto.x25519`.**

```sh
snacc package add https://github.com/snacc-lang/packages --dir ristretto255
```

```
use ristretto255

// What both sides reach: each multiplies the element of the other.
common := (own: &ristretto255.Scalar, their: &List(u8)) -> Option(List(u8)) {
    Some((ristretto255.Element.from(their)? * own).bytes())
}
```

A `Scalar` is a number below the order, and a secret: no text shows it, and it is wiped.

| | |
|---|---|
| `Scalar.random(&sys.random)` | a new one |
| `Scalar.from(&bytes)`, `scalar.reveal()` | 32 bytes, the low one first. `None` from the order on |
| `Scalar.hashed(&message, &domain)` | a number for a message, RFC 9497. `domain` says what it is for |
| `Scalar.derived(&bytes)` | one of 64 random bytes |
| `Scalar.from_int(3)` | a small number, such as the place of a share |
| `a + b`, `a - b`, `-a`, `a * b`, `a.inverse()` | `inverse` gives `None` for 0 |

An `Element` is a member of the group.

| | |
|---|---|
| `Element.base(&scalar)` | the one that all count from, so many times |
| `Element.from(&bytes)`, `element.bytes()` | 32 bytes, and only one form for each |
| `Element.hashed(&message, &domain)` | an element for a message, so that nobody knows how many times the base it is |
| `Element.derived(&bytes)` | one of 64 random bytes |
| `a + b`, `a - b`, `-a`, `a * scalar`, `Element.neutral()` | |

- **An element that somebody sends can be the neutral one.** Most protocols have to refuse it: compare with `Element.neutral()`.
- Everything takes as long for each scalar and element, `==` too. `snacc test tests/samples.sn --secrets` shows it.
- A protocol of your own is easy to get wrong. Take one that has a proof and a document, such as those of RFC 9497.

Every name, in one test:

```test
use ristretto255
use std.lists
use std.testing

test "ristretto255" {
    source := testing.entropy(1)
    a := ristretto255.Scalar.random(&source)
    b := ristretto255.Scalar.hashed(&"m".bytes(), &"example".bytes())
    ristretto255.Scalar.from(&a.reveal()) is Some(same) and same == a
    ristretto255.Scalar.derived(&List.repeat(1, 64)) is Some(_)
    a + b - b == a and -a + a == ristretto255.Scalar.from_int(0)
    a * a.inverse()? == ristretto255.Scalar.from_int(1)
    g := ristretto255.Element.base(&a)
    h := ristretto255.Element.hashed(&"m".bytes(), &"example".bytes())
    ristretto255.Element.derived(&List.repeat(1, 64)) is Some(_)
    ristretto255.Element.from(&g.bytes()) is Some(read) and read == g
    g + h - h == g and g + -g == ristretto255.Element.neutral()
    g * b == ristretto255.Element.base(&(a * b))
}
```

`snacc test tests/samples.sn` compares it with RFC 9496 and an OPRF of RFC 9497. It uses nothing but `std`, and no `raw`. Nobody outside of the project has audited it.

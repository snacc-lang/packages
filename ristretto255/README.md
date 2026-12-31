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
| `a + b`, `a - b`, `a * b`, `a.inverse()` | `inverse` gives `None` for 0 |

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

`snacc test tests/samples.sn` compares it with RFC 9496 and an OPRF of RFC 9497. It uses nothing but `std`, and no `raw`. Nobody outside of the project has audited it.

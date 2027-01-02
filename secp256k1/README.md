# secp256k1

Signatures on the curve of Bitcoin for snacc: ECDSA, and Schnorr as BIP 340 has it. **When the choice is yours, take `std.crypto.ed25519`.**

```sh
snacc package add https://github.com/snacc-lang/packages --dir secp256k1
```

```
use secp256k1

signed := (sys: &System, key: &secp256k1.PrivateKey, message: &List(u8)) -> List(u8) {
    key.sign(message, &sys.random).der()
}
```

| | |
|---|---|
| `PrivateKey.random(&sys.random)`, `PrivateKey.from(&bytes)` | a key. `None` for 0 and for a number that is too large |
| `PrivateKey.from_der(&bytes)`, `PublicKey.from_der(&bytes)` | from files: PKCS #8, `BEGIN EC PRIVATE KEY` and `BEGIN PUBLIC KEY`. The error is a `keys.Refusal` of `std.crypto.keys`: a password, another kind, or unreadable |
| `key.sign(&message, &sys.random)` | another signature each time |
| `key.sign_deterministic(&message)` | the same one each time, RFC 6979 |
| `key.public()`, `public.verifies(&message, &signature)` | whether that key signed exactly this message |
| `key.sign_hash(&hash, &sys.random)`, `key.sign_hash_deterministic(&hash)`, `public.verifies_hash(&hash, &signature)` | the same for a hash of 32 bytes that you made, such as Keccak-256 of Ethereum |
| `public.recovery_id(&hash, &signature)`, `PublicKey.recover(&hash, &signature, id)` | which of up to four keys it is, and the key back from it. `v` of Ethereum is 27 and `id` |
| `PublicKey.from(&bytes)`, `bytes()`, `short()` | 65 or 33 bytes |
| `Signature.from(&bytes)`, `Signature.from_der(&bytes)`, `bytes()`, `der()` | 64 bytes, or as Bitcoin writes it |

`SchnorrPrivateKey`, `SchnorrPublicKey` and `SchnorrSignature` do the same for BIP 340, without `der`. Their public key is x alone, 32 bytes.

- **Prefer `sign`.** The random bytes only help: a bad source is as good as `sign_deterministic`.
- `sign` hashes the message with SHA-256. Bitcoin hashes twice, so give it the first hash. `sign_hash` takes a hash as it is, and never bytes that are none: then anybody can make up signatures.
- Of the two ECDSA signatures that fit, only the one with the smaller second number counts, as in Bitcoin.
- There is no adding of keys for wallets, and no check of many signatures at once.
- How long signing takes says nothing about the key. `snacc test tests/samples.sn --secrets` shows it.

Every name, in one test:

```test
use secp256k1
use std.crypto.keys
use std.crypto.sha2
use std.testing

test "secp256k1" {
    source := testing.entropy(1)
    key := secp256k1.PrivateKey.random(&source)
    secp256k1.PrivateKey.from(key.reveal()) == Some(secp256k1.PrivateKey.from(key.reveal())?)
    secp256k1.PrivateKey.from_der(&[]) == Err(keys.Unreadable)
    secp256k1.PublicKey.from_der(&[]) == Err(keys.Unreadable)
    public := key.public()
    message := "hello".bytes()
    signature := key.sign(&message, &source)
    public.verifies(&message, &signature)
    public.verifies(&message, &key.sign_deterministic(&message))
    hash := sha2.sha256(&message).bytes()
    public.verifies_hash(&hash, &key.sign_hash(&hash, &source))
    public.verifies_hash(&hash, &key.sign_hash_deterministic(&hash))
    id := public.recovery_id(&hash, &signature)?
    secp256k1.PublicKey.recover(&hash, &signature, id) == Some(key.public())
    secp256k1.PublicKey.from(&public.short()) == secp256k1.PublicKey.from(&public.bytes())
    secp256k1.Signature.from_der(&signature.der()) is Some(read) and read.bytes() == signature.bytes()
    secp256k1.Signature.from(&signature.bytes()) is Some(_)
    schnorr := secp256k1.SchnorrPrivateKey.from(key.reveal())?
    other := secp256k1.SchnorrPrivateKey.random(&source)
    made := schnorr.sign(&message, &source)
    schnorr.public().verifies(&message, &made) and not other.public().verifies(&message, &made)
    secp256k1.SchnorrPublicKey.from(&schnorr.public().bytes()) is Some(_)
    secp256k1.SchnorrSignature.from(&made.bytes()) is Some(_)
}
```

`snacc test tests/samples.sn` compares it with Wycheproof, BIP 340 and files of OpenSSL. It uses nothing but `std`, and no `raw`. Nobody outside of the project has audited it.

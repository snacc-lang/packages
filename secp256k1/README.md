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
| `PrivateKey.from_der(&bytes)`, `PublicKey.from_der(&bytes)` | from files: PKCS #8, `BEGIN EC PRIVATE KEY` and `BEGIN PUBLIC KEY` |
| `key.sign(&message, &sys.random)` | another signature each time |
| `key.sign_deterministic(&message)` | the same one each time, RFC 6979 |
| `key.public()`, `public.verifies(&message, &signature)` | whether that key signed exactly this message |
| `PublicKey.from(&bytes)`, `bytes()`, `short()` | 65 or 33 bytes |
| `Signature.from(&bytes)`, `Signature.from_der(&bytes)`, `bytes()`, `der()` | 64 bytes, or as Bitcoin writes it |

`SchnorrPrivateKey`, `SchnorrPublicKey` and `SchnorrSignature` do the same for BIP 340, without `der`. Their public key is x alone, 32 bytes.

- **Prefer `sign`.** The random bytes only help: a bad source is as good as `sign_deterministic`.
- The message is hashed with SHA-256 for you. Bitcoin hashes twice, so give it the first hash. There is no way in for a hash you already have, such as Keccak of Ethereum.
- Of the two ECDSA signatures that fit, only the one with the smaller second number counts, as in Bitcoin.
- There is no recovery of a public key from a signature, no adding of keys for wallets, and no check of many signatures at once.
- How long signing takes says nothing about the key. `snacc test tests/samples.sn --secrets` shows it.

`snacc test tests/samples.sn` compares it with Wycheproof, BIP 340 and files of OpenSSL. It uses nothing but `std`, and no `raw`. Nobody outside of the project has audited it.

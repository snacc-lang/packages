# jwt

Signed tokens for snacc: JWT (RFC 7519) as compact JWS (RFC 7515), with the advice of RFC 8725.

```sh
snacc package add https://github.com/snacc-lang/packages --dir jwt
```

```
use jwt
use std.encoding.json

@json.Ignored
Claims := (sub: str, exp: int)

who := (sys: &System, token: str, key: &jwt.Verifier) -> Result(str) {
    checks := jwt.Checks(at = sys.clock.now(), issuer = Some("me"), audience = Some("shop"))
    claims: Claims = jwt.verify(&token, key, &checks)?
    Ok(claims.sub)
}
```

| | |
|---|---|
| `jwt.sign(&claims, &signer)` | the token of a record |
| `jwt.verify(&token, &verifier, &checks)` | its claims, or a `Problem` |
| `jwt.header(&token)` | `alg`, `kid` and `typ` before anything is checked, to find the key |
| `jwt.seal(&bytes, &signer)`, `jwt.open(&token, &verifier)` | the same for a payload that is no claims |

- A `Signer` or `Verifier` is a key of one algorithm: `Hs256`, `Es256`, `EdDsa` or `Rs256`. **The key says the algorithm.** A token that names another one is refused, and there is no `none`.
- A key for `Hs256` is a `jwt.Secret` of at least 32 bytes, so no public key passes for one.
- A token needs an `exp`, unless `expiry = False`. One with an `aud` needs that `audience`. `kind` asks for a `typ`, and `leeway` allows for clocks that differ.
- Encrypted tokens (JWE) and JWK are not here.

`snacc test` runs the tests, and `snacc test --secrets` shows that no secret changes how long it takes. It uses nothing but `std`, and no `raw`.

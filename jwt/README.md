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
| `jwt.keys(&text)` | the keys of a JWK Set as an issuer publishes it, each a `Jwk` with `id` and `key`: take the one that `jwt.header` names |

- A `Signer` or `Verifier` is a key of one algorithm: `Hs256`, `Es256`, `EdDsa` or `Rs256`. **The key says the algorithm.** A token that names another one is refused, and there is no `none`.
- A key for `Hs256` is a `jwt.Secret` of at least 32 bytes, so no public key passes for one.
- `exp` and `nbf` are JSON numbers, which some issuers write with a fraction (`1.5e9`, `1700000000.0`). An `int` field refuses that: say `f64` where you do not control the issuer.
- A token needs an `exp`, unless `expiry = False`. One with an `aud` needs that `audience`. `kind` asks for a `typ`, and `leeway` allows for clocks that differ.
- Encrypted tokens (JWE), writing a JWK and other algorithms such as `PS256` are not here.

Every name, in one test:

```test
use jwt
use std.lists
use std.testing

Claims := (sub: str, exp: int)

test "jwt" {
    secret := jwt.Secret.from(&List.repeat(1, 32))?
    signer := jwt.Signer.Hs256(secret)
    other := jwt.Secret.from(&List.repeat(1, 32))?
    verifier := jwt.Verifier.Hs256(other)
    token := jwt.sign(&Claims("ada", 1000), &signer).or("")
    head: jwt.Header = jwt.header(&token)?
    head.alg == "HS256"
    checks := jwt.Checks(at = 0, issuer = None, audience = None)
    got: Result(Claims, jwt.Problem) = jwt.verify(&token, &verifier, &checks)
    got is Ok(claims) and claims.sub == "ada"
    raw := jwt.seal(&[1, 2], &signer)
    jwt.open(&raw, &verifier) == Ok([1, 2])
    jwt.open("x", &verifier) == Err(jwt.Problem.Malformed)
    set := "\{\"keys\": []\}"
    found: List(jwt.Jwk) = jwt.keys(set).or([])
    found.len() == 0
}
```

`snacc test` runs the tests, and `snacc test --secrets` shows that no secret changes how long it takes. It uses nothing but `std`, and no `raw`.

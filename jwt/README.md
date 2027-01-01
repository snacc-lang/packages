# jwt

Signed tokens for snacc: JWT (RFC 7519) as compact JWS (RFC 7515), with the advice of RFC 8725.

```sh
snacc package add https://github.com/snacc-lang/packages --dir jwt
```

Your own server makes a token and takes it back:

```
use jwt
use std.encoding.json
use std.time

Claims := (sub: str, exp: int, iss: str)

give := (sys: &System, name: str, key: &jwt.Signer) -> Result(str) {
    end := (sys.clock.now() + time.hour) / time.second
    Ok(jwt.sign(&Claims(name, end, "me"), key, &sys.random)?)
}
who := (sys: &System, token: str, key: &jwt.Verifier) -> Result(str) {
    checks := jwt.Checks(at = sys.clock.now(), issuer = Some("me"), audience = None)
    claims: Claims = jwt.verify(&token, key, &checks)?
    Ok(claims.sub)
}
```

With RSA the keys come from files, as `openssl` writes them. `genpkey -algorithm RSA -out key.pem` makes one, and `pkey -in key.pem -pubout -out public.pem` gives the half that checks:

```
use jwt
use std.crypto.pem
use std.crypto.rsa
use std.fs

signer := (sys: &System) -> Result(jwt.Signer) {
    blocks := pem.parse(&fs.read_str(&sys.fs, "key.pem")?)?
    block := blocks.get(0).ok_or("key.pem has no PEM block")?
    key := rsa.PrivateKey.from_der(&block.bytes).ok_or("key.pem has no RSA key to sign with")?
    Ok(jwt.Signer.Rs256(key))
}
verifier := (sys: &System) -> Result(jwt.Verifier) {
    blocks := pem.parse(&fs.read_str(&sys.fs, "public.pem")?)?
    block := blocks.get(0).ok_or("public.pem has no PEM block")?
    key := rsa.PublicKey.from_der(&block.bytes).ok_or("public.pem has no RSA key")?
    Ok(jwt.Verifier.Rs256(key))
}
```

Somebody else makes them, and publishes the keys. An OpenID provider says where in `jwks_uri` of its `/.well-known/openid-configuration`:

```
use jwt
use std.encoding.json

@json.Ignored
Claims := (sub: str)

who := (sys: &System, token: str, published: str) -> Result(str) {
    keys := jwt.KeySet.parse(&published)?
    key := keys.find(&token).ok_or("no key of the issuer fits this token")?
    checks := jwt.Checks(
        at = sys.clock.now()
        issuer = Some("https://login.example.com")
        audience = Some("shop")
    )
    claims: Claims = jwt.verify(&token, key, &checks)?
    Ok(claims.sub)
}
```

To get what they publish. Keep the text for a while, and ask again when no key fits a token:

```
use std.crypto.x509
use std.http

fetch := (sys: &System, jwks_uri: str) -> Result(str) {
    roots := x509.Roots.system(&sys.fs)?
    client := http.Client.new(&sys.net, &roots, &sys.random, &sys.clock)
    answer := client.get(jwks_uri)?
    answer.status != 200 => Err("the issuer answered {answer.status}")
    Ok(str.from(&answer.body(1_000_000)?))
}
```

| | |
|---|---|
| `jwt.sign(&claims, &signer, &sys.random)` | the token of a record |
| `jwt.verify(&token, &verifier, &checks)` | its claims, or a `Problem` |
| `jwt.seal(&bytes, &signer, &sys.random)`, `jwt.open(&token, &verifier)` | the same for a payload that is no claims. `open` checks no time and no name |
| `jwt.header(&token)` | `alg`, `kid` and `typ`, before anything is checked |
| `signer.verifier()`, `signer.algorithm()` | the key that checks its tokens, and its `alg` |
| `jwt.Signer.from_jwk(&text)`, `jwt.Verifier.from_jwk(&text)` | one key in JSON, or a `KeyError` that names the member |
| `jwt.KeySet.parse(&text)`, `set.print()`, `set.find(&token)` | the keys of an issuer |

## Which key

A `Signer` or `Verifier` is a key of one algorithm, and **the key says the algorithm**. A token that names another one is refused, and there is no `none`.

| | Key | |
|---|---|---|
| `Hs256`, `Hs384`, `Hs512` | `jwt.Secret.from(&bytes)`, at least 32, 48 or 64 | for one program that both makes and checks them |
| `EdDsa` | `std.crypto.ed25519` | for others to check, if you may choose |
| `Es256`, `Es384`, `Es512` | `std.crypto.ecdsa` | |
| `Ps256`, `Ps384`, `Ps512` | `std.crypto.rsa` | |
| `Rs256`, `Rs384`, `Rs512` | `std.crypto.rsa` | what most issuers use |

A secret is random bytes and no password: whoever has one token can try passwords on it.

## Good to know

- A token needs an `exp`, unless `expiry = False`. One with an `aud` needs that `audience`. `kind` asks for a `typ`, and `leeway` allows for clocks that differ.
- `exp` and `nbf` are seconds, and JSON numbers that some issuers write with a fraction (`1.5e9`). An `int` field refuses that: say `f64` where you do not control the issuer.
- Do not remember a token by its text to refuse it a second time. Of an ECDSA signature anybody can make a second one that is right too. Put a `jti` in the claims.
- Everybody can read the claims. They are signed and not encrypted.
- It reads a token of any length, in a time that grows with it. A limit belongs to the server that receives it.
- A `KeySet` leaves out what checks no token here, like a key with `"use": "enc"`, and what has a private half such as `d`, since anybody could sign with it. It says why in `skipped`. An RSA key without an `alg` is `RS256`.
- A `KeySet` with RSA keys cannot be printed, since `std.crypto.rsa` does not give out its numbers.
- Encrypted tokens (JWE), the JSON form of JWS, `ES256K` and Ed448 are not here.

Every name, in one test:

```test
use jwt
use std.crypto.ed25519
use std.lists
use std.testing

Claims := (sub: str, exp: int)

test "jwt" {
    secret: jwt.Secret(32) = jwt.Secret.from(&List.repeat(1, 32))?
    signer := jwt.Signer.Hs256(secret)
    verifier := signer.verifier()
    source := testing.entropy(1)
    token := jwt.sign(&Claims("ada", 1000), &signer, &source)?
    head: jwt.Header = jwt.header(&token)?
    head.alg == signer.algorithm()
    checks := jwt.Checks(at = 0, issuer = None, audience = None)
    got: Result(Claims, jwt.Problem) = jwt.verify(&token, &verifier, &checks)
    got == Ok(Claims("ada", 1000))
    raw := jwt.seal(&[1, 2], &signer, &source)
    jwt.open(&raw, &verifier) == Ok([1, 2])
    jwt.open("x", &verifier) == Err(jwt.Problem.Malformed)

    public := jwt.Signer.EdDsa(ed25519.PrivateKey.random(&source))
    text := jwt.KeySet([jwt.Jwk(Some("a"), public.verifier())]).print()?
    set := jwt.KeySet.parse(&text)?
    signed := jwt.seal(&[3], &public, &source, id = Some("a"))
    jwt.open(&signed, set.find(&signed)?) == Ok([3])
    read: Result(jwt.Verifier, jwt.KeyError) = jwt.Verifier.from_jwk("\{\"kty\": \"oct\"\}")
    read is Err(why) and why.str() == "`k` of the JWK is missing"
    jwt.Signer.from_jwk("\{\"kty\": \"oct\"\}") is Err(_)
}
```

The tests are in `tests`: `snacc test tests/samples.sn` has the samples of the RFCs and of Wycheproof, and `snacc test tests/attacks.sn --secrets` shows that no secret changes how long it takes. It uses nothing but `std`, and no `raw`.

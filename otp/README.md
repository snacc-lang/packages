# otp

One-time passwords for snacc: HOTP (RFC 4226), TOTP (RFC 6238) and the `otpauth://` address.

```sh
snacc package add https://github.com/snacc-lang/packages --dir otp
```

```
use otp

// The period to store when the code is right, so that nobody uses it again.
right := (sys: &System, key: &otp.Key, code: str) -> Option(int) {
    key.verify(&code, sys.clock.now())
}
```

| | |
|---|---|
| `otp.Key.new(&secret, digits = 6, algorithm = Sha1)` | a key. Most apps know only 6 digits and SHA-1, which is sound inside HMAC |
| `key.totp(now)`, `key.hotp(counter)` | the password of a time, or of a counter |
| `key.verify(&code, now, window = 1)` | `Option(int)`, the period whose code it is, of so many before and behind |
| `key.verify_hotp(&code, counter, window = 0)` | `Option(u64)`, the counter to store for the next time |
| `otp.parse(&text)`, `address.str()` | an `Address` with `key`, `account`, `issuer` and `kind`, from what a QR code holds, and back |

- **Store what `verify` gives and refuse it the next time**, or a code that somebody saw works twice.
- Codes are compared in constant time. The secret is wiped when the key goes, and no text shows it.

`snacc test` runs the tests, and `snacc test --secrets` shows that no secret changes how long it takes. It uses nothing but `std`, and no `raw`.

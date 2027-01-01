# mail

Mail for snacc: write a message, send it over SMTP, read what arrives, and sign for your domain with DKIM.

```sh
snacc package add https://github.com/snacc-lang/packages --dir mail
```

One line from a script, such as "the job failed":

```
use mail
use std.crypto.x509

main := (sys: System) -> Result {
    roots := x509.Roots.system(&sys.fs)?
    client := mail.Client(&sys.net, &sys.random, &sys.clock, roots = Some(&roots))
    mut server := client.connect("smtps://ann%40example.org:PASSWORD@mail.example.org")?

    it := mail.Message(
        mail.Address.parse("Ann <ann@example.org>")?
        to = [mail.Address.parse("bob@example.com")?]
        subject = "The job failed"
        text = Some("It ended with code 1.")
    )
    receipt := server.send!(&it.outgoing(&sys.random, &sys.clock)?)?
    sys.stdout.print("{receipt.reply}")
    server.close()?
    Ok(())
}
```

| You have | The address is |
|---|---|
| Gmail | `smtps://ann%40gmail.com:APPPASSWORD@smtp.gmail.com`. Your usual password is refused: make an [app password](https://myaccount.google.com/apppasswords) and write it without its blanks |
| an account anywhere else | `smtps://USER:PASSWORD@HOST`, or `smtp://..` when they tell you port 587 or STARTTLS |
| a Postfix on this machine | `smtp://localhost?tls=off`, without a login |

[examples/notify](examples/notify/main.sn) is this as a program that reads its settings from the environment, and [examples/report](examples/report/main.sn) mails a CSV file as a table.

## Writing

| Field of `mail.Message` | |
|---|---|
| `from`, `to`, `cc`, `bcc`, `replies`, `sender` | addresses. Only the server sees `bcc`, and `replies` is who gets the answers |
| `subject`, `text`, `html` | in every script. With both, people see the one that their program can show |
| `files`, `pictures` | `mail.File(name, bytes, kind)`, and `mail.Picture("logo@example.org", bytes, kind)` for `<img src="cid:logo@example.org">` |
| `id`, `date`, `parent`, `references`, `headers` | a new id and the time of now when they are left out. `mail.Header.from("List-Id", "..")` is one more header |

- **No text can add a header.** An address, a header and a kind exist only when they can be written, and a line break in a subject or the name of a file is a `MessageError`.
- `mail.Address.parse` reads `Ann <ann@example.org>`, `parse_all` several with commas, and `from(address, name = ..)` takes the two one by one.
- `outgoing` makes the bytes: `bytes()`, `recipients()`, and `with_sender` for another address that hears of failures. `mail.Outgoing.from(sender, to, bytes)` takes a message that something else wrote, with its lines ended by `mail.crlf`.

## Sending

| Address | |
|---|---|
| `smtps://user:password@host` | TLS from the first byte, port 465 |
| `smtp://user:password@host` | STARTTLS, port 587. **Without TLS it stops**, and there is no mode that goes on |
| `smtp://host?tls=off` | everybody on the way reads it, port 25. A login needs `cleartext = True` in `mail.Options` too |

Write `@` in a user as `%40`, and other signs of a password in the same way: `urls.escape` of `std.urls` does it. Behind the `?` stand also `login=token` for a token of OAuth 2, `hello=NAME` and `timeout=SECONDS`. `client.open(mail.Options("host", login = Some(mail.Login.Password(user, password))))` says the same in fields.

- One connection sends as many messages as you like, one after another. `check!` asks whether it is still there.
- When the server refuses one of those who get it, nobody gets it, and the error `Recipients` says who it was. `send!(&it, partial = True)` sends to the others, and `receipt.refused` has the rest.
- `SendError.Rejected(step, reply)` has what the server said: `reply.code`, `reply.status` such as `5.1.1`, and `lines`. `is_temporary()` says whether to try again later.
- **`Unsure` means that it may have arrived**: all of it was sent, and no answer came. Who sends it again may send it twice.
- **Every wait has an end.** An answer has a minute (`timeout`), the one to a whole message ten (`patience`), and all of `connect` or of one `send!` half an hour (`total`), however slowly the server talks.
- No error has the password in it, also when a server repeats it.
- A function that takes a connection calls it `&mut mail.Connection(net.Stream, time.SystemClock)`.
- An address that is not ASCII needs a server with SMTPUTF8. A domain alone can be made ASCII with the package [idna](../idna).

| It says | What helps |
|---|---|
| `cannot sign in: 535 ..` | the password, or an app password where they want one |
| `the server says nothing`, or `TLS: the other side broke the protocol` | the other one of `smtps://` and `smtp://`, or another port |
| `TLS: .. nobody that is trusted stands behind the certificate` | your own server has a certificate of its own: `roots = Some(&x509.Roots.from(&text).expect("a certificate"))` with the text of its `.crt` file |
| `.. Relay access denied` | the server takes mail for strangers only after a login |
| `the server has no AUTH ..: .. maybe since the connection is not encrypted` | an address without `tls=off` |

## Reading

`mail.parse(&bytes)` takes what really arrives. Whatever is wrong is in `flaws`, and only a message beyond the `mail.Limits` is an error. They bound the memory and the time that a message can take, so raise them only for mail that you trust.

| | |
|---|---|
| `it.from`, `it.to`, `it.subject`, `it.date`, `it.id`, .. | the headers, decoded. `it.part.headers.get("List-Id")` is any other |
| `it.plain()`, `it.html()` | the part with the text, if there is one |
| `it.files()`, `it.picture(id)` | what goes along |
| `part.text()`, `part.lossy()`, `part.bytes()` | text, an error when it is in an unknown character set. `lossy` marks what it cannot read |
| `it.reply(from, all = False)` | a `Message` that answers it, in the same thread |

- It knows UTF-8, UTF-16, ISO-8859-1, ISO-8859-15 and Windows-1252. Others are `TextError.Unknown`, and the bytes are there.
- **A name says nothing.** `it.from[0].name()` can be `boss@example.org` for an address elsewhere, so show `spec()` too. Some flaws are tricks: two `From`, or text behind the `>` of an address, which other programs may read in another way.
- **`part.name` can be any path.** Never write to it as it is. HTML is as it came, scripts and all.

## Signing

```
use mail

signed := (sys: &System, it: &mail.Outgoing) -> Result(mail.Outgoing) {
    key := mail.SigningKey.parse(&str.from(&sys.fs.read("dkim.pem")?))?
    signer := mail.Signer.new("example.org", "may", key)?
    Ok(signer.sign(it, sys.clock.now())?)
}
```

The public half stands in DNS at `may._domainkey.example.org`. `key.record()` is its text for Ed25519, and for RSA it is `v=DKIM1; k=rsa; p=` with what `openssl pkey -in dkim.pem -pubout -outform der | base64 -w0` prints. Not everybody checks Ed25519 yet, so sign with RSA, or with both, one after the other.

`mail.signatures(&bytes)` are those of a message that came, and `signature.check(&bytes, &record, now)` says whether one holds. Two things are up to you: to get the TXT record at `signature.place()`, and to compare `signature.domain` with the domain of `From`, since everybody can sign for a domain of their own. Believe only the headers that `signature.covers(name)`.

## What is not there

No IMAP and no POP3, no encryption of messages (S/MIME, PGP), no SPF, ARC or DMARC, no delivery reports (DSN) and no queue that tries again.

## Everything in one test

```test
use mail
use std.strings
use std.testing

test "there and back" {
    ann := mail.Address.from("ann@example.org", name = "Ann Müller")?
    it := mail.Message(ann, to = mail.Address.parse_all("bob@example.com, eve@example.com")?, subject = "Grüße", text = Some("Hallo"), files = [mail.File("a.bin", [1, 2])])
    out := it.outgoing(&testing.entropy(1), &testing.clock(0))?
    out.recipients().len() == 2

    got := mail.parse(out.bytes())?
    got.subject == "Grüße" and got.from[0].name() == "Ann Müller" and got.flaws == []
    got.plain()?.text()? == "Hallo" and got.files()[0].bytes() == [1, 2]
    answer := got.reply(mail.Address.parse("bob@example.com")?)
    answer.subject == "Re: Grüße" and answer.parent == got.id

    mail.Address.parse("ann@example.org\r\nBcc: eve@example.org") is Err(_)
    mail.Options.parse("smtp://ann:secret@host?tls=off")?.cleartext == False
}
```

`snacc test` runs the tests, and none of them needs a network. It uses nothing but `std`, and no `raw`.

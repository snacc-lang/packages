# snacc packages

Packages for [snacc](https://github.com/snacc-lang/snacc), made by the people who make snacc. They're here and not in the standard library because most programs never need them, and the ones that do can take just the one.

| Package | Is for |
|---|---|
| [base58](base58) | keys and addresses as Bitcoin writes them |
| [cbor](cbor) | CBOR, to and from any type |
| [ctf](ctf) | capture the flag: talking with challenges, payloads and ELF files |
| [idna](idna) | host names in every script |
| [image](image) | pictures, and PNG, JPEG, GIF, QOI, BMP and PPM |
| [jwt](jwt) | signed tokens |
| [mail](mail) | writing, sending and reading mail, with DKIM |
| [msgpack](msgpack) | MessagePack, to and from any type |
| [noise](noise) | encrypted connections between programs that know keys and no names |
| [otp](otp) | the six digits from an authenticator app |
| [postgres](postgres) | PostgreSQL, with TLS and rows as your types |
| [redis](redis) | Redis and Valkey: typed commands, pools, pipelines, channels and streams |
| [ristretto255](ristretto255) | a group to build protocols from |
| [secp256k1](secp256k1) | ECDSA and Schnorr signatures of Bitcoin |
| [sqlite](sqlite) | SQLite, through the library your system has |
| [tui](tui) | terminal interfaces: lists, inputs and live views |
| [tzdata](tzdata) | time zones where the system has none, like Windows |
| [xml](xml) | XML 1.0 with namespaces, to and from any type |
| [yaml](yaml) | YAML 1.2, to and from any type |

Go to your program and add one:

```sh
snacc package add https://github.com/snacc-lang/packages --dir cbor
```

That's it, now `use cbor` works. Each package has its own version, and its page shows what it can do.

They have no special rights. Only `sqlite` uses `raw`, since it calls C, and none reaches into the library where your own package couldn't, so they're also a good place to look when you write one.

## Something wrong or missing?

[Open an issue](https://github.com/snacc-lang/packages/issues), we'd love to hear it. If you found a way to break one of the cryptographic ones, please [tell us in private](https://github.com/snacc-lang/packages/security/advisories/new) first.

To try a change:

```sh
./check cbor
```

This looks at the layout and the findings of `snacc check`, runs the tests, and checks every example of the README. One in a block marked `test` has to pass. `postgres` starts a server of its own, so that one wants PostgreSQL installed. Where a test has a secret, it also runs with `--secrets`, which shows that no secret changes how long something takes. That needs Linux and valgrind. Without a name it does this for all of them.

## License

[Boost Software License 1.0](LICENSE), and each directory has a copy. What you make with them is yours, and you don't have to mention us. Some samples in the `tests` directories come from others, and a page there says whose they are.

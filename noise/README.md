# noise

A connection between two programs that know keys and no names: a device and its server, or two peers. It is [Noise](https://noiseprotocol.org/noise.html), revision 34, which WireGuard and WhatsApp build on. **For the web, and wherever there are certificates, take `std.crypto.tls`.**

```sh
snacc package add https://github.com/snacc-lang/packages --dir noise
```

A client that knows the key of its server, and the server that asks who it is:

```
use noise
use std.crypto.x25519
use std.net

call := (
    sys: &System
    stream: &net.Stream
    own: x25519.PrivateKey
    server: x25519.PublicKey
) -> Result(noise.Session) {
    mut hand := noise.Handshake.ik(own, server, &sys.random).ok_or("the key of the server is of low order, so it is none")?
    noise.send(stream, &hand.write!())?
    answer := noise.receive(stream)?.ok_or("the server hung up")?
    _ = hand.read!(&answer)?
    Ok(hand.finish!().ok_or("the handshake is not over")?)
}
serve := (
    sys: &System
    stream: &net.Stream
    own: x25519.PrivateKey
    lets_in: (&x25519.PublicKey) -> bool
) -> Result(noise.Session) {
    mut hand := noise.Handshake.answer(.IK, own, &sys.random)
    first := noise.receive(stream)?.ok_or("the client hung up")?
    _ = hand.read!(&first)?
    client := hand.their().ok_or("a client without a key")?
    not lets_in(&client) => Err("nobody knows this client")
    noise.send(stream, &hand.write!())?
    Ok(hand.finish!().ok_or("the handshake is not over")?)
}
```

Each side makes its key once and keeps it. The other one gets the public half beforehand, here as text:

```
use noise
use std.crypto.x25519
use std.encoding.hex
use std.net

// 32 bytes to keep as secret as a password: `x25519.PrivateKey.from` takes them back.
make := (sys: &System) -> (x25519.PrivateKey, str) {
    own := x25519.PrivateKey.random(&sys.random)
    public := hex.print(&own.public().bytes())
    (own, public)
}
ask := (sys: &System, own: x25519.PrivateKey, server: &str) -> Result(List(u8)) {
    theirs := x25519.PublicKey.from(&hex.parse(server)?).ok_or("a public key has 32 bytes")?
    stream := sys.net.host("127.0.0.1", 4433).connect()?
    mut hand := noise.Handshake.ik(own, theirs, &sys.random).ok_or("no key of a server")?
    noise.send(&stream, &hand.write!())?
    _ = hand.read!(&noise.receive(&stream)?.ok_or("the server hung up")?)?
    mut session := hand.finish!().ok_or("the handshake is not over")?
    noise.send(&stream, &session.sender.seal!(&"ping".bytes()))?
    sealed := noise.receive(&stream)?.ok_or("the server hung up")?
    Ok(session.receiver.open!(&sealed)?)
}
answer := (sys: &System, own: x25519.PrivateKey) -> Result(()) {
    door := sys.net.listen(4433)?
    stream := door.accept()?
    mut hand := noise.Handshake.answer(.IK, own, &sys.random)
    _ = hand.read!(&noise.receive(&stream)?.ok_or("the client hung up")?)?
    // Here a server looks at `hand.their()`, as `serve` above does.
    noise.send(&stream, &hand.write!())?
    mut session := hand.finish!().ok_or("the handshake is not over")?
    sealed := noise.receive(&stream)?.ok_or("the client hung up")?
    asked := session.receiver.open!(&sealed)?
    noise.send(&stream, &session.sender.seal!(&asked))?
    Ok(())
}
```

The server listens on this machine only. For others it is `sys.net.listen(4433, "0.0.0.0")`.

| Pattern | Who knows what | Messages | For |
|---|---|---|---|
| `NK` | the initiator the key of the responder, and has none itself | 2 | a public server |
| `XX` | nobody anything, and each learns the key of the other | 3 | peers that meet for the first time |
| `IK` | the initiator the key of the responder, who learns that of the initiator | 2 | a client with an account |
| `NN` | nobody a key of the other, and both the same 32 bytes | 2 | two programs of one owner |

| Function | Gives |
|---|---|
| `Handshake.nk(their, &sys.random)`, `Handshake.ik(own, their, &sys.random)` | `Option(Handshake)` of the initiator. `None` for a key of low order, which no honest side has |
| `Handshake.xx(own, &sys.random)` | `Handshake` of the initiator |
| `Handshake.answer(.IK, own, &sys.random)` | `Handshake` of the responder, of `.NK`, `.XX` or `.IK` |
| `Handshake.nn(psks, &sys.random)`, `Handshake.answer_nn(psks, &sys.random)` | `Handshake` of the initiator and of the responder, see [shared keys](#shared-keys) |
| `share!(place, key)` | a shared key that was not there at the start |
| `write!(&payload)` | the next message, with a payload when there is one |
| `read!(&message)` | `Result(List(u8), Error)`, the payload. After an error, and for a message out of turn, the handshake has failed, and each further one is an error too |
| `their()` | `Option(x25519.PublicKey)`, the key of the other side as soon as it is known, and `None` after a handshake that failed |
| `finish!()` | `Option(Session)` after the last message, and only once |
| `noise.send(&writer, &message)`, `noise.receive(&reader)` | a message of either kind on a stream such as TCP, with its length in two bytes. `receive` gives `None` when the stream ends between two |

All that begin one take `prologue`, bytes that both sides have to agree on, such as the version of a protocol, and `cipher`: `.ChaCha20`, which it is when nothing is said, or `.Aes256`. The hash is SHA-256.

A `Session` has these:

| | |
|---|---|
| `sender.seal!(&message)`, `receiver.open!(&sealed)` | messages in order, each 16 bytes longer. Both take `associated` |
| `sender.rekey!()`, `receiver.rekey!()` | another key, at the same place on both sides. Who finds the new one cannot read what came before |
| `hash` | the same 32 bytes on both sides and in no other session, for a signature over it |
| `their` | the key of the other side, `None` for the responder of `NK` and with `NN` |

## Shared keys

Both sides can have 32 random bytes more, a PSK, that go into the keys of the connection (section 9 of the specification). Whoever does not have them gets nowhere, and who breaks X25519 one day, with a quantum computer, still cannot read what was recorded.

```
use noise
use std.crypto.keys
use std.random

start := (secret: keys.Key(32), source: &random.Source) -> noise.Handshake {
    noise.Handshake.nn([noise.Psk(0, Some(secret))], source)
}
```

`nk`, `xx`, `ik` and `answer` take `psks` too. The place says when it comes in, and both sides have to say the same:

| Place | |
|---|---|
| 0 | in front of the first message: without it not even that one opens |
| 1, 2, and 3 with `XX` | behind this message, whose payload needs it already |

- **One for each client:** with `.IK` the server gives `noise.Psk(2)` without a key. After `read!` it looks at `their()`, and `share!(2, key)` gives the one of that client. It has to be there before the next `write!`.
- It is 32 random bytes and never a password, which somebody who recorded one handshake can guess as often as they like.
- With `NN` everybody who has the shared key can be either side. It does not say who.

## Good to know

- **Look at `their`.** `XX` and the responder of `IK` take everybody who has a key, and only the program knows which ones may come in.
- **The payload of the first message can come twice.** Whoever records it can send it again, and whoever gets the key of the responder later can read it. Put nothing in it that does something. In `XX` everybody can read the first payload and change it: that only shows when the second message does not open.
- With the wrong key of the server the first message does not open: the server gets `Unauthentic`, and the client only sees that it hung up.
- A message has at most 65,535 bytes, and nothing in it says how many. Over TCP use `send` and `receive`.
- In a session a message that is lost or changed does not open, and the receiver goes on waiting for it. Over UDP this does not work.
- `write!` out of turn, and after an error, panics.

Every name, in one test:

```test
use noise
use std.crypto.keys
use std.crypto.x25519
use std.lists
use std.testing

test "noise" {
    source := testing.entropy(1)
    own := x25519.PrivateKey.random(&source)
    server := x25519.PrivateKey.random(&source)
    theirs := server.public()
    mut first := noise.Handshake.ik(own, theirs.copy(), &source)?
    mut second := noise.Handshake.answer(.IK, server, &source)
    second.read!(&first.write!(&[1])) == Ok([1])
    second.their() is Some(_)
    first.read!(&second.write!()) == Ok([])
    mut a: noise.Session = first.finish!()?
    mut b := second.finish!()?
    a.hash == b.hash and b.their is Some(_)
    pattern := noise.Pattern.NK
    pattern != noise.Pattern.IK and noise.Cipher.Aes256 != noise.Cipher.ChaCha20
    wire := testing.output()
    _ = noise.send(&wire, &a.sender.seal!(&[2, 3]))
    got := noise.receive(&testing.input(wire.str())).ok()??
    opened: Result(List(u8), noise.Error) = b.receiver.open!(&got)
    opened == Ok([2, 3])
    out: &mut noise.Sender = &mut a.sender
    out.rekey!()
    back: &mut noise.Receiver = &mut b.receiver
    back.rekey!()
    b.receiver.open!(&a.sender.seal!(&[4])) == Ok([4])
    // The other patterns, and the other cipher.
    mut third := noise.Handshake.nk(theirs, &source, cipher = .Aes256)?
    mut fourth := noise.Handshake.xx(x25519.PrivateKey.random(&source), &source, &[1])
    third.write!().len() == 48 and fourth.write!().len() == 32
    // With a shared key, and one that comes later.
    shared := keys.Key.from(&List.repeat(7, 32))
    mut fifth := noise.Handshake.nn([noise.Psk(0, shared)], &source)
    mut sixth := noise.Handshake.answer_nn([noise.Psk(0)], &source)
    sixth.share!(0, keys.Key.from(&List.repeat(7, 32))?)
    sixth.read!(&fifth.write!(&[5])) == Ok([5])
}
```

`snacc test` runs the tests, `snacc test tests/wrong.sn --secrets` shows that no key changes how long it takes, and `snacc test tests/samples.sn` compares with the samples of cacophony and snow. It uses nothing but `std`, and no `raw`.

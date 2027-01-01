# ctf

For who plays capture the flag: talk with a challenge or a local program, build payloads and read ELF files. It does what the most used parts of [pwntools](https://docs.pwntools.com) do in Python. It is for competitions, for teaching and for programs of your own, and has no shellcode and no ready exploits.

```sh
snacc package add https://github.com/snacc-lang/packages --dir ctf
```

```
use ctf

main := (sys: System) -> Result {
    elf := ctf.Elf.parse(sys.fs.read("./vuln")?)?
    mut io := ctf.start(sys.process.program("./vuln")?)?
    io.send_line(ctf.flat([ctf.At(72), elf.symbol("win")?]), after = "name: ")?
    io.interactive(&sys.stdin, &sys.stdout, &sys.tasks)?
    Ok(())
}
```

Two challenges with their solvers: [an overflow](examples/overflow/main.sn) that returns to `win`, and [a guessing service](examples/guess/main.sn) over TCP.

## Open a tube

| | |
|---|---|
| `start(&program, &args, options, how)` | a `Tube` to a program, from `sys.process.program("./vuln")?` |
| `terminal(&program, &args, size = (80, 24), options, how, raw = False)` | the same, and the program sees a terminal |
| `connect(&host, options)` | over TCP, to `sys.net.host("chal.example.org", 1337)` |
| `secure(&client, &host, name, options)` | over TLS, with a [`tls.Client`](https://github.com/snacc-lang/snacc/blob/main/docs/library/network/tls.md) |
| `over(stream, options)` | over a stream that you have, such as one that a listener accepted |

Each gives a `Result` but for `over`. `how` is a `process.Options`, with the environment and the directory. Left out, what the program writes to its stderr comes too; with one of your own, say `merged = True` for that.

Nothing turns the check of a certificate off. For a challenge that signed its own, give the client that one: `x509.Roots.from(&pem)`.

Most programs keep what they print until 4 KiB are together when they are at no terminal. If nothing comes, try `terminal`. It shows what you send once more, ends lines with `\r\n`, and takes some bytes as keys: 3 is Ctrl-C, 4 the end of the input, 127 takes a byte back. With `raw = True` it does none of that, and a payload goes through as it is.

`Options` can be given at the start, and changed later as `io.options`:

| | |
|---|---|
| `timeout = 10 * time.second` | how long the other side may say nothing while a call waits. Something that comes begins it again |
| `newline = "\n"` | the end of a line, both ways |
| `most = 64 * 1024 * 1024` | how many bytes may come without what a call waits for |
| `log = None` | `Some(ctf.Log(&sys.stderr))` shows all that goes both ways, line by line, and `Some(ctf.Log(&sys.stderr, .Hex))` in hex |

## Talk

What comes is a `str`, which can hold any bytes.

| On a `Tube` | pwntools | |
|---|---|---|
| `until(mark)` | `recvuntil` | what comes before the mark. The mark is taken and not given |
| `line()` | `recvline` | the next line, without its end |
| `exact(count)` | `recvn` | so many bytes |
| `find(&pattern)` | `recvregex` | a `Found`, for a `regex.Regex`: `before`, `get(1)`, `named("key")` |
| `read()` | `recv` | what is there, or the next that comes |
| `rest()` | `recvall` | all until the other side ends |
| `drain(silence = 50 * time.millisecond)` | `clean` | all until nothing came for that long |
| `held()` | | what is there, without taking it |
| `send(data, after = "")` | `send`, `sendafter` | sends, once `after` came |
| `send_line(data, after = "")` | `sendline`, `sendlineafter` | the same with the end of a line |
| `finish()` | `shutdown` | says that nothing more is sent |
| `status()` | `poll(block=True)` | the exit code of a program, and `None` for a connection. 128 and the signal where one ended it: 139 is a segmentation fault |
| `interactive(&input, &output, &tasks)` | `interactive` | hands over to you, until the other side ends. Ctrl-D ends the input |
| `relay(&input, &output, &tasks, quit = 29)` | `interactive` | the same key by key, for a program at a terminal. Ctrl-] comes back |

All that wait take a `timeout`, as in `io.line(Some(time.second))`.

- **An error takes nothing out of the tube**, so you can go on after one. It says what was waited for and what came: `waited 10 s for "> ", and this came: "wrong\n"`.
- An `Error` is `TimedOut`, `Ended`, `Unsent`, `TooMuch`, `Io`, `Tls`, or `Unread` for a text that is not what was expected. Those about waiting have `wanted`, a `Wanted`, and `got`, all that came. `Ended` has the exit `code` of a program, and `Unsent` how many bytes it took.
- `find` takes the shortest start of what came in which the pattern is found. So `\d+` gives one digit, however the bytes come, and `(\d+)\n` a number.
- A program that does not read its input holds up `send` once 64 KB wait. Only the `timeout` of `how` ends that.

## Payloads

| | |
|---|---|
| `flat(&parts, order = .Little)` | the bytes of the parts as one `str`: strings, integers, lists of parts |
| `At(72)` | a part that fills up to this offset, so that the next one begins there |
| `pack(part, order)`, `unpack(text, order)` | one integer to bytes, and back to the type that is expected. Fewer bytes than that are the low ones, so the 6 of a leaked address are fine |
| `address(text)` | the `u64` in `0x7ffd10`, as `%p` prints it |
| `cyclic(count, size = 4)` | a pattern in which each 4 bytes stand once, the same as that of pwntools and pwndbg |
| `cyclic_find(piece, size = 4)` | where a piece of it stands: an integer, or a string |
| `xor(data, key)` | with a key that repeats |
| `hexdump(data, from = 0)` | 16 bytes on each line |
| `hexdiff(one, other, from = 0)` | the same for two, with `-` and `+` where they differ. `""` when they do not |

An integer is as wide as its type. An `int` is refused, since nobody means its 8 bytes: write `u64(0x401136)` or `u32(..)`. A type of yours is a `Part` with a `put(&self, &mut List(u8), ctf.Order)`.

## ELF files

`ctf.Elf.parse(bytes)` reads a program or a library, of 32 or 64 bits and in both byte orders.

| On an `Elf` | |
|---|---|
| `symbol(name)`, `got(name)`, `plt(name)`, `section(name)` | its address, or an `ElfError` with the name that you probably meant |
| `base` | is added to every address. Set it to where a file with PIE was loaded: `libc.base = leak - libc.symbol("puts")?` |
| `find(what, code = False)`, `find_all(..)` | where these bytes are loaded, with `code` only where they can run |
| `read(address, count)` | the bytes there, an `Option(str)` |
| `strings(least = 4)` | a `Text` with `address` and `text` for each that people can read |
| `protections()` | `nx`, `pie`, `relro` and `canary` |
| `symbols`, `imports.got`, `imports.plt`, `sections()` | all of them, without the `base` |
| `cpu()`, `bits()`, `entry()` | what it is for, and where it starts |

A file whose names take over four times its own size is refused with `ElfError.LongNames`, where it used to be read into all the memory there is. A `match` on an `ElfError` needs an arm for it.

`plt` works for x86 and ARM of 64 bits. Names come from the table of sections, so a file without one has none.

Every name, in tests:

```test
use ctf
use std.io
use std.regex
use std.testing
use std.time

Name := (text: str) is ctf.Part {
    put := (&self, out: &mut List(u8), _order: ctf.Order) { out.push_str("<{self.text}>") }
}
digits := regex.new("(\\d+)\n")

test "a talk" {
    (here, there) := testing.pipe()
    mut io := ctf.over(here, ctf.Options(timeout = time.millisecond))
    there.write(&"hi\nname: 17\nab> ".bytes())?
    io.line()? == "hi"
    io.until(": ")? == "name"
    found := io.find(&digits)?
    found.get(1) == Some("17") and found.before == ""
    io.exact(1)? == "a" and io.held() == "b> "
    io.send_line("ann", after = "> ")?
    io.send(Name("x"))?
    there.read(99)? == "ann\n<x>".bytes()
    io.read() is Err(why) and why == ctf.Error.TimedOut(ctf.Wanted.Anything, time.millisecond, "")
    there.shutdown()?
    io.drain()? == "" and io.rest()? == "" and io.status()? == None
}
test "payloads" {
    ctf.flat([ctf.At(6), u16(1), "end"]) == "aaaaba\x01\x00end"
    ctf.pack(u32(0xDEADBEEF), .Big) == "\xDE\xAD\xBE\xEF"
    leak: u64 = ctf.unpack("\x10\x20\xFD\xFF\xFF\x7F")?
    leak == ctf.address("0x7ffffffd2010")?
    ctf.cyclic_find(u32(0x6161_6164)) == Some(12) and ctf.cyclic(16) == "aaaabaaacaaadaaa"
    ctf.xor("abc", "\x20") == "ABC"
    ctf.hexdump("hi") == "00000000  68 69                                             |hi|"
    ctf.hexdiff("hi", "hi") == ""
}
test "what is no ELF file" {
    ctf.Elf.parse("MZ".bytes()) == Err(ctf.ElfError.NotElf)
}
```

`snacc test` runs the tests of the parts, and `sh tests/server.sh snacc run tests` those with real programs, connections and files, which takes a C compiler. Programs at a terminal do not work on Windows. It uses nothing but `std`, and no `raw`.

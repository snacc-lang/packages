# redis

A client for Redis and Valkey that speaks the protocol itself: RESP3, and RESP2 for a server that does not know it. No hiredis, no `raw`. The pool, the errors and the way `System` gives the network are those of [`postgres`](../postgres/README.md).

```sh
snacc package add https://github.com/snacc-lang/packages --dir redis
```

```
use redis
use std.crypto.x509

User := (name: str, visits: int, nick: Option(str))

main := (sys: System) -> Result {
    roots := x509.Roots.system(&sys.fs)?
    client := redis.Client(&sys.net, &sys.tasks, &sys.random, &sys.clock, roots = Some(&roots))
    db := client.connect("rediss://:secret@cache.example:6380/0")?

    db.run(redis.set("greeting", "hello"))?
    greeting: Option(str) = db.run(redis.get("greeting"))?
    sys.stdout.print("{greeting}")

    // A record is a hash, a field for each of its own.
    _ = db.run(redis.hset_all("user:1", User("ann", 3, None)))?
    user: User = db.run(redis.hgetall("user:1"))?

    // Any other command, with the type of its answer.
    echo: str = db.run(redis.command(("ECHO", user.visits)))?
    for key in db.scan(pattern = "user:*") {
        name: str = key?
        sys.stdout.print("{name} {echo}")
    }
    Ok(())
}
```

## Commands

A command is a value that knows the type of its answer. `db.run` runs it, and so do a pool, a pipeline and a transaction. Typed ones exist for the usual commands on keys, strings, hashes, lists, sets, sorted sets, streams, scripts and `publish`. `redis.command` takes any other: a tuple, a list or `redis.Args`.

| snacc | as an argument | as an answer |
|---|---|---|
| `str`, `List(u8)` | its bytes | a string of any bytes |
| integers, `f32`, `f64`, `bool` | digits, `1` or `0` | a number, or a string of one |
| `uuid.Uuid` and other text types, `date.Date` | their text | the text, read |
| `redis.Json(T)` | JSON | JSON, read |
| `Option(T)` | refused: leave it out | nothing is `None` |
| `List(T)`, tuple | one argument each | a list or a set |
| record, `maps.Map` | names and values | a hash or a map, by name |
| `redis.Value` | | whatever comes |

A field that is missing gets its default, or `None`. A member that no field takes is an error, unless the record is marked `@redis.Unknown.Ignored`.

## Together

```
use redis

// All sent at once, and each answer has its type.
both := (db: &redis.Connection) -> Result((int, Option(str)), redis.Error) {
    mut pipe := db.pipeline()
    visits := pipe.add(redis.incr("visits"))
    // `get` does not say what it reads, so its place does.
    name: redis.Place(Option(str)) = pipe.add(redis.get("name"))
    answers := pipe.send()?
    Ok((answers.get(&visits)?, answers.get(&name)?))
}
// `WATCH`, `MULTI` and `EXEC`: nothing runs if a watched key changed, and then it is tried again.
withdraw := (db: &redis.Connection, amount: int) -> Result(bool, redis.Error) {
    while {
        mut tx := db.begin(watch = &["balance"])?
        balance: Option(int) = tx.run(redis.get("balance"))?
        if balance.or(0) < amount { return Ok(False) }
        _ = tx.add(redis.incr("balance", by = -amount))
        tx.commit() is {
            Ok(_) => return Ok(True)
            Err(why) => { if not why.is_busy() { return Err(why.copy()) } }
        }
    }
}
// Each task takes a loan, or lets the pool do it for one command.
shared := (client: &redis.Client, to: redis.Options) -> Result(int, redis.Error) {
    pool := client.pool(to, most = 20)
    pool.run(redis.incr("hits"))
}
// Published messages, on a connection of its own.
listen := (client: &redis.Client, to: redis.Options) -> Result((), redis.Error) {
    mut sub := client.subscriber(to)?
    sub.subscribe(&["news"])?
    while {
        sub.next(wait = Some(30_000_000_000)) is {
            Ok(Some(message)) => { _ = message.payload }
            // Nothing for a while: is the server still there?
            Ok(None) => sub.ping()?
            // What was published meanwhile is lost.
            Err(_) => sub.reconnect()?
        }
    }
}
```

Scripts are `redis.Script(source)`: `db.run(script.call(keys = ["k"], args = (1, 2)))` sends the hash, and the source when the server does not have it.

Streams: `xadd`, `xrange`, `xgroup_create`, `xreadgroup(.., wait = .For(time.second))`, `xack`, `xautoclaim`, `xpending`. An entry is a `redis.Entry(T)`: its id and its fields as a `T`.

## Rules

- A server on this machine is reached by its Unix socket with `redis://:secret@/?host=/run/valkey/valkey.sock`. The socket is a file, so the client needs `files = Some(&sys.fs)`, or the directory that it may look in.
- **Nothing is sent twice.** A command that failed with the connection may or may not have run, and only the program knows whether it may run again.
- **Nothing reconnects by itself.** A broken connection says so on every call. A pool throws it away and makes a new one. A subscriber has `reconnect`.
- **Every wait has an end,** 30 seconds unless `timeout` says otherwise. A command that waits in the server, such as `blpop`, adds its own wait. For a general command say so: `redis.command(.., wait = .Forever)`.
- **A timeout ends the connection,** since the answer may still come.
- **`redis://` is not encrypted,** and sends the password as it is. `rediss://` checks the certificate, and `Options()` has TLS on. There is no mode that encrypts without checking.
- **Over TLS a long pipeline or transaction goes in steps** of 16 KB of commands, each answered before the next. Redis 7.0 to 8.4 drops a TLS connection (`bad length` in its log) when commands arrive while it waits to write earlier answers. Valkey has this fixed. The price is a round trip a step, so commands larger than 16 KB go one by one. The same bug can close a TLS subscriber that falls far behind, which nothing on this side prevents.
- **A subscriber that waits for the server to confirm `subscribe` keeps at most `limits.reply` bytes of messages** that come meanwhile. Beyond that it is an error and the connection is gone, where it used to keep them all.
- **Commands that change what a connection is are refused:** `select` and `auth` (use `Options`), `multi` and `watch` (use `begin`), `subscribe` (use a subscriber), `monitor`, `reset`, `hello`.
- **A failed command inside a transaction does not undo the others.** The server has no rollback, so `commit` is `Error.Partial`.

## Errors

`redis.Error.Server(code, message)` is what the server refused, with its first word as `code`. No error repeats a key, a value or a password of the program, except where the server's own message does.

An address with an `@` beyond the one behind the user and password is refused, also in the query: write it `%40` there. Earlier versions took it.

```test
use redis

test "an address and an error" {
    options := redis.Options.parse("rediss://ann:secret@cache.example/2")?
    "{options}" == "ann at cache.example:6379"
    options.database == 2
    why := redis.Error.Server("WRONGTYPE", "Operation against a key holding the wrong kind of value")
    why.code() == "WRONGTYPE" and not why.is_busy()
    redis.Error.Conflict.is_busy()
}
```

## Not there

Cluster (`MOVED` and `ASK` come as server errors), sentinel, client side caching and sending the commands of many tasks down one connection.

## Tests

`snacc test redis` needs no server: it has a small one in memory. With Valkey or Redis installed, this starts a server of its own, runs the rest against it, also through a proxy that cuts connections and holds answers back, and removes it:

```sh
sh redis/tests/server.sh snacc run redis/tests/main.sn
```

`SERVER` names the program of the server when it is not in the path. `sh redis/tests/server.sh sh redis/bench/run.sh` compares with go-redis.

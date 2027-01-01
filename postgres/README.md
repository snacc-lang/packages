# postgres

A PostgreSQL client for snacc that speaks the protocol itself. No libpq, no `raw`.

```sh
snacc package add https://github.com/snacc-lang/packages --dir postgres
```

```
use postgres
use std.crypto.x509

Person := (id: int, name: str, nick: Option(str))

main := (sys: System) -> Result {
    roots := x509.Roots.system(&sys.fs)?
    client := postgres.Client(&sys.net, &sys.tasks, &sys.random, &sys.clock, roots = Some(&roots))
    db := client.connect("postgres://ann:secret@db.example/shop")?

    // Values go beside the statement, never into its text.
    people: List(Person) = db.all("select id, name, nick from person where id > $1", &10)?
    for person in &people { sys.stdout.print("{person.name}") }

    mut tx := db.begin()?
    _ = db.exec("update person set nick = $2 where id = $1", &(1, "al"))?
    tx.commit()?
    Ok(())
}
```

## What there is

| | |
|---|---|
| `client.connect(address)`, `client.open(options)` | a `Connection` |
| `client.pool(options, most = 10)` | a `Pool` that tasks share |
| `exec(sql, &params)` | how many rows changed |
| `all`, `get`, `one` | all rows, at most one, exactly one |
| `rows(sql, params)` | one by one as they come: `for row in rows { person := row? }` |
| `run(script)` | several statements, no values |
| `prepare(sql)`, `postgres.query(sql)` | a statement that is kept, or typed |
| `pipeline()` | `add`, then `run` or `send` |
| `begin(isolation, write)` | a transaction; inside of one, a savepoint |
| `copy_in(sql, &reader)`, `copy_out(sql, &writer)` | `copy` as a stream |
| `listen`, `notify`, `notification(wait)` | notifications |
| `cancel()` | from another task, stops what runs |

Parameters are one value or a tuple, by place: `&7`, `&(7, "a")`. A row is a value (one column), a tuple (by place) or a record (by name). Every prepared statement is kept, up to `Limits.statements`.

## Values

| snacc | PostgreSQL |
|---|---|
| `int` and other integers, `f32`, `f64` | `int2`, `int4`, `int8`, `float4`, `float8` |
| `bool`, `List(u8)` | `bool`, `bytea` |
| `str` | text, and the written form of any other type |
| `big.Decimal` | `numeric` |
| `date.Date` | `timestamp`, `timestamptz`, `date` |
| `uuid.Uuid` | `uuid` |
| `postgres.Json(T)` | `json`, `jsonb` |
| `List(T)` | arrays of these, one dimension |
| a variant without fields | an `enum` |
| `Option(T)` | NULL |
| `postgres.Value` | whatever comes |

`str` takes no `numeric`, `uuid` or time as a column: write `total::text`. Times are kept to the microsecond.

## Rules

- A server on this machine is reached by its Unix socket with `postgres://ann@/shop?host=/run/postgresql`. The socket is a file, so the client needs `files = Some(&sys.fs)`, or the directory that it may look in.
- **TLS is on, and the certificate is checked.** Give the client the roots that vouch for the server. `tls = .Off` (`sslmode=disable`) turns TLS off; there is no mode that encrypts without checking.
- **Passwords go by SCRAM-SHA-256**, bound to the certificate where the server offers it. MD5 is refused, and so is a server that asks for the password as it is unless you say `cleartext = True`.
- **One call at a time.** While rows are read or a pipeline is answered, another call is `Error.Busy`.
- **A pipeline reads each answer to its end**, also one that cannot be taken as asked, such as `exec` on a statement with rows: that statement ran, and so do the others. `run` refuses statements with rows before it sends anything, where it used to send them first. A `copy from stdin` in a pipeline closes the connection, and none of its statements is done.
- **A transaction that is dropped is rolled back.** Commit with `commit`.
- **Nothing reconnects by itself.** After a broken connection every call says so. A pool throws it away and makes a new one.
- **A pool keeps what a session set.** `set` and `listen` stay for whoever comes next.
- **Every wait has an end,** 30 seconds unless `timeout` says otherwise. The server is then told to cancel.
- The password is sent as its bytes, without the normalisation (SASLprep) that libpq applies to some non-ASCII ones.

## Errors

An address with an `@` beyond the one behind the user and password is refused, also in the query: write it `%40` there. Earlier versions took it.

What the server refuses is `Error.Server(report)`, with `code` (the SQLSTATE), `message`, `detail`, `hint`, `constraint` and the place in the statement. Printed, it looks like a compiler error:

```test
use postgres

test "an error shows its place" {
    report := postgres.Report(
        severity = "ERROR"
        code = "42703"
        message = "column \"nmae\" does not exist"
        at = Some(8)
        sql = "select nmae from person"
    )
    "{report}" == "query:1:8: column \"nmae\" does not exist [42703]\n  1 | select nmae from person\n    |        ^^^^"
}
```

No error repeats a value or a password of the program, so it can go into a log. The one place to think about is what the server says itself: the `detail` of a broken constraint names the values of the row. A `pool` with no connection to lend gives `Error.Exhausted`.

A statement that is written once can be checked while compiling, as far as the number of its parameters goes:

```test
use postgres

Person := (id: int, name: str)
by_name: postgres.Query(str, Person) = postgres.query("select id, name from person where name = $1")

test "a typed statement and an address" {
    by_name.sql().len() > 0
    options := postgres.Options.parse("postgres://ann:secret@db.example/shop")?
    "{options}" == "ann at db.example:5432"
}
```

## Tests

`snacc test postgres` needs no server: it replays bytes of one and plays false ones. With PostgreSQL installed, this starts a server of its own, runs the rest and removes it:

```sh
sh postgres/tests/server.sh snacc run postgres/tests/main.sn
```

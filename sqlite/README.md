# sqlite

SQLite for snacc, through the library that the system has.

**It needs SQLite 3.38 or newer.** Debian 11 (3.34), Ubuntu 22.04 (3.37) and RHEL 9 with its rebuilds (3.34) have an older one, as have all before them: there a program that uses this does not start.

- A database is opened below a `fs.Dir`, and stays there.
- Values go in as parameters, never as text, and rows come out as your types.
- Statements, transactions, blobs and backups end when they are dropped, and the compiler does not let one outlive its database.

```sh
snacc package add https://github.com/snacc-lang/packages --dir sqlite
```

It calls C, so its line needs `raw = True` in your `package.sn`.

## The library
| System | What is loaded | If it is missing |
|---|---|---|
| Linux | `libsqlite3.so.0`, which nearly every system has | `apt install libsqlite3-0`, `dnf install sqlite-libs`, `apk add sqlite-libs` |
| macOS | `/usr/lib/libsqlite3.dylib` | it comes with the system |
| Windows | `winsqlite3.dll` | it comes with Windows 10 and later |

A program asks for it when it starts, so one that cannot be found is named by the system's loader before `main`. On a SQLite below 3.38 the loader misses `sqlite3_error_offset`. On Windows the version is the one that its updates brought.

## Use it
```
use sqlite

Person := (id: int, name: str, age: Option(int))

main := (sys: System) -> Result {
    db := sqlite.memory()?
    db.run("create table person(id integer primary key, name text not null, age integer)")?
    _ = db.exec("insert into person(name, age) values(?, ?)", ("ada", 36))?
    _ = db.exec("insert into person(name) values(:name)", (name = "bob"))?
    grown: List(Person) = db.all("select * from person where age > ?", 30)?
    sys.stdout.print("{grown}")
    Ok(())
}
```
```output
[Person(id = 1, name = "ada", age = Some(36))]
```

A file is opened below a directory:

```
use sqlite

main := (sys: System) -> Result {
    temp := sys.fs.temp_dir(".")?
    db := sqlite.open(temp.dir(), "app.db")?
    db.run("create table note(body text); insert into note values('hi')")?
    notes: List(str) = db.all("select body from note")?
    sys.stdout.print("{notes}")
    Ok(())
}
```
```output
["hi"]
```

## Asking
| Call | Gives |
|---|---|
| `db.exec(sql, params)` | how many rows an `insert`, `update` or `delete` changed |
| `db.all(sql, params)` | all rows |
| `db.get(sql, params)` | an `Option`: more than one row is an error |
| `db.one(sql, params)` | the one row |
| `db.rows(sql, params)` | the rows one by one, each a `Result`, for `for` |
| `db.run(script)` | all statements of a script, with no values |
| `db.prepare(sql)` | a `Statement` with `exec`, `all`, `get`, `one` and `rows` |
| `db.last_id()` | the id of the row inserted last |

One statement is one call: `exec` refuses a second one behind a `;`. The last 32 statements are kept, so calling the same SQL again does not prepare it again.

**Parameters** are one value (`?`), a tuple or a list by place, or a record by name (`:name`, `@name`, `$name`). Every parameter needs a value and every field a parameter.

**Rows** are one value for one column, a tuple by place, or a record by the names of the columns, where `@record.Key` gives another name, a default or an `Option` covers a column that is not there, and `@record.Ignored` lets further columns be.

| snacc | SQL |
|---|---|
| integers, `bool` (0 or 1) | `INTEGER`, checked against the range |
| `f32`, `f64` | `REAL`; a NaN is refused, SQLite would make `NULL` of it |
| `str`, `List(u8)` | `TEXT`, `BLOB` |
| `None`, `Some` | `NULL`, the value |
| a variant type without fields | its name as `TEXT` |
| a type marked `@record.Text` | what its `str` gives |
| `sqlite.Value` | whatever is there |
| `sqlite.Zeros(n)` | a blob of `n` bytes of 0, as a parameter |

## Queries with types
A `sqlite.Query(P, R)` has the types of its parameters and rows. **For a constant the parameters are compared with `P` while compiling**, so a wrong number or name does not build. What the columns are is only known to the database.

```
use sqlite

older: sqlite.Query((int,), str) = sqlite.query("select name from person where age > ?")

main := (sys: System) -> Result {
    db := sqlite.memory()?
    db.run("create table person(name, age); insert into person values('ada', 36)")?
    sys.stdout.print("{older.all(&db, (30,))?}")
    Ok(())
}
```
```output
["ada"]
```

## Transactions
`db.begin()` takes the lock for writing at once, or say `.Deferred` or `.Exclusive`. It is rolled back when it is dropped without `commit`. Inside of one, `begin` makes a savepoint.

```parts
add := (db: &sqlite.Database, names: &List(str)) -> Result((), sqlite.Error) {
    mut tx := db.begin()?
    for name in names { _ = db.exec("insert into person(name) values(?)", name)? }
    tx.commit()
}
```

## Blobs, backup and functions
- `db.blob(table, column, row, write = True)` has `len`, `read(at, count)`, `write(at, bytes)`, `move_to(row)` and `close`. Its length is fixed: make room with `sqlite.Zeros`. After `close`, `len` is 0 and the rest say that the blob is closed. Outside of a transaction, `close` is where a write is committed, and only it says when that failed.
- `db.backup(&mut other)` gives a `Backup` with `step(pages = -1)`, `remaining` and `pages`. `other` cannot be used until the backup is dropped, so it has to be `mut`, which earlier versions did not ask for.
- `db.add_function(name, value)` takes a value of any type with `call: (&self, args: &List(sqlite.Value)) -> Result(sqlite.Value, str)`, and `add_aggregate` one with `start`, `step` and `end`. What the function needs it holds in its fields. A view or trigger of the file cannot call it.

```parts
Double := (by: int) {
    call := (&self, args: &List(sqlite.Value)) -> Result(sqlite.Value, str) {
        args.len() == 1 and args[0] is Int(n) => Ok(sqlite.Value.Int(n * self.by))
        Err("times takes one number")
    }
}
```

## Errors
`sqlite.Error` says what SQLite said, with the extended result code and the line of the SQL with a mark below the place. `is_busy()` and `is_constraint()` are what a program usually asks.

## What a directory lends
The path to the file is resolved by the system below the `Dir`, and no `..` or link leads out of it. The database and its `-journal`, `-wal` and `-shm` have to be plain files. SQL cannot open other files: `ATTACH` and `VACUUM INTO` are refused, and extensions cannot be loaded.

Beyond this:
- SQLite opens by path. Whoever can rename the directory or swap files in it while it is used can send a database elsewhere. Do not lend a directory that somebody else can write.
- SQLite puts large sorts into the temporary directory of the system, in files that are gone at once.
- A hard link is a plain file.

## Defaults
`sqlite.Options(wait = 5 * time.second, keys = True, wal = False, write = True, create = True)`.

- `keys`: `references` is enforced. SQLite leaves it off only for old programs, and a rule that is declared and not held is a silent failure.
- `wal`: a log beside the file, so that readers do not wait for the writer. It stays with the file, which is why you ask for it. Not for network file systems.
- A name in `"` is a name, never a string, and SQL cannot damage the file (`DEFENSIVE`).

## Tasks
A connection can be moved to a task, and tasks can also share one: each call is whole. A transaction belongs to its connection, so **give each task its own** when they use transactions. Writers take turns, and wait for `wait` before an error with `is_busy()`.

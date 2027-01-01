# tzdata

The IANA time zone database inside of your program. Windows has no zone files that `std.date.zones` could read, and neither does a container without anything in it.

```sh
snacc package add https://github.com/snacc-lang/packages --dir tzdata
```

```
use std.date
use tzdata

main := (sys: System) {
    Some(zurich) := tzdata.zone(&"Europe/Zurich") else => panic("no such zone")
    sys.stdout.print("{zurich.at(sys.clock.now())}")
}
```

| | |
|---|---|
| `tzdata.zone(&name)` | `Option(zones.Zone)`, as [`std.date.zones`](https://snacc.bar/manual/library/time/zones) has it. Old names such as `Asia/Calcutta` work too |
| `tzdata.canonical(&name)` | the name that the database prefers, `Asia/Kolkata` for that one |
| `tzdata.names()` | all names, sorted |
| `tzdata.version()` | the release of the database, like `2026f` |

- **Clocks change when governments say so**, several times a year. Your program knows what was known in its version of this package. Where the system has zone files, those are usually newer: try `zones.open` first.
- The zone of the system is `tzdata.zone(&zones.system_name(&sys.fs, &sys.env)?)`, also on Windows.
- The package is one text, `tzdata.zi`, just as it is published, and a zone is worked out from it when you ask. That takes well under a millisecond, but keep the zone if you need it often.

Every name, in one test:

```test
use std.date
use tzdata

test "tzdata" {
    Some(india) := tzdata.zone(&"Asia/Calcutta") else => panic("no such zone")
    india.at(date.Date(2026, 7, 1).unix().or(0)).str() == "2026-07-01T05:30:00+05:30"
    tzdata.canonical(&"Asia/Calcutta") == Some("Asia/Kolkata")
    tzdata.names().len() > 500 and tzdata.version().len() == 5
}
```

## To a newer release

Replace `tzdata.zi` by the one from [data.iana.org](https://data.iana.org/time-zones/data/tzdata.zi) and run the tests.

## License

[Boost Software License 1.0](LICENSE). `tzdata.zi` is in the public domain.

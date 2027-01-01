#!/bin/sh
# run.sh PORT WORK BIN, as `tests/server.sh sh bench/run.sh` gives them: builds both programs and
# runs each three times, with TLS and without. SNACC names the compiler. Times are milliseconds.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
"${SNACC:-snacc}" build "$here/main.sn" -o "$out/snacc-bench"
cp "$here/pgx.go" "$out/main.go"
(cd "$out" && go mod init bench && go mod tidy && go build -o pgx-bench) >/dev/null 2>&1
for mode in plain tls; do
    for round in 1 2 3; do
        for who in snacc pgx; do
            # The client's own CPU time, which says more than the wall clock on a busy machine.
            /usr/bin/time -o "$out/cpu" -f "cpu-of-all-ms %U %S" "$out/$who-bench" "$1" "$2" "$mode" |
                sed "s/^/$mode $round $who /"
            awk -v head="$mode $round $who" '{ printf "%s %s %d\n", head, $1, ($2 + $3) * 1000 }' "$out/cpu"
        done
    done
done

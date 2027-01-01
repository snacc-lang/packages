#!/bin/sh
# run.sh PORT TLSPORT WORK SERVER, as `tests/server.sh sh bench/run.sh` gives them: builds both
# programs and runs each three times. SNACC names the compiler. go-redis comes from the Go proxy.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
"${SNACC:-snacc}" build "$here/main.sn" -o "$out/snacc-bench"
cp "$here/goredis.go" "$out/main.go"
(cd "$out" && go mod init bench && go mod tidy && go build -o go-bench) >/dev/null 2>&1
address="redis://:correct%20horse@127.0.0.1:$1"
for round in 1 2 3; do
    for who in snacc go; do
        # The client's own CPU time, which says more than the wall clock on a busy machine.
        /usr/bin/time -o "$out/cpu" -f "cpu %U %S rss %M" "$out/$who-bench" "$address" |
            sed "s/^/$round $who /"
        sed "s/^/$round $who /" "$out/cpu"
    done
done

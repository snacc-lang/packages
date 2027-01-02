#!/bin/sh
# Runs the cases of a package in snacc and then in Rust, and prints both: `sh bench/run.sh yaml`.
# The compiler is the `snacc` on the PATH, or $SNACC.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
name=$1
shift
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"${SNACC:-snacc}" run "$here/../$name/bench" -- "$work" "$@" > "$work/ours"
cargo run -q --release --manifest-path "$here/../$name/bench/rust/Cargo.toml" -- "$work" "$work/ours" "$@"

#!/bin/sh
# run.sh builds this package's program and the one of ratatui and runs each three times in a
# terminal of 200 by 60. SNACC names the compiler. Needs cargo. Times are medians per frame.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
"${SNACC:-snacc}" build "$here" -o "$out/tui-bench"
mkdir -p "$out/rat/src"
cp "$here/ratatui.rs" "$out/rat/src/main.rs"
cat > "$out/rat/Cargo.toml" <<'TOML'
[package]
name = "rat"
version = "0.1.0"
edition = "2021"

[dependencies]
ratatui = "=0.30.2"

[profile.release]
lto = true
codegen-units = 1
TOML
(cd "$out/rat" && cargo build --release --quiet)
"$out/tui-bench" "$out/rat/target/release/rat"

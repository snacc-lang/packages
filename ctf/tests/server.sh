#!/bin/sh
# server.sh SNACC COMMAND [ARGS]: builds the challenges of the examples and some more programs with
# the C compiler, notes what binutils say of each, runs the command with the directory of all that
# behind its arguments, and then both examples. CC names the compiler, `cc` otherwise.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
cc=${CC:-cc}
command -v "$cc" > /dev/null || { echo "no C compiler in the path: install one or set CC" >&2; exit 1; }
work=$(mktemp -d)
service=
stop() {
    [ -z "$service" ] || kill "$service" 2>/dev/null || :
    rm -r "$work"
}
trap stop EXIT
trap 'exit 143' TERM INT HUP

# note NAME PREFIX: what the tools of this prefix say of a file.
note() {
    file=$work/$1.elf
    nm "$file" | awk 'NF == 3 && $2 ~ /[TtWwDdBbRrVi]/ { sub(/@.*/, "", $3); print $1, $3 }' \
        > "$work/$1.symbols"
    # The words of calls first, as `Elf.got` takes them.
    for kind in JUMP_SLOT GLOB_DAT; do
        readelf -rW "$file" | awk -v kind=$kind '$3 ~ kind { sub(/@.*/, "", $5); print $1, $5 }'
    done > "$work/$1.got"
    "$2objdump" -d "$file" | sed -n 's/^0*\([0-9a-f]*\) <\(.*\)@plt>:$/\1 \2/p' > "$work/$1.plt"
}

overflow=$here/examples/overflow/overflow.c
"$cc" -O1 -no-pie -fno-stack-protector "$overflow" -o "$work/plain.elf"
note plain ""
"$cc" -O1 -fPIE -pie -fstack-protector-all -Wl,-z,relro,-z,now "$overflow" -o "$work/hard.elf"
note hard ""
"$cc" -O1 -fPIE -pie -fno-stack-protector -Wl,-z,lazy,-z,norelro,-z,execstack "$overflow" \
    -o "$work/soft.elf" 2> /dev/null
note soft ""
# A library, here and for other processors where there is a compiler for them.
cat > "$work/small.c" <<'C'
extern int first(int), second(int);
extern int shared;
int answer = 42;
int both(int n) { return first(n) + second(n) + shared; }
C
small="-O1 -nostdlib -shared -fPIC -Wl,-z,lazy"
"$cc" $small "$work/small.c" -o "$work/small.elf"
note small ""
if [ "$(uname -m)" = x86_64 ]; then
    "$cc" $small -fcf-protection -Wl,-z,ibtplt "$work/small.c" -o "$work/tracked.elf"
    note tracked ""
    if "$cc" -m32 $small "$work/small.c" -o "$work/narrow.elf" 2> /dev/null; then note narrow ""; fi
fi
if command -v aarch64-linux-gnu-gcc > /dev/null; then
    aarch64-linux-gnu-gcc $small "$work/small.c" -o "$work/arm.elf"
    note arm aarch64-linux-gnu-
    aarch64-linux-gnu-gcc $small -mbranch-protection=standard -Wl,-z,force-bti "$work/small.c" \
        -o "$work/marked.elf" 2> /dev/null
    note marked aarch64-linux-gnu-
fi

"$cc" -O1 "$here/examples/guess/guess.c" -o "$work/guess"
"$@" "$work"

export FLAG='flag{this one}'
said=$("$1" run "$here/examples/overflow" "$work/plain.elf")
case $said in *"$FLAG") ;; *) echo "the example overflow: $said" >&2; exit 1 ;; esac
# A pipe that is read once says when the service listens.
mkfifo "$work/port"
"$work/guess" > "$work/port" &
service=$!
read -r _ port < "$work/port"
said=$("$1" run "$here/examples/guess" "$port")
case $said in "the flag is $FLAG"*) ;; *) echo "the example guess: $said" >&2; exit 1 ;; esac
echo "both examples: done"

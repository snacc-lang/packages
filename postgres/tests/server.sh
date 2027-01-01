#!/bin/sh
# server.sh COMMAND [ARGS]: starts a PostgreSQL server of its own with certificates and one user for
# each way to sign in, runs the command with where to find it behind its arguments (port, work
# directory, directory of the server's programs), and stops the server.
set -eu
bin=${PGBIN:-$(ls -d /usr/lib/postgresql/*/bin 2>/dev/null | sort -V | tail -1)}
[ -x "$bin/initdb" ] || bin=$(dirname "$(command -v initdb)")
work=$(mktemp -d)
port=${PGPORT_OWN:-$((20000 + $$ % 20000))}
stop() {
    "$bin/pg_ctl" -D "$work/data" -m immediate stop >/dev/null 2>&1 || :
    rm -r "$work"
}
trap stop EXIT
trap 'exit 143' TERM INT HUP

# A root, and a certificate that it signed for this machine; another root that signed nothing.
root() {
    openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 3 \
        -keyout "$work/$1.key" -out "$work/$1.pem" -subj "/CN=$1" \
        -addext basicConstraints=critical,CA:TRUE -addext keyUsage=critical,keyCertSign 2>/dev/null
}
root ca
root other
openssl req -newkey rsa:2048 -nodes -keyout "$work/server.key" -out "$work/server.csr" \
    -subj /CN=localhost 2>/dev/null
printf 'subjectAltName=DNS:localhost\nextendedKeyUsage=serverAuth\nbasicConstraints=CA:FALSE\n' \
    > "$work/ext"
openssl x509 -req -in "$work/server.csr" -CA "$work/ca.pem" -CAkey "$work/ca.key" -days 2 \
    -extfile "$work/ext" -out "$work/server.pem" -set_serial 7 2>/dev/null
chmod 600 "$work/server.key"

"$bin/initdb" -D "$work/data" -U admin -A trust -E UTF8 --no-locale >/dev/null
cat >> "$work/data/postgresql.conf" <<CONF
port = $port
listen_addresses = '127.0.0.1'
unix_socket_directories = '$work'
ssl = on
ssl_cert_file = '$work/server.pem'
ssl_key_file = '$work/server.key'
max_connections = 100
fsync = ${PGFSYNC:-off}
CONF
cat > "$work/data/pg_hba.conf" <<HBA
local all admin trust
local all all scram-sha-256
host all admin 127.0.0.1/32 trust
host all trudy 127.0.0.1/32 trust
host all carl 127.0.0.1/32 password
host all mona 127.0.0.1/32 md5
host all all 127.0.0.1/32 scram-sha-256
HBA
"$bin/pg_ctl" -D "$work/data" -l "$work/log" -w start >/dev/null || { cat "$work/log"; exit 1; }
"$bin/psql" -q -h "$work" -p "$port" -U admin -d postgres -v ON_ERROR_STOP=1 <<SQL
create user ann password 'correct horse';
create user carl password 'correct horse';
set password_encryption = 'md5';
create user mona password 'correct horse';
create user trudy;
create database shop owner ann;
SQL
code=0
"$@" "$port" "$work" "$bin" || code=$?
exit $code

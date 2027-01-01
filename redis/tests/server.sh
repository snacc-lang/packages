#!/bin/sh
# server.sh COMMAND [ARGS]: starts a Valkey or Redis server of its own with a password, a second
# user, TLS and a Unix socket, runs the command with where to find it behind its arguments (plain
# port, TLS port, work directory, program of the server), and stops the server. SERVER names the
# program, `valkey-server` or `redis-server` from the path otherwise.
set -eu
server=${SERVER:-$(command -v valkey-server || command -v redis-server || :)}
[ -n "$server" ] || { echo "no valkey-server and no redis-server in the path: install one or set SERVER" >&2; exit 1; }
work=$(mktemp -d)
port=${PORT_OWN:-$((20000 + $$ % 20000))}
secure=$((port + 20000))
stop() {
    [ ! -f "$work/pid" ] || kill "$(cat "$work/pid")" 2>/dev/null || :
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

cat > "$work/conf" <<CONF
port $port
tls-port $secure
bind 127.0.0.1
unixsocket $work/socket
tls-cert-file $work/server.pem
tls-key-file $work/server.key
tls-ca-cert-file $work/ca.pem
tls-auth-clients no
requirepass "correct horse"
user ann on >battery ~* &* +@all
save ""
appendonly no
daemonize yes
pidfile $work/pid
logfile $work/log
dir $work
CONF
"$server" "$work/conf"
tries=0
until [ -S "$work/socket" ] && [ -f "$work/pid" ]; do
    tries=$((tries + 1))
    [ $tries -lt 100 ] || { cat "$work/log"; exit 1; }
    sleep 0.1
done
code=0
"$@" "$port" "$secure" "$work" "$server" || code=$?
exit $code

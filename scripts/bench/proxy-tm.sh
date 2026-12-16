#!/bin/bash
# SOCKS5 and HTTP CONNECT proxies for real (ADR 0013), with the test machine:
#
#   scripts/bench/proxy-tm.sh [LOG]
#
#  - SOCKS5: `ssh -D` from here to the test machine; the proxy's way out is
#    the test machine;
#  - HTTP CONNECT: tinyproxy run as the test user in a folder of its home,
#    only on 127.0.0.1 there, with Basic authentication, reached through
#    `ssh -L` (never open to the network). It is not installed: the package is
#    downloaded (`apt-get download tinyproxy-bin`, no root) and unpacked into the folder;
#  - the server is `localhost:22`, resolved by the proxy: through the proxy
#    it is the test machine's sshd (its host key is the only one known), so a
#    name resolved here would fail the key check;
#  - the panel's way (rolid-ssh, the example proxy_probe) and the terminal's
#    (ssh with this program as the relay, `rolidscp --proxy-relay`);
#  - afterwards everything is deleted and nothing may be left in /tmp or
#    /var/tmp of the test machine.
#
# The test machine comes from the ignored internal/testmachine.env (TM_HOST,
# TM_USER, TM_KEY, optional TM_PORT, TM_KNOWN_HOSTS). The log (default
# internal/mereni/<version>/proxy-tm.log) ends with "RESULT: OK" when every
# step passed.
set -uo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
. "$ROOT/scripts/bench/free-space.sh"
need_free_space "$ROOT"
cd "$ROOT"
VER=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
LOG=${1:-internal/mereni/$VER/proxy-tm.log}
mkdir -p "$(dirname "$LOG")"
exec > >(tee "$LOG") 2>&1

W=$(mktemp -d "${TMPDIR:-/tmp}/rolid-proxy.XXXXXX")
STEP=start
REMOTE_DIR=
PIDS=()
FAILS=0
CARGO=${CARGO:-$HOME/.cargo/bin/cargo}
note() { STEP=$1; echo; echo "== $(date '+%F %T') $*"; }
check() { # label expected-substring command...
    local label=$1 want=$2; shift 2
    local out; out=$("$@" 2>&1 </dev/null)
    if grep -q -- "$want" <<<"$out"; then echo "ok   $label: $(tail -1 <<<"$out")"
    else echo "FAIL $label: $out"; FAILS=$((FAILS + 1)); fi
}
R() { ssh "${OPTS[@]}" "$TM_USER@$TM_HOST" "$@"; }
leftovers() { R 'find /tmp /var/tmp -maxdepth 1 -mindepth 1 -user "$(id -un)" 2>/dev/null | sort'; }
finish() {
    local rc=$1
    trap - EXIT
    STEP=cleanup
    echo; echo "== $(date '+%F %T') cleanup"
    # Only the processes started here, by their saved PIDs.
    for p in "${PIDS[@]}"; do kill "$p" 2>/dev/null; wait "$p" 2>/dev/null; done
    if [ -n "$REMOTE_DIR" ]; then
        R "p=\$(cat '$REMOTE_DIR/tinyproxy.pid' 2>/dev/null) && [ -n \"\$p\" ] && kill \"\$p\"; sleep 0.5; rm -rf -- '$REMOTE_DIR'" \
            && echo "deleted the folder on the test machine" || { echo "could not delete the folder"; rc=1; }
        if R "test -e '$REMOTE_DIR'"; then echo "the folder is still there"; rc=1; fi
        if [ -n "${BEFORE+x}" ]; then
            NEW=$(comm -13 <(echo "$BEFORE") <(leftovers) | sed '/^$/d')
            if [ -n "$NEW" ]; then echo "left outside the test folder:"; echo "$NEW"; rc=1
            else echo "nothing left outside the test folder"; fi
        fi
    fi
    rm -rf "$W"
    echo
    [ "$FAILS" = 0 ] || rc=1
    if [ "$rc" = 0 ]; then echo "RESULT: OK"; else echo "RESULT: FAILED ($FAILS checks failed; last step $STEP)"; fi
    exit "$rc"
}
trap 'finish 1' EXIT
free_port() { python3 -I -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])'; }

echo "proxy-tm $VER, checked out: $(git rev-parse --short HEAD)"
note settings "the test machine"
# shellcheck disable=SC1091
source internal/testmachine.env
: "${TM_HOST:?}" "${TM_USER:?}" "${TM_KEY:?}"
KH=${TM_KNOWN_HOSTS:-$W/known_hosts}
[ -n "${TM_KNOWN_HOSTS:-}" ] || ssh-keygen -F "$TM_HOST" -f ~/.ssh/known_hosts | grep -v '^#' > "$KH" || true
[ -s "$KH" ] || { echo "no known host key of the test machine"; finish 1; }
OPTS=(-i "$TM_KEY" -o UserKnownHostsFile="$KH" -o StrictHostKeyChecking=yes -o BatchMode=yes -o ConnectTimeout=15 -p "${TM_PORT:-22}")
R true || { echo "cannot reach the test machine"; finish 1; }

note build "the program and the probe"
"$CARGO" build -q -p rolidscp -p rolid-ssh --example proxy_probe || finish 1
BIN=$ROOT/target/debug/rolidscp
PROBE=$ROOT/target/debug/examples/proxy_probe

note tinyproxy "tinyproxy as the test user, in its own folder"
BEFORE=$(leftovers) || finish 1
REMOTE_DIR=$(R 'mktemp -d "$HOME/rolid-proxy.XXXXXX"') || finish 1
PT=$(R 'python3 -I -c "import socket; s = socket.socket(); s.bind((\"127.0.0.1\", 0)); print(s.getsockname()[1])"')
PW=$(head -c 12 /dev/urandom | base64 | tr -d '/+=')
R "set -e; cd '$REMOTE_DIR'; export TMPDIR='$REMOTE_DIR'
   apt-get download tinyproxy-bin >/dev/null 2>&1
   dpkg-deb -x tinyproxy-bin_*.deb root
   printf 'Port $PT\nListen 127.0.0.1\nTimeout 60\nMaxClients 10\nAllow 127.0.0.1\nBasicAuth alex $PW\nConnectPort 22\nLogFile \"$REMOTE_DIR/tinyproxy.log\"\nLogLevel Info\nPidFile \"$REMOTE_DIR/tinyproxy.pid\"\n' > tinyproxy.conf
   root/usr/bin/tinyproxy -c tinyproxy.conf
   for i in \$(seq 50); do [ -s tinyproxy.pid ] && break; sleep 0.1; done
   test -s tinyproxy.pid && echo \"tinyproxy \$(root/usr/bin/tinyproxy -v 2>&1 | head -1) on 127.0.0.1:$PT\"" || finish 1

note tunnels "ssh -D (SOCKS5) and ssh -L (to tinyproxy)"
PD=$(free_port); PL=$(free_port)
ssh "${OPTS[@]}" -N -o ExitOnForwardFailure=yes -D "127.0.0.1:$PD" -L "127.0.0.1:$PL:127.0.0.1:$PT" "$TM_USER@$TM_HOST" &
PIDS+=($!)
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PD") 2>/dev/null && (exec 3<>"/dev/tcp/127.0.0.1/$PL") 2>/dev/null && break; sleep 0.1; done
echo "SOCKS5 on 127.0.0.1:$PD, tinyproxy on 127.0.0.1:$PL"

# The server: localhost:22 as the test machine sees it; only its key is known.
SKH=$W/server_known_hosts
R 'ssh-keyscan -t ed25519,ecdsa,rsa localhost 2>/dev/null' > "$SKH"
[ -s "$SKH" ] || { echo "no host key of the test machine's sshd"; finish 1; }
SERVER=$TM_USER@localhost:22

note panel "the panel's way (rolid-ssh)"
check "SOCKS5 via ssh -D, name resolved there" "RESULT: OK" "$PROBE" socks5 127.0.0.1 "$PD" "$SERVER" "$TM_KEY" "$SKH"
check "HTTP CONNECT via tinyproxy with Basic" "RESULT: OK" env PROXY_USER=alex PROXY_PASSWORD="$PW" "$PROBE" http 127.0.0.1 "$PL" "$SERVER" "$TM_KEY" "$SKH"
check "HTTP CONNECT, wrong password: refused, said" "refused the user name or password" env PROXY_USER=alex PROXY_PASSWORD=wrong "$PROBE" http 127.0.0.1 "$PL" "$SERVER" "$TM_KEY" "$SKH"
check "HTTP CONNECT, no password: refused, said" "refused the user name or password" "$PROBE" http 127.0.0.1 "$PL" "$SERVER" "$TM_KEY" "$SKH"
if (exec 3<>/dev/tcp/127.0.0.1/22) 2>/dev/null; then
    check "without the proxy localhost is this computer: its key is refused" "RESULT: FAILED.*key" "$PROBE" none - 0 "$SERVER" "$TM_KEY" "$SKH"
else
    check "without the proxy localhost is this computer: no server there" "RESULT: FAILED" "$PROBE" none - 0 "$SERVER" "$TM_KEY" "$SKH"
fi

# 0.9.3 (ADR 0025): a saved server whose first way (directly, a refused
# port) fails at once and whose second way goes through the proxy.
DEAD=$(free_port)
check "two ways: the first refused, the second through SOCKS5" "RESULT: OK in [0-9]* ms by way 2" env PROBE_DEAD_FIRST_WAY="$DEAD" "$PROBE" socks5 127.0.0.1 "$PD" "$SERVER" "$TM_KEY" "$SKH"
check "two ways: the first refused, the second through HTTP CONNECT" "RESULT: OK in [0-9]* ms by way 2" env PROBE_DEAD_FIRST_WAY="$DEAD" PROXY_USER=alex PROXY_PASSWORD="$PW" "$PROBE" http 127.0.0.1 "$PL" "$SERVER" "$TM_KEY" "$SKH"

note terminal "the terminal's way (ssh with rolidscp --proxy-relay)"
export HOME=$W/home XDG_CONFIG_HOME=$W/home/.config XDG_DATA_HOME=$W/home/.local/share XDG_STATE_HOME=$W/home/.local/state XDG_CACHE_HOME=$W/home/.cache
mkdir -p "$HOME"
T=(ssh -F /dev/null -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile="$SKH" -i "$TM_KEY" -p 22 -l "$TM_USER")
check "terminal through SOCKS5" "arrived-42" "${T[@]}" -o "ProxyCommand=$BIN --proxy-relay socks5 127.0.0.1 $PD - %h %p" localhost 'echo arrived-$((40+2)) on $(hostname)'
check "terminal through HTTP without the password: refused, said" "refused the user name or password" "${T[@]}" -o "ProxyCommand=$BIN --proxy-relay http 127.0.0.1 $PL - %h %p" localhost true
# The proxy password the way the terminal gets it: the application's one-time
# offer on a private socket, played here by a small server.
ASK=$W/ask; mkdir -m 700 "$ASK"
python3 -I - "$ASK/s" "$PW" > "$W/ask.log" 2>&1 <<'PY' &
import socket, sys
l = socket.socket(socket.AF_UNIX); l.bind(sys.argv[1]); l.listen(1)
c, _ = l.accept(); d = b""
while (x := c.recv(4096)): d += x
tok, prompt = d.decode().split("\n", 1)
print("token", "ok" if tok == "t0k" else "WRONG", "prompt", repr(prompt), flush=True)
c.sendall(b"P" + sys.argv[2].encode()); c.close()
PY
PIDS+=($!)
for _ in $(seq 50); do [ -S "$ASK/s" ] && break; sleep 0.1; done
check "terminal through HTTP with the password from the offer" "arrived-42" env ROLIDSCP_ASKPASS="$ASK/s" ROLIDSCP_ASKPASS_TOKEN=t0k "${T[@]}" -o "ProxyCommand=$BIN --proxy-relay http 127.0.0.1 $PL alex %h %p" localhost 'echo arrived-$((40+2))'
check "the relay asked for the proxy's password, nothing else" "token ok prompt \"alex@proxy:127.0.0.1:$PL's password: \"" cat "$W/ask.log"
check "nothing written into the throwaway HOME" "^0$" bash -c "find '$HOME' -mindepth 1 | wc -l"

note log "tinyproxy's log"
R "grep -c 'Established connection' '$REMOTE_DIR/tinyproxy.log' | sed 's/^/established connections: /'; grep -ci 'auth' '$REMOTE_DIR/tinyproxy.log' | sed 's/^/lines about authentication: /'"

finish 0

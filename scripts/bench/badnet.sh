#!/bin/bash
# A bad line (roadmap 0.8.17): transfers through the program's copy code to a
# throwaway SSH server over a network with latency, jitter, packet loss, a
# changing speed, repeated outages and a frozen connection; every file is
# compared by SHA-256 (crates/rolid-ui/src/bench_net.rs).
#
#   scripts/bench/badnet.sh [-m MB] [-s SCENARIOS] [-r] BASE [RESULTS.tsv]
#
# BASE       an empty or missing folder on a real disk (about 3 × MB used).
# MB         size of the big file (default 32); 200 small files go with it.
# SCENARIOS  comma-separated subset (default: all of SCENARIOS below; the
#            ones in EXTRA run only when named here).
# -r         also move the big file with OpenSSH's sftp over the same line
#            (net.<scenario>.sftp_up_ms / sftp_down_ms), for comparison.
# ROLIDSCP_NET_SMALL=0 leaves out the small files.
# ROLIDSCP_NET_SFTP_TRACE=1 keeps every SFTP operation of the server, with
# the time and the session's PID, in RESULTS-sftp-trace.log, and stale.py
# counts the requests of an old session carried out after the next
# connection (net.<scenario>.stale_requests; 0.9.3, ADR 0024).
#
# frozen_socks and frozen_cmd freeze the line under a SOCKS5 proxy (ssh -D)
# and a proxy command (ssh -W): what the proxy holds can still reach the
# server late, unless the program ends the old session there.
#
# ways: a saved server with two ways (127.0.0.2 and 127.0.0.3, ADR 0025). The
# first way drops its packets from the start (the connection takes the second
# after 3 s); during the upload the second way drops its packets and the first
# comes back, so the reconnection goes from the first way again. Only the
# packets of one way are dropped (tc prio with a u32 filter on the loopback).
#
# app_frozen, app_outages, app_everything and app_check (0.9.4): the transfers
# by the running program itself without a window (bench_net_app), with the
# question before a copy that does not fit, the free space read ten times as
# often as in the program and the color scheme switched twice a second.
# app_check: the upload starts while the line is dead, so the space of the
# target gives no answer. Its settings and state are in BASE (HOME too).
#
# No root needed: everything runs in a private user and network namespace
# (unshare -rn). In it this script is "root" only for that namespace and
# sets the line on its loopback with `tc netem`; the SSH server runs in a
# nested namespace as the normal user. Nothing is written to ~/.ssh.
# Processes are stopped by the PIDs they were started with.
set -euo pipefail
MB=32
ONLY=
REF=
while getopts "m:s:r" o; do
  case $o in m) MB=$OPTARG ;; s) ONLY=$OPTARG ;; r) REF=1 ;; *) exit 2 ;; esac
done
shift $((OPTIND - 1))
[ $# -ge 1 ] || { sed -n '2,20p' "$0"; exit 2; }
BASE=$(realpath -m "$1")
HERE=$(dirname "$(realpath "$0")")
ROOT=$(realpath "$HERE/../..")
OUT=$(realpath -m "${2:-$BASE.tsv}")
CARGO=${CARGO:-cargo}
# BENCH_DEBUG=1: the debug build, for trying the script out. BENCH_BIN: a test
# binary built before (several parts of the test at once share one).
PROFILE=--release
[ -z "${BENCH_DEBUG:-}" ] || PROFILE=
. "$HERE/free-space.sh"
need_free_space "$BASE" "$ROOT"
TC=/usr/sbin/tc

if [ "${BADNET_INSIDE:-}" != 1 ]; then
  # ---- Outside: build, then re-run this script in the namespaces. ----
  if [ -e "$BASE" ] && [ -n "$(ls -A "$BASE")" ]; then echo "$BASE is not empty" >&2; exit 1; fi
  mkdir -p "$BASE"
  free_before=$(df -B1 --output=avail "$BASE" | tail -1)
  echo "== $(date +%T) building" >&2
  TEST_BIN=${BENCH_BIN:-$(cd "$ROOT" && "$CARGO" test $PROFILE -p rolidscp --no-run --message-format=json 2>/dev/null |
    python3 -c 'import json,sys
for l in sys.stdin:
    m = json.loads(l)
    if m.get("reason") == "compiler-artifact" and m.get("executable") and m["target"]["kind"] == ["bin"] and m["profile"]["test"]:
        print(m["executable"])')}
  : >"$OUT"
  set +e
  BADNET_INSIDE=1 TEST_BIN="$TEST_BIN" REAL_UID=$(id -u) REAL_GID=$(id -g) \
    unshare -rn --fork --pid --mount-proc bash "$0" -m "$MB" ${ONLY:+-s "$ONLY"} ${REF:+-r} "$BASE" "$OUT"
  rc=$?
  set -e
  if [ -n "${ROLIDSCP_NET_SFTP_TRACE:-}" ]; then cp "$BASE/ssh/sftp-trace.log" "${OUT%.tsv}-sftp-trace.log" || true; fi
  rm -rf "$BASE"
  free_after=$(df -B1 --output=avail "$(dirname "$BASE")" | tail -1)
  echo "free space before: $free_before, after: $free_after (difference $(( (free_after - free_before) / 1048576 )) MB)" >&2
  exit $rc
fi

# ---- Inside the namespaces (root of this namespace only). ----
note() { echo "== $(date +%T) $*" >&2; }
# A real line: packets of 1500 bytes (the loopback's 64 KiB would let the
# emulator queue 64 MB, minutes at a low speed, which no real network does).
ip link set lo mtu 1500 up
mkdir -p "$BASE/w"
# The SSH server as the normal user (sshd refuses to run as a mapped root),
# also on the addresses of the ways.
SSHD_LISTEN_EXTRA="127.0.0.2 127.0.0.3" SSHD_SFTP_TRACE=${ROLIDSCP_NET_SFTP_TRACE:-} unshare --map-user="$REAL_UID" --map-group="$REAL_GID" -U bash -c '
  . "$1/sshd-lib.sh"; start_sshd "$2/ssh"; echo "$ROLIDSCP_BIG_SSH" >"$2/ssh.env.tmp"; mv "$2/ssh.env.tmp" "$2/ssh.env"; wait "$SSHD_PID"' _ "$HERE" "$BASE" &
SSHD_NS=$!
for _ in $(seq 100); do [ -e "$BASE/ssh.env" ] && break; sleep 0.1; done
[ -e "$BASE/ssh.env" ] || { echo "the SSH server did not start" >&2; exit 1; }
. "$HERE/test-home.sh"
use_test_home "$BASE/home"
export ROLIDSCP_BIG_SSH=$(cat "$BASE/ssh.env") ROLIDSCP_NET_DIR="$BASE/w" ROLIDSCP_NET_MB=$MB

# With a speed limit the queue holds 300 packets (450 kB: under a second at
# 4 Mbit/s, 7 s at 512 kbit/s), like a router with a big buffer.
line() {
  case " $* " in *" rate "*) $TC qdisc replace dev lo root netem limit 300 "$@" ;; *) $TC qdisc replace dev lo root netem "$@" ;; esac
}
clear_line() { $TC qdisc del dev lo root 2>/dev/null || true; }
# The slow line, and every packet to or from the address $1 dropped (that way's
# cable is out); the rest of the loopback goes on.
way_down() {
  clear_line
  $TC qdisc add dev lo root handle 1: prio bands 3 priomap 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1
  # shellcheck disable=SC2086
  $TC qdisc add dev lo parent 1:2 handle 20: netem limit 300 $SLOW
  $TC qdisc add dev lo parent 1:3 handle 30: netem loss 100%
  $TC filter add dev lo parent 1: protocol ip prio 1 u32 match ip dst "$1/32" flowid 1:3
  $TC filter add dev lo parent 1: protocol ip prio 1 u32 match ip src "$1/32" flowid 1:3
}

# Disturbers: change the line while a transfer runs (stopped by their PID).
rates() { while :; do for r in 20mbit 2mbit 512kbit 50mbit 1mbit; do line delay 20ms rate "$r"; sleep 5; done; done; }
# The outages come early and the line is slow (4 Mbit/s, about 70 s a way for
# 32 MB), so every transfer meets several of them.
SLOW="delay 30ms 10ms rate 4mbit"
# Short: the connection survives them (TCP sends again).
outages() { while :; do sleep 6; line loss 100%; sleep 5; line $SLOW; done; }
# Long (30 s), each followed by a minute of a working line: the program must
# get over every one of them (keep the connection or connect again) and finish.
long_outages() { sleep 8; while :; do line loss 100%; sleep 30; line $SLOW; sleep 60; done; }
# Not in the default set: 30 s down, 8 s up, again and again. No TCP connection
# gets over that (after 30 s without answers TCP waits about 25 s before it
# sends again, by then the line is down again); OpenSSH's sftp gives up too.
flapping() { while :; do sleep 8; line loss 100%; sleep 30; line $SLOW; done; }
# Frozen for longer than the keepalive limit: the program must notice, reconnect and resume.
frozen() { sleep 8; line loss 100%; sleep 75; line $SLOW; sleep 100000; }
# The first way is down from the start; after 8 s of the upload by the second
# way, the second goes down and the first comes back (for good).
ways_switch() { way_down 127.0.0.2; sleep 8; way_down 127.0.0.3; sleep 100000; }
everything() {
  while :; do
    line delay 80ms 30ms loss 1% rate 8mbit; sleep 8
    line delay 150ms 60ms loss 3% rate 1mbit; sleep 8
    line loss 100%; sleep 6
    line delay 40ms 10ms rate 30mbit; sleep 8
  done
}

# name | starting line (netem arguments, "-" = none) | disturber ("-" = none)
SCENARIOS=(
  "clean|-|-"
  "latency|delay 100ms 20ms distribution normal|-"
  "jitter|delay 60ms 50ms|-"
  "loss2|delay 20ms loss 2%|-"
  "loss5|delay 20ms loss 5%|-"
  "rates|delay 20ms rate 20mbit|rates"
  "outages|delay 30ms 10ms rate 4mbit|outages"
  "long_outages|delay 30ms 10ms rate 4mbit|long_outages"
  "frozen|delay 30ms 10ms rate 4mbit|frozen"
  "frozen_socks|delay 30ms 10ms rate 4mbit|frozen"
  "frozen_cmd|delay 30ms 10ms rate 4mbit|frozen"
  "ways|delay 30ms 10ms rate 4mbit|ways_switch"
  "everything|delay 80ms 30ms loss 1% rate 8mbit|everything"
  "app_outages|delay 30ms 10ms rate 4mbit|outages"
  "app_frozen|delay 30ms 10ms rate 4mbit|frozen"
  "app_check|delay 30ms 10ms rate 4mbit|frozen"
  "app_everything|delay 80ms 30ms loss 1% rate 8mbit|everything"
)
# Run only when named with -s.
EXTRA=(
  "flapping|delay 30ms 10ms rate 4mbit|flapping"
  # A server far away without jitter (jitter reorders packets, which makes
  # every TCP transfer vary a lot from run to run).
  "far|delay 100ms|-"
  # The same with room for 100 000 packets on the way (the emulator's default
  # of 1000 holds every program to about 3.5 MB/s at 100 ms).
  "far_fast|limit 100000 delay 100ms|-"
)
# OpenSSH's sftp with the same file over the same line: prints milliseconds.
# Its own settings only (no ~/.ssh: -F /dev/null), the host key from the file.
sftp_ref() {
  local port user key kh t0
  IFS='|' read -r port user key kh <<<"$ROLIDSCP_BIG_SSH"
  t0=$(date +%s%N)
  timeout 900 sftp -q -F /dev/null -b - -i "$key" -P "$port" -o BatchMode=yes -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes \
    -o UserKnownHostsFile="$kh" -o GlobalKnownHostsFile=/dev/null -o ServerAliveInterval=15 \
    "$user@127.0.0.1" <<<"$1" >/dev/null 2>>"$BASE/sftp.err" || { echo -1; return; }
  echo $(( ($(date +%s%N) - t0) / 1000000 ))
}

# The way to the server of a scenario: a SOCKS5 proxy (ssh -D, started here
# and stopped by its PID) or a proxy command (ssh -W, started by the program
# for every connection). OpenSSH's own settings only, the key from the file.
IFS='|' read -r SPORT SUSER SKEY SKH <<<"$ROLIDSCP_BIG_SSH"
SSH_ARGS="-F /dev/null -i $SKEY -o BatchMode=yes -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=$SKH -o GlobalKnownHostsFile=/dev/null -p $SPORT"
PROXY_PID=
start_way() {
  unset ROLIDSCP_NET_PROXY ROLIDSCP_NET_PROXY_COMMAND ROLIDSCP_NET_WAYS ROLIDSCP_NET_APP ROLIDSCP_NET_APP_WAIT
  BENCH=bench_net
  case $1 in
    # The line goes dead 8 s after the start (frozen), the upload starts after 12 s.
    app_check) BENCH=bench_net_app; export ROLIDSCP_NET_APP=check ROLIDSCP_NET_APP_WAIT=12 ;;
    app_*) BENCH=bench_net_app; export ROLIDSCP_NET_APP=short ;;
    ways) export ROLIDSCP_NET_WAYS="127.0.0.2 127.0.0.3" ;;
    frozen_socks)
      local sp
      sp=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
      # shellcheck disable=SC2086
      ssh $SSH_ARGS -N -D "127.0.0.1:$sp" "$SUSER@127.0.0.1" 2>>"$BASE/proxy.err" &
      PROXY_PID=$!
      for _ in $(seq 100); do
        python3 -c 'import socket,sys; socket.create_connection(("127.0.0.1", int(sys.argv[1])), 1)' "$sp" 2>/dev/null && break
        sleep 0.1
      done
      export ROLIDSCP_NET_PROXY="socks5:127.0.0.1:$sp"
      ;;
    frozen_cmd)
      export ROLIDSCP_NET_PROXY_COMMAND="ssh $SSH_ARGS -W %h:%p $SUSER@127.0.0.1"
      ;;
  esac
}
stop_way() {
  if [ -n "$PROXY_PID" ]; then kill "$PROXY_PID" 2>/dev/null || true; wait "$PROXY_PID" 2>/dev/null || true; fi
  PROXY_PID=
  unset ROLIDSCP_NET_PROXY ROLIDSCP_NET_PROXY_COMMAND ROLIDSCP_NET_WAYS
}
TRACE=$BASE/ssh/sftp-trace.log

fail=0
ALL=("${SCENARIOS[@]}")
[ -n "$ONLY" ] && ALL+=("${EXTRA[@]}")
for s in "${ALL[@]}"; do
  IFS='|' read -r name start dist <<<"$s"
  if [ -n "$ONLY" ] && [[ ",$ONLY," != *",$name,"* ]]; then continue; fi
  clear_line
  # shellcheck disable=SC2086
  [ "$start" = - ] || line $start
  note "$name: ${start} ${dist}"
  start_way "$name"
  traced=0
  [ -e "$TRACE" ] && traced=$(wc -l <"$TRACE")
  DPID=
  if [ "$dist" != - ]; then "$dist" & DPID=$!; fi
  t0=$(date +%s)
  set +e
  ROLIDSCP_NET_TAG=$name timeout 1800 "$TEST_BIN" --ignored --exact "bench_net::$BENCH" --test-threads=1 --nocapture >"$BASE/$name.log" 2>&1
  rc=$?
  set -e
  [ -n "$DPID" ] && { kill "$DPID" 2>/dev/null || true; wait "$DPID" 2>/dev/null || true; }
  stop_way
  if [ "$name" = ways ]; then
    # By the second way first, by the first way after the reconnection.
    cw=$(awk -F'\t' '$2 == "net.ways.connect_way" {print $3 + 0}' "$BASE/$name.log")
    lw=$(awk -F'\t' '$2 == "net.ways.last_way" {print $3 + 0}' "$BASE/$name.log")
    if [ "$cw" != 2 ] || [ "$lw" != 1 ]; then
      echo "ways: connected by way ${cw:-?}, the last way ${lw:-?} (expected 2, then 1)" | tee -a "$BASE/$name.log" >&2
      rc=1
    fi
  fi
  # The scenario's log is kept when it failed (the base folder is deleted).
  [ "$rc" = 0 ] || cp "$BASE/$name.log" "${OUT%.tsv}-$name.log" 2>/dev/null || true
  if [ -n "${ROLIDSCP_NET_SFTP_TRACE:-}" ]; then
    # Only this scenario's part of the trace.
    tail -n +$((traced + 1)) "$TRACE" >"$BASE/$name-trace.log" 2>/dev/null || true
    set +e
    python3 -I "$HERE/stale.py" "$BASE/$name-trace.log" >"$BASE/$name-stale.txt"
    set -e
    cp "$BASE/$name-stale.txt" "${OUT%.tsv}-$name-stale.txt"
    stale_n=$(grep -o 'after the next connection: [0-9]*' "$BASE/$name-stale.txt" | awk '{s+=$NF} END {print s+0}')
    echo -e "BENCH\tnet.$name.stale_requests\t$stale_n\trequests" | tee -a "$OUT"
    [ "$stale_n" = 0 ] || rc=1
  fi
  if [ -n "$REF" ]; then
    # The same line again from its start, with its disturber.
    clear_line
    # shellcheck disable=SC2086
    [ "$start" = - ] || line $start
    DPID=
    if [ "$dist" != - ]; then "$dist" & DPID=$!; fi
    big=$(ls "$BASE"/w/src-*/data/big.bin | head -1)
    rm -f "$BASE/w/ref-up.bin" "$BASE/w/ref-down.bin"
    up_ms=$(sftp_ref "put $big $BASE/w/ref-up.bin")
    down_ms=$(sftp_ref "get $BASE/w/ref-up.bin $BASE/w/ref-down.bin")
    [ -n "$DPID" ] && { kill "$DPID" 2>/dev/null || true; wait "$DPID" 2>/dev/null || true; }
    cmp -s "$big" "$BASE/w/ref-down.bin" && same=1 || same=0
    rm -f "$BASE/w/ref-up.bin" "$BASE/w/ref-down.bin"
    echo -e "BENCH\tnet.$name.sftp_up_ms\t$up_ms\tms\nBENCH\tnet.$name.sftp_down_ms\t$down_ms\tms\nBENCH\tnet.$name.sftp_same\t$same\tbool" | tee -a "$OUT"
  fi
  clear_line
  cp "$BASE/$name.log" "${OUT%.tsv}-$name.log"
  grep "^BENCH" "$BASE/$name.log" | tee -a "$OUT"
  echo -e "BENCH\tnet.$name.total_s\t$(( $(date +%s) - t0 ))\ts" | tee -a "$OUT"
  echo -e "BENCH\tnet.$name.passed\t$([ $rc = 0 ] && echo 1 || echo 0)\tbool" | tee -a "$OUT"
  if [ $rc != 0 ]; then
    fail=1
    { grep -E "panicked|connect:" -A3 "$BASE/$name.log" || tail -20 "$BASE/$name.log"; } | head -30 | tee -a "$OUT.log" >&2
  fi
done
kill "$SSHD_NS" 2>/dev/null || true
note "done"
exit $fail

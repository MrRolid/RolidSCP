#!/bin/bash
# The program killed (SIGKILL) at a random moment of an operation (roadmap
# 0.8.16): copying and moving to and from a throwaway SSH server on 127.0.0.1,
# uploading an edited file (F4), packing, extracting, saving the settings and
# the password vault, moving local files to the trash. After each kill the
# state is checked (nothing lost, nothing damaged under its real name,
# settings and vault readable), the work is finished the way the program does
# it and compared byte by byte (crates/rolid-ui/src/bench_kill.rs).
#
#   scripts/bench/kill.sh [-n ROUNDS] [-o OPS] BASE [RESULTS.tsv]
#
# BASE    an empty or missing folder on a real disk (about 400 MB are used).
# ROUNDS  kills in all, spread over the operations (default 200).
# OPS     only these operations, comma-separated (e.g. pack,unpack).
#
# copy_up_socks uploads through a SOCKS5 proxy (ssh -D, started here) and
# copy_up_ways connects by two ways, the first refused (0.9.3). app_short,
# app_space and app_scheme (0.9.4) are uploads by the running program without
# a window: the question before a copy that does not fit, the free space read
# all the time, the color scheme switched and saved all the time.
#
# move_local and app_move (0.9.5) move between local folders by copying, with
# the check before the originals are deleted: by the copy code alone and by the
# running program. They are killed at a random moment of each phase of the move
# in turn (copying, writing to the disk, verifying, deleting the originals).
#
# An operation that fails by itself before it is killed is a failure too.
# The program's settings and state are in BASE (HOME and XDG folders too).
#
# Needs OpenSSH (sshd, ssh-keygen). Nothing is written to ~/.ssh. Processes
# are stopped by the PIDs they were started with.
set -euo pipefail
ROUNDS=200
ONLY=
while getopts "n:o:" o; do
  case $o in n) ROUNDS=$OPTARG ;; o) ONLY=$OPTARG ;; *) exit 2 ;; esac
done
shift $((OPTIND - 1))
[ $# -ge 1 ] || { sed -n '2,17p' "$0"; exit 2; }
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
if [ -e "$BASE" ] && [ -n "$(ls -A "$BASE")" ]; then echo "$BASE is not empty" >&2; exit 1; fi
mkdir -p "$BASE/w"
free_before=$(df -B1 --output=avail "$BASE" | tail -1)
: >"$OUT"
: >"$OUT.log"
note() { echo "== $(date +%T) $*" >&2; }
bench() { echo -e "BENCH\t$1\t$2\t$3" | tee -a "$OUT"; }

SSHD_PID= JOB_PID= PROXY_PID=
cleanup() {
  [ -n "$JOB_PID" ] && kill -KILL "$JOB_PID" 2>/dev/null || true
  [ -n "$PROXY_PID" ] && kill "$PROXY_PID" 2>/dev/null || true
  [ -n "$PROXY_PID" ] && wait "$PROXY_PID" 2>/dev/null || true
  [ -n "$SSHD_PID" ] && kill "$SSHD_PID" 2>/dev/null || true
  [ -n "$SSHD_PID" ] && wait "$SSHD_PID" 2>/dev/null || true
  rm -rf "$BASE"
  free_after=$(df -B1 --output=avail "$(dirname "$BASE")" | tail -1)
  echo "free space before: $free_before, after: $free_after (difference $(( (free_after - free_before) / 1048576 )) MB)" >&2
}
trap cleanup EXIT

note "building"
TEST_BIN=${BENCH_BIN:-$(cd "$ROOT" && "$CARGO" test $PROFILE -p rolidscp --no-run --message-format=json 2>/dev/null |
  python3 -c 'import json,sys
for l in sys.stdin:
    m = json.loads(l)
    if m.get("reason") == "compiler-artifact" and m.get("executable") and m["target"]["kind"] == ["bin"] and m["profile"]["test"]:
        print(m["executable"])')}
. "$HERE/sshd-lib.sh"
. "$HERE/test-home.sh"
start_sshd "$BASE/ssh"
use_test_home "$BASE/home"
export ROLIDSCP_KILL_DIR="$BASE/w"
W="$BASE/w"
# The SOCKS5 proxy of copy_up_socks: OpenSSH's own settings only, the key from the file.
IFS='|' read -r SPORT SUSER SKEY SKH <<<"$ROLIDSCP_BIG_SSH"
PPORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
ssh -F /dev/null -i "$SKEY" -o BatchMode=yes -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile="$SKH" \
  -o GlobalKnownHostsFile=/dev/null -p "$SPORT" -N -D "127.0.0.1:$PPORT" "$SUSER@127.0.0.1" 2>>"$BASE/proxy.err" &
PROXY_PID=$!
for _ in $(seq 100); do
  python3 -c 'import socket,sys; socket.create_connection(("127.0.0.1", int(sys.argv[1])), 1)' "$PPORT" 2>/dev/null && break
  sleep 0.1
done
export ROLIDSCP_KILL_PROXY="socks5:127.0.0.1:$PPORT"

stage() { # OP STAGE
  ROLIDSCP_KILL_OP=$1 ROLIDSCP_KILL_STAGE=$2 "$TEST_BIN" --ignored --exact bench_kill::bench_kill --test-threads=1 --nocapture 2>&1
}
fresh_source() { # OP: an empty target (also after a failed check) and a new source for a move
  case $1 in copy_* | move_* | app_*) rm -rf "${W:?}/$1-to" ;; esac
  case $1 in move_* | app_move) rm -rf "${W:?}/$1-from"; mkdir -p "$W/$1-from"; cp -r "$W/src/data" "$W/$1-from/" ;; esac
  case $1 in trash) rm -rf "${W:?}/trash-from" "${W:?}/trash-bin"; mkdir -p "$W/trash-from"; cp -r "$W/src/data" "$W/trash-from/" ;; esac
}
note "preparing"
stage prepare prepare | grep -E "panicked|SKIP" >&2 || true

OPS=(copy_up copy_down move_up move_down f4 pack unpack settings vault trash copy_up_socks copy_up_ways app_short app_space app_scheme move_local app_move)
PHASES=(Copying Writing Verifying Deleting)
[ -z "$ONLY" ] || IFS=, read -r -a OPS <<<"$ONLY"
declare -A LONG OK FAIL FINISHED TURN LANDED
note "how long each operation takes when it is not killed"
for op in "${OPS[@]}"; do
  case $op in
    settings | vault) LONG[$op]=1000 ;; # endless loops of saving: killed at any moment
    *)
      fresh_source "$op"
      t0=$(date +%s%N)
      full=$(stage "$op" do) || { note "$op: the full run failed"; grep -E "panicked" -A4 <<<"$full" >&2 || tail -15 <<<"$full" >&2; exit 1; }
      grep -E "^(test .*)?app_[a-z]*: " <<<"$full" >>"$OUT.log" || true
      LONG[$op]=$(( ($(date +%s%N) - t0) / 1000000 ))
      stage "$op" check >/dev/null 2>&1 || { note "$op: check after a full run failed"; exit 1; }
      ;;
  esac
  bench "kill.$op.full_ms" "${LONG[$op]}" ms
  OK[$op]=0 FAIL[$op]=0 FINISHED[$op]=0 TURN[$op]=0
done

note "$ROUNDS kills"
for ((r = 0; r < ROUNDS; r++)); do
  op=${OPS[$((r % ${#OPS[@]}))]}
  fresh_source "$op"
  # A random moment in the operation (process start included).
  delay=$(( RANDOM * LONG[$op] * 12 / 10 / 32768 ))
  # The test binary itself in the background (not a shell function: $! would
  # be a subshell, and killing it would leave the binary running).
  at=
  case $op in move_local | app_move)
    at=${PHASES[$((TURN[$op] % ${#PHASES[@]}))]}
    TURN[$op]=$(( TURN[$op] + 1 ))
    ;;
  esac
  env ${at:+ROLIDSCP_KILL_AT="$at"} ROLIDSCP_KILL_OP="$op" ROLIDSCP_KILL_STAGE=do "$TEST_BIN" --ignored --exact bench_kill::bench_kill --test-threads=1 >"$BASE/do.out" 2>&1 &
  JOB_PID=$!
  rc=0
  if [ -n "$at" ]; then
    # It kills itself, unless the move was over sooner.
    wait "$JOB_PID" 2>/dev/null || rc=$?
    [ "$rc" != 0 ] || FINISHED[$op]=$(( FINISHED[$op] + 1 ))
    delay="$at "
  else
    sleep "$(printf '%d.%03d' $((delay / 1000)) $((delay % 1000)))"
    if kill -KILL "$JOB_PID" 2>/dev/null; then :; else FINISHED[$op]=$(( FINISHED[$op] + 1 )); fi
    wait "$JOB_PID" 2>/dev/null || rc=$?
  fi
  JOB_PID=
  # 137: killed; 0: done before that; anything else: it failed by itself.
  if [ "$rc" != 0 ] && [ "$rc" != 137 ]; then
    FAIL[$op]=$(( FAIL[$op] + 1 ))
    echo "$r $op ${delay}ms FAILED by itself (exit code $rc)" >>"$OUT.log"
    { grep -E "panicked" -A4 "$BASE/do.out" || tail -15 "$BASE/do.out"; } | tee -a "$OUT.log" >&2
    stage "$op" check >/dev/null 2>&1 || true
    continue
  fi
  res=$(stage "$op" check) || true
  # (The test harness prints "test ... " on the same line first.)
  if line=$(grep -o "KILLCHECK.*" <<<"$res"); then
    OK[$op]=$(( OK[$op] + 1 ))
    if [[ $line =~ killed_in=([A-Z][a-z]+) ]]; then LANDED[$op.${BASH_REMATCH[1]}]=$(( ${LANDED[$op.${BASH_REMATCH[1]}]:-0} + 1 )); fi
    echo "$r $op ${delay}ms ${line#KILLCHECK }" >>"$OUT.log"
  else
    FAIL[$op]=$(( FAIL[$op] + 1 ))
    echo "$r $op ${delay}ms FAILED" >>"$OUT.log"
    { grep -E "panicked" -A4 <<<"$res" || tail -15 <<<"$res"; } | tee -a "$OUT.log" >&2
  fi
done
for op in "${OPS[@]}"; do
  bench "kill.$op.ok" "${OK[$op]}" rounds
  bench "kill.$op.failed" "${FAIL[$op]}" rounds
  bench "kill.$op.finished_before_kill" "${FINISHED[$op]}" rounds
  case $op in move_local | app_move)
    for p in "${PHASES[@]}"; do bench "kill.$op.killed_in_$p" "${LANDED[$op.$p]:-0}" rounds; done
    ;;
  esac
done
note "done (details in $OUT.log)"

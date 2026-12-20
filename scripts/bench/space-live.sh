#!/bin/bash
# Reading the free space (ADR 0027), measured for real:
# 1. io: statvfs does not reach the disk. The read and write counters of the
#    disk (/sys/block/DEV/stat) during SECS seconds of statvfs calls in a loop,
#    against SECS seconds of the same disk without them (the counters are of
#    the whole system: other programs write too, so the two are compared).
#    Shows that the kernel answers from memory; whether a sleeping hard disk
#    wakes up can only be seen on a real one (hdparm -C). Three rounds of
#    SECS seconds each, with the same loop without statvfs as the control.
# 2. dead: a network disk that stops answering. An sshfs mount of a throwaway
#    SSH server on 127.0.0.1 is shown in the left panel of the program (Xvfb,
#    throwaway HOME); then the ssh client of sshfs is stopped (SIGSTOP by the
#    PID it was started with), so statvfs on the mount blocks. For DEAD seconds
#    the frame times (ROLIDSCP_FRAME_STATS) and the number of threads of the
#    program are recorded: the window must go on, and the threads must not
#    grow with every query.
#
#   scripts/bench/space-live.sh BINARY WORKDIR [SECS] [DEAD] [LOG]
#
# LOG: where to keep the program's log (with the frame statistics).
#
# WORKDIR is on the disk to measure (made, and deleted at the end). Prints
# BENCH lines. Needs Xvfb, sshfs, fusermount, OpenSSH (sshd, ssh-keygen) and
# python3. Processes are stopped by the PIDs they were started with.
set -euo pipefail
BIN=$(realpath "$1"); W=$(realpath -m "$2"); SECS=${3:-30}; DEAD=${4:-40}; KEEP_LOG=${5:+$(realpath -m "$5")}
HERE=$(dirname "$(realpath "$0")")
. "$HERE/free-space.sh"
. "$HERE/sshd-lib.sh"
[ -e "$W" ] && { echo "$W exists" >&2; exit 1; }
need_free_space "$W"
mkdir -p "$W"

# --- 1. io ---------------------------------------------------------------
DEV=$(lsblk -no PKNAME "$(findmnt -no SOURCE --target "$W")" 2>/dev/null | head -1)
[ -n "$DEV" ] || DEV=$(basename "$(findmnt -no SOURCE --target "$W")")
STAT=/sys/block/$DEV/stat
counters() { awk '{print $1, $5}' "$STAT"; }   # reads completed, writes completed
loop() {   # loop.py PATH SECS statvfs|getppid: the same program with and without statvfs
  python3 - "$W" "$SECS" "$1" <<'PY'
import os, sys, time
path, secs, what = sys.argv[1], float(sys.argv[2]), sys.argv[3]
call = (lambda: os.statvfs(path)) if what == "statvfs" else os.getppid
end, n = time.monotonic() + secs, 0
while time.monotonic() < end:
    call(); n += 1
print(n)
PY
}
echo "BENCH space.io.device $DEV"
sync
# Three rounds, the loop without statvfs first: other programs read and write
# meanwhile, so only the difference over the rounds means something.
for round in 1 2 3; do
  for what in getppid statvfs; do
    read -r r0 w0 < <(counters); n=$(loop "$what"); read -r r1 w1 < <(counters)
    echo "BENCH space.io.round$round.$what calls $n reads $((r1 - r0)) writes $((w1 - w0)) in ${SECS}s"
    [ "$what" = statvfs ] && echo "BENCH space.io.round$round.statvfs_us $(awk -v s="$SECS" -v n="$n" 'BEGIN { printf "%.2f", s * 1e6 / n }')"
  done
done

# --- 2. dead -------------------------------------------------------------
start_sshd "$W/sshd" >/dev/null
mkdir -p "$W/served/docs" "$W/mnt" "$W/home" "$W/cfg" "$W/log" "$W/run"
chmod 700 "$W/run"
echo hello >"$W/served/docs/readme.txt"
cat >"$W/ssh-wrap.sh" <<EOF
#!/bin/bash
echo \$\$ >"$W/ssh.pid"
exec ssh -p $PORT -i "$W/sshd/client" -o UserKnownHostsFile="$W/sshd/known_hosts" -o IdentitiesOnly=yes "\$@"
EOF
chmod +x "$W/ssh-wrap.sh"
sshfs -f -o ssh_command="$W/ssh-wrap.sh" "$(id -un)@127.0.0.1:$W/served" "$W/mnt" 2>"$W/sshfs.log" &
FUSE_PID=$!
for _ in $(seq 50); do [ -e "$W/mnt/docs" ] && break; sleep 0.2; done
[ -e "$W/mnt/docs" ] || { echo "sshfs did not mount: $(cat "$W/sshfs.log")" >&2; exit 1; }
cat >"$W/cfg/workspace.toml" <<EOF
active_side = 0

[left]
active = 0

[[left.tab]]
color = "#FFFFFF"

[left.tab.location]
kind = "local"
path = "$W/mnt"

[right]
active = 0

[[right.tab]]
color = "#FFFFFF"

[right.tab.location]
kind = "local"
path = "$W/home"
EOF
DISP=
for d in $(seq 140 199); do
  if [ ! -e "/tmp/.X11-unix/X$d" ] && [ ! -e "/tmp/.X$d-lock" ]; then DISP=$d; break; fi
done
Xvfb ":$DISP" -screen 0 1400x900x24 -nolisten tcp >"$W/xvfb.log" 2>&1 &
XPID=$!
APID=
cleanup() {
  [ -f "$W/ssh.pid" ] && kill -CONT "$(cat "$W/ssh.pid")" 2>/dev/null || true
  [ -n "$APID" ] && kill "$APID" 2>/dev/null || true
  [ -n "$APID" ] && wait "$APID" 2>/dev/null || true
  fusermount -u "$W/mnt" 2>/dev/null || fusermount -uz "$W/mnt" 2>/dev/null || true
  kill "$FUSE_PID" 2>/dev/null || true
  wait "$FUSE_PID" 2>/dev/null || true
  kill "$XPID" 2>/dev/null || true
  kill "$SSHD_PID" 2>/dev/null || true
  wait 2>/dev/null || true
  [ -n "$KEEP_LOG" ] && cp "$W/log/rolidscp.log" "$KEEP_LOG" 2>/dev/null || true
  rm -rf "$W"
}
trap cleanup EXIT
for _ in $(seq 50); do [ -e "/tmp/.X11-unix/X$DISP" ] && break; sleep 0.1; done
env -i PATH=/usr/bin:/bin HOME="$W/home" XDG_RUNTIME_DIR="$W/run" ROLIDSCP_CONFIG_DIR="$W/cfg" \
  ROLIDSCP_LOG_DIR="$W/log" ROLIDSCP_FRAME_STATS=1 DISPLAY=":$DISP" LANG=en_US.UTF-8 \
  "$BIN" >"$W/app.out" 2>&1 &
APID=$!
sleep 8
kill -0 "$APID" || { echo "the program ended: $(tail -5 "$W/app.out")" >&2; exit 1; }
threads() { ls "/proc/$APID/task" | wc -l; }
# The first frame statistics cover the start: wait for them, count from there.
for _ in $(seq 30); do grep -q "frames:" "$W/log/rolidscp.log" && break; sleep 1; done
echo "BENCH space.dead.threads_before $(threads)"
before=$(wc -l <"$W/log/rolidscp.log")
kill -STOP "$(cat "$W/ssh.pid")"
t0=$(date +%s)
echo "BENCH space.dead.stopped_at $(date -u +%H:%M:%S)"
python3 - "$W/mnt" <<'PY' &
import os, sys, time
t = time.monotonic()
os.statvfs(sys.argv[1])
print(f"BENCH space.dead.statvfs_returned_after_s {time.monotonic() - t:.1f}", flush=True)
PY
PROBE=$!
for s in $(seq "$DEAD"); do
  sleep 1
  kill -0 "$APID" || { echo "the program ended" >&2; exit 1; }
  [ $((s % 10)) -eq 0 ] && echo "BENCH space.dead.threads_after_${s}s $(threads)"
done
if kill -0 "$PROBE" 2>/dev/null; then
  echo "BENCH space.dead.statvfs_blocked_s $(( $(date +%s) - t0 )) (a statvfs outside the program is still waiting)"
fi
# Frame statistics logged while the disk did not answer.
tail -n +"$((before + 1))" "$W/log/rolidscp.log" | grep -i "frames" | tail -5 | sed 's/^/LOG /'
max=$(tail -n +"$((before + 1))" "$W/log/rolidscp.log" | grep -o "longest [0-9.]* ms" | awk '{ if ($2 > m) m = $2 } END { print m + 0 }')
echo "BENCH space.dead.longest_frame_ms $max"
kill -CONT "$(cat "$W/ssh.pid")"
wait "$PROBE" 2>/dev/null || true

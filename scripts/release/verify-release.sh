#!/bin/bash
# The whole check of a published release, always all of it, after the release
# build of the tag has finished:
#
#   scripts/release/verify-release.sh VERSION [PREVIOUS]
#   scripts/release/verify-release.sh --without-test-machine REASON VERSION [PREVIOUS]
#
#  1. scripts/release/check-published.sh: the GitHub release (not a draft,
#     exactly the six files, its text the release notes of the tag), the tag,
#     every file downloaded, SHA256SUMS.asc checked with the release key of the
#     tag, every checksum right
#  2. reproducible: the job of the tag's release build that built the packages
#     again in another folder passed, and the checksums it printed are those of
#     the published SHA256SUMS, every file
#  3. on the test machine: AppImageUpdate updates the AppImage of PREVIOUS
#     (default: the tag before) to VERSION (appimage-update-check.sh), the
#     result the same file as the release; it starts and logs VERSION, with a
#     throwaway HOME; then everything is deleted and nothing may be left
#     outside the test folder (/tmp, /var/tmp)
#
# With --without-test-machine (only when the test machine cannot be used, the
# REASON says why) step 3 runs on this computer instead: the update in a folder
# under target/, the AppImage started in its own Xvfb with a throwaway HOME and
# stopped by its process group, nothing new left in /tmp or /var/tmp. The log
# then names the deferred steps ("DEFERRED: what | WHY: REASON"), the command
# that verifies the rest ("REMAINING: scripts/release/verify-release.sh
# VERSION", the whole check again) and ends with "RESULT: PARTIAL VERSION".
#
# The log goes to internal/mereni/VERSION/overeni-vydani.log and ends with
# "RESULT: OK VERSION" only when every step passed (the pre-commit hook asks
# for that line of the newest tag, or for a partial one as above). A partial
# log is kept as overeni-vydani-bez-testovaciho-stroje.log by the whole check. The test machine comes from the ignored
# internal/testmachine.env: TM_HOST, TM_USER, TM_KEY, optional TM_PORT and
# TM_KNOWN_HOSTS (default: its lines from ~/.ssh/known_hosts). Needs gh, gpg,
# ssh, sha256sum.
set -uo pipefail
LOCAL=
if [ "${1:-}" = --without-test-machine ]; then
    LOCAL=${2:-}
    [ -n "${LOCAL// }" ] || { echo "--without-test-machine needs a REASON" >&2; exit 2; }
    shift 2
fi
V=${1:?version, e.g. 0.9.1}
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$ROOT"
PREV=${2:-$(git tag -l 'v*' --sort=-v:refname | grep -A1 -x "v$V" | sed -n 2p | sed 's/^v//')}
OUT=internal/mereni/$V
LOG=$OUT/overeni-vydani.log
mkdir -p "$OUT"
if [ -z "$LOCAL" ] && grep -qx "RESULT: PARTIAL $V" "$LOG" 2>/dev/null; then
    mv "$LOG" "$OUT/overeni-vydani-bez-testovaciho-stroje.log"
fi

if [ -n "$LOCAL" ]; then
    mkdir -p target
    W=$(mktemp -d "$ROOT/target/rolid-verify.XXXXXX")
else
    W=$(mktemp -d "${TMPDIR:-/tmp}/rolid-verify.XXXXXX")
fi
XPID=
APID=
LBEFORE=
STEP=start
REMOTE_DIR=
fail() { echo "FAILED at $STEP: $*"; finish 1; }
note() { STEP=$1; echo; echo "== $(date '+%F %T') $*"; }
OPTS=()
R() { ssh "${OPTS[@]}" "$TM_USER@$TM_HOST" "$@"; }
leftovers() { R 'find /tmp /var/tmp -maxdepth 1 -mindepth 1 -user "$(id -un)" 2>/dev/null | sort'; }
here_leftovers() { find /tmp /var/tmp -maxdepth 1 -mindepth 1 -user "$(id -un)" 2>/dev/null | sort; }
free_mb() { df -Pm "$ROOT/target" | awk 'NR == 2 {print $4}'; }
finish() {
    local rc=$1 at=$STEP
    trap - EXIT
    if [ -n "$REMOTE_DIR" ]; then
        STEP=cleanup
        echo; echo "== $(date '+%F %T') cleanup on the test machine"
        R "rm -rf -- '$REMOTE_DIR'" && echo "deleted $REMOTE_DIR" || { echo "could not delete $REMOTE_DIR"; rc=1; at=cleanup; }
        if R "test -e '$REMOTE_DIR'"; then echo "$REMOTE_DIR is still there"; rc=1; at=cleanup; fi
        if [ -n "${BEFORE+x}" ]; then
            AFTER=$(leftovers)
            NEW=$(comm -13 <(echo "$BEFORE") <(echo "$AFTER") | sed '/^$/d')
            if [ -n "$NEW" ]; then echo "left outside the test folder:"; echo "$NEW"; rc=1; at=cleanup
            else echo "nothing left outside the test folder"; fi
        fi
    fi
    if [ -n "$LOCAL" ]; then
        STEP=cleanup
        echo; echo "== $(date '+%F %T') cleanup on this computer"
        # Only by the process group and the PID saved when they were started.
        if [ -n "$APID" ] && kill -0 "$APID" 2>/dev/null; then
            kill -TERM -- "-$APID" 2>/dev/null
            for _ in $(seq 50); do kill -0 "$APID" 2>/dev/null || break; sleep 0.1; done
            kill -KILL -- "-$APID" 2>/dev/null
        fi
        [ -n "$APID" ] && sleep 0.5 && if kill -0 -- "-$APID" 2>/dev/null; then echo "the AppImage is still running"; rc=1; at=cleanup; fi
        [ -n "$XPID" ] && { kill "$XPID" 2>/dev/null; wait "$XPID" 2>/dev/null; }
    fi
    rm -rf "$W"
    if [ -n "$LOCAL" ]; then
        [ -e "$W" ] && { echo "$W is still there"; rc=1; at=cleanup; }
        if [ -n "$LBEFORE" ]; then
            NEW=$(comm -13 <(echo "$LBEFORE") <(here_leftovers) | sed '/^$/d')
            if [ -n "$NEW" ]; then echo "left in /tmp or /var/tmp:"; echo "$NEW"; rc=1; at=cleanup
            else echo "nothing left in /tmp or /var/tmp"; fi
        fi
        echo "free space: $(free_mb) MB"
    fi
    echo
    if [ "$rc" != 0 ]; then echo "RESULT: FAILED $V ($at)"
    elif [ -n "$LOCAL" ]; then
        echo "DEFERRED: the AppImage update $PREV -> $V by AppImageUpdate on the test machine, the result the release's file | WHY: $LOCAL"
        echo "DEFERRED: the updated AppImage started on the test machine (another distribution, nothing of the build) and nothing left outside the test folder there | WHY: $LOCAL"
        echo "REMAINING: scripts/release/verify-release.sh $V $PREV"
        echo "RESULT: PARTIAL $V"
    else echo "RESULT: OK $V"; fi
    exit "$rc"
}
published() {
    note published "the published release (scripts/release/check-published.sh)"
    scripts/release/check-published.sh "$V" "$W" || fail "the published release"
}
reproducible() {
    note reproducible "the packages built again by the release build of the tag"
    local run job
    run=$(gh run list -w Build -b "v$V" -L 1 --json databaseId,conclusion -q '.[0] | select(.conclusion == "success") | .databaseId')
    [ -n "$run" ] || fail "no successful release build of v$V"
    job=$(gh run view "$run" --json jobs -q '.jobs[] | select(.name | startswith("Reproducible")) | select(.conclusion == "success") | .databaseId')
    [ -n "$job" ] || fail "the reproducible job of run $run did not pass"
    gh run view "$run" --job "$job" --log > "$W/repro.log" || fail "no log of job $job"
    sed -nE 's/.*\b([0-9a-f]{64})  (\S+)\s*$/\1  \2/p' "$W/repro.log" | sort -u > "$W/repro.sums"
    sort -u "$W/dl/SHA256SUMS" > "$W/published.sums"
    echo "run $run, job $job, built again:"; cat "$W/repro.sums"
    [ "$(wc -l < "$W/published.sums")" -ge 4 ] || fail "SHA256SUMS has too few lines"
    diff "$W/published.sums" "$W/repro.sums" || fail "the packages built again are not the published ones"
    echo "every published file is the same as the one built again"
}
local_update() {
    note update "the AppImage update $PREV -> $V on this computer"
    bash scripts/release/appimage-update-check.sh "$PREV" "$V" "$W/aiu" 2>&1 \
        | sed -E 's/\x1b\[[0-9;]*[A-Za-z]//g; s/\r/\n/g; s/\?[^ ]*//' | grep -v '% done' || fail "the update"
    [ "$(sha256sum < "$W/aiu/RolidSCP-$V-x86_64.AppImage" | cut -d' ' -f1)" = "$(sha256sum < "$W/dl/RolidSCP-$V-x86_64.AppImage" | cut -d' ' -f1)" ] \
        || fail "the updated AppImage is not the release's"
    echo "the updated AppImage is the release's file"

    note start "the updated AppImage starts and logs its version (throwaway HOME, its own Xvfb)"
    local d h n
    command -v Xvfb > /dev/null || fail "no Xvfb"
    for n in $(seq 90 120); do [ -e "/tmp/.X$n-lock" ] || [ -e "/tmp/.X11-unix/X$n" ] || break; done
    Xvfb ":$n" -screen 0 1280x800x24 -nolisten tcp > "$W/xvfb.log" 2>&1 & XPID=$!
    for _ in $(seq 50); do [ -e "/tmp/.X11-unix/X$n" ] && break; sleep 0.1; done
    [ -e "/tmp/.X11-unix/X$n" ] || fail "Xvfb did not start"
    d=$W/run; h=$d/h; mkdir -p "$h" "$d/t"
    setsid env -i PATH=/usr/bin:/bin DISPLAY=":$n" HOME="$h" XDG_CONFIG_HOME="$h/.config" \
        XDG_DATA_HOME="$h/.local/share" XDG_STATE_HOME="$h/.local/state" XDG_CACHE_HOME="$h/.cache" \
        XDG_RUNTIME_DIR="$d/t" TMPDIR="$d/t" APPIMAGE_EXTRACT_AND_RUN=1 NO_COLOR=1 \
        "$W/aiu/RolidSCP-$V-x86_64.AppImage" > "$d/out.txt" 2>&1 < /dev/null & APID=$!
    for _ in $(seq 300); do
        grep -qh 'RolidSCP start' "$h/.local/state/rolidscp/rolidscp.log" 2>/dev/null && break
        kill -0 "$APID" 2>/dev/null || break
        sleep 0.1
    done
    grep -h 'RolidSCP start' "$h/.local/state/rolidscp/rolidscp.log" 2>/dev/null | tee "$W/start.txt"
    grep -q "version=\"$V\"" "$W/start.txt" || { tail -20 "$d/out.txt"; fail "the updated AppImage does not log version $V"; }
    kill -0 "$APID" 2>/dev/null && echo "running in Xvfb :$n with HOME $h" || fail "the AppImage ended at once"
}
main() {
trap 'finish 1' EXIT
[ -n "$PREV" ] || { STEP=args; fail "no tag before v$V; give PREVIOUS"; }
echo "verify-release $V (the AppImage update from $PREV), checked out: $(git rev-parse --short HEAD)"
[ -n "$LOCAL" ] && echo "without the test machine: $LOCAL"

if [ -n "$LOCAL" ]; then
    note space "free space on this computer"
    echo "free space: $(free_mb) MB"
    [ "$(free_mb)" -ge 2048 ] || fail "less than 2 GB free under target/"
    LBEFORE=$(here_leftovers)
    [ -n "$LBEFORE" ] || LBEFORE=" "
    published
    reproducible
    local_update
    STEP=done
    finish 0
fi

note settings "the test machine"
[ -f internal/testmachine.env ] || fail "internal/testmachine.env is missing"
# shellcheck disable=SC1091
source internal/testmachine.env
: "${TM_HOST:?}" "${TM_USER:?}" "${TM_KEY:?}"
KH=${TM_KNOWN_HOSTS:-$W/known_hosts}
if [ -z "${TM_KNOWN_HOSTS:-}" ]; then
    ssh-keygen -F "$TM_HOST" -f ~/.ssh/known_hosts | grep -v '^#' > "$KH" || true
fi
[ -s "$KH" ] || fail "no known host key of the test machine"
COMMON=(-i "$TM_KEY" -o UserKnownHostsFile="$KH" -o StrictHostKeyChecking=yes -o BatchMode=yes
        -o ConnectTimeout=15)
OPTS=("${COMMON[@]}" -p "${TM_PORT:-22}")
SCP_OPTS=("${COMMON[@]}" -P "${TM_PORT:-22}")
R true || fail "cannot reach the test machine"
echo "reachable"

published
reproducible

note update "the AppImage update $PREV -> $V on the test machine"
BEFORE=$(leftovers) || fail "cannot list /tmp on the test machine"
REMOTE_DIR=$(R 'mktemp -d "$HOME/rolid-verify.XXXXXX"') || fail "no folder on the test machine"
echo "folder: $REMOTE_DIR"
scp -q "${SCP_OPTS[@]}" scripts/release/appimage-update-check.sh "$TM_USER@$TM_HOST:$REMOTE_DIR/" \
    || fail "copying the check script"
R "bash '$REMOTE_DIR/appimage-update-check.sh' '$PREV' '$V' '$REMOTE_DIR/run'" 2>&1 \
    | sed -E 's/\x1b\[[0-9;]*[A-Za-z]//g; s/\r/\n/g; s/\?[^ ]*//' | grep -v '% done' || fail "the update"
GOT=$(R "sha256sum '$REMOTE_DIR/run/RolidSCP-$V-x86_64.AppImage'" | cut -d' ' -f1)
WANT_SUM=$(sha256sum "$W/dl/RolidSCP-$V-x86_64.AppImage" | cut -d' ' -f1)
[ "$GOT" = "$WANT_SUM" ] || fail "the updated AppImage is not the release's"
echo "the updated AppImage is the release's file"

note start "the updated AppImage starts and logs its version (throwaway HOME, no display)"
R "cd '$REMOTE_DIR' && mkdir -p h t && env -i PATH=/usr/bin:/bin HOME=\$PWD/h XDG_CONFIG_HOME=\$PWD/h/.config \
    XDG_DATA_HOME=\$PWD/h/.local/share XDG_STATE_HOME=\$PWD/h/.local/state XDG_CACHE_HOME=\$PWD/h/.cache \
    TMPDIR=\$PWD/t APPIMAGE_EXTRACT_AND_RUN=1 NO_COLOR=1 run/RolidSCP-$V-x86_64.AppImage > /dev/null 2>&1; \
    grep -h 'RolidSCP start' h/.local/state/rolidscp/rolidscp.log" > "$W/start.txt" || true
cat "$W/start.txt"
grep -q "version=\"$V\"" "$W/start.txt" || fail "the updated AppImage does not log version $V"

STEP=done
finish 0
}

main 2>&1 | tee "$LOG"
exit "${PIPESTATUS[0]}"

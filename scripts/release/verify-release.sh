#!/bin/bash
# The whole check of a published release, always all of it, after the release
# build of the tag has finished:
#
#   scripts/release/verify-release.sh VERSION [PREVIOUS]
#
#  1. scripts/release/check-published.sh: the GitHub release (not a draft,
#     exactly the six files, its text the release notes of the tag), the tag,
#     every file downloaded, SHA256SUMS.asc checked with the release key of the
#     tag, every checksum right
#  2. on the test machine: AppImageUpdate updates the AppImage of PREVIOUS
#     (default: the tag before) to VERSION (appimage-update-check.sh), the
#     result the same file as the release; it starts and logs VERSION, with a
#     throwaway HOME; then everything is deleted and nothing may be left
#     outside the test folder (/tmp, /var/tmp)
#
# The log goes to internal/mereni/VERSION/overeni-vydani.log and ends with
# "RESULT: OK VERSION" only when every step passed (the pre-commit hook asks
# for that line of the newest tag). The test machine comes from the ignored
# internal/testmachine.env: TM_HOST, TM_USER, TM_KEY, optional TM_PORT and
# TM_KNOWN_HOSTS (default: its lines from ~/.ssh/known_hosts). Needs gh, gpg,
# ssh, sha256sum.
set -uo pipefail
V=${1:?version, e.g. 0.9.1}
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$ROOT"
PREV=${2:-$(git tag -l 'v*' --sort=-v:refname | grep -A1 -x "v$V" | sed -n 2p | sed 's/^v//')}
OUT=internal/mereni/$V
LOG=$OUT/overeni-vydani.log
mkdir -p "$OUT"

W=$(mktemp -d "${TMPDIR:-/tmp}/rolid-verify.XXXXXX")
STEP=start
REMOTE_DIR=
fail() { echo "FAILED at $STEP: $*"; finish 1; }
note() { STEP=$1; echo; echo "== $(date '+%F %T') $*"; }
OPTS=()
R() { ssh "${OPTS[@]}" "$TM_USER@$TM_HOST" "$@"; }
leftovers() { R 'find /tmp /var/tmp -maxdepth 1 -mindepth 1 -user "$(id -un)" 2>/dev/null | sort'; }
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
    rm -rf "$W"
    echo
    if [ "$rc" = 0 ]; then echo "RESULT: OK $V"; else echo "RESULT: FAILED $V ($at)"; fi
    exit "$rc"
}
main() {
trap 'finish 1' EXIT
[ -n "$PREV" ] || { STEP=args; fail "no tag before v$V; give PREVIOUS"; }
echo "verify-release $V (the AppImage update from $PREV), checked out: $(git rev-parse --short HEAD)"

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

note published "the published release (scripts/release/check-published.sh)"
scripts/release/check-published.sh "$V" "$W" || fail "the published release"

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

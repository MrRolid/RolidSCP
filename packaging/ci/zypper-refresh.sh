#!/usr/bin/env bash
# Get the repository metadata of an openSUSE container ready for the install
# test (test-package.sh), so that a mirror caught in the middle of its
# synchronisation (repomd.xml naming a file the mirror does not have yet) does
# not fail the test:
#
#  - the repositories the test does not need (non-oss, the H.264 codec) are
#    disabled, fewer mirrors to depend on;
#  - the metadata are refreshed, and when that fails, the cached metadata are
#    dropped and the refresh is tried again after a pause (download.opensuse.org
#    sends each try to a mirror again), ZYPPER_TRIES times (default 6) every
#    ZYPPER_WAIT seconds (default 60);
#  - when every try fails, it fails: the install test is not skipped.
#
# openSUSE Tumbleweed changes every day and its main server can name files that
# are nowhere yet, for hours. There the test installs from the archive of the
# daily snapshots instead: the snapshot the image was made of (VERSION_ID), and
# when the archive does not have it or it is not complete, the nearest older
# ones (ZYPPER_SNAPSHOTS in all, default 4). All other repositories are disabled.
# The signatures are checked with the keys in the image, as always.
#
# The install afterwards uses zypper --no-refresh.
set -uo pipefail
TRIES=${ZYPPER_TRIES:-6}
WAIT=${ZYPPER_WAIT:-60}

ID='' VERSION_ID=''
. "${OS_RELEASE:-/etc/os-release}"

aliases() {
    zypper --non-interactive --xmlout lr | sed -nE 's/.*<repo alias="([^"]+)".*/\1/p'
}

if [ "$ID" = opensuse-tumbleweed ]; then
    ARCHIVE=http://download.opensuse.org/history
    for i in $(seq "$TRIES"); do
        listing=$(curl -fsSL --max-time 60 "$ARCHIVE/") && break
        echo "the archive of snapshots does not answer (try $i of $TRIES)"
        [ "$i" -lt "$TRIES" ] && sleep "$WAIT"
    done
    # Newest first, nothing newer than the image.
    # (The image has no awk.)
    snapshots=$(grep -oE '[0-9]{8}/' <<<"${listing:-}" | tr -d / | sort -ru |
        while read -r day; do [ "$day" -le "$VERSION_ID" ] && echo "$day"; done | head -n "${ZYPPER_SNAPSHOTS:-4}")
    if [ -z "$snapshots" ]; then
        echo "FAIL: the archive has no snapshot for Tumbleweed $VERSION_ID" >&2
        exit 1
    fi
    grep -qx "$VERSION_ID" <<<"$snapshots" || echo "snapshot $VERSION_ID is not in the archive, an older one is used"
    for alias in $(aliases); do
        zypper --non-interactive modifyrepo --disable "$alias" >/dev/null || exit 1
    done
    for snapshot in $snapshots; do
        zypper --non-interactive addrepo "$ARCHIVE/$snapshot/tumbleweed/repo/oss/" "snapshot-$snapshot" || exit 1
        # A second try for a break of the line; a missing file stays missing.
        for i in 1 2; do
            if zypper --non-interactive refresh "snapshot-$snapshot"; then
                echo "installing from snapshot $snapshot (the image is $VERSION_ID)"
                exit 0
            fi
            zypper --non-interactive clean --metadata >/dev/null
            [ "$i" = 2 ] || sleep "$WAIT"
        done
        echo "snapshot $snapshot cannot be used"
        zypper --non-interactive removerepo "snapshot-$snapshot" >/dev/null || exit 1
    done
    echo "FAIL: none of these snapshots can be used:" $snapshots >&2
    exit 1
fi

for alias in $(aliases); do
    case "$alias" in
    *non-oss* | *openh264*)
        echo "disabled, not needed by the test: $alias"
        zypper --non-interactive modifyrepo --disable "$alias" > /dev/null || exit 1
        ;;
    esac
done

for i in $(seq "$TRIES"); do
    if zypper --non-interactive refresh; then
        exit 0
    fi
    echo "the repository metadata could not be refreshed (try $i of $TRIES)"
    [ "$i" -lt "$TRIES" ] || break
    zypper --non-interactive clean --metadata > /dev/null
    echo "trying again in $WAIT s"
    sleep "$WAIT"
done
echo "FAIL: no repository metadata after $TRIES tries" >&2
exit 1

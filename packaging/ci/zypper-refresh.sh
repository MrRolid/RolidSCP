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
# The install afterwards uses zypper --no-refresh.
set -uo pipefail
TRIES=${ZYPPER_TRIES:-6}
WAIT=${ZYPPER_WAIT:-60}

for alias in $(zypper --non-interactive --xmlout lr | sed -nE 's/.*<repo alias="([^"]+)".*/\1/p'); do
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

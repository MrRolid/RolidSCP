# Refuse to start a test without enough free disk space (sourced).
#
#   need_free_space DIR...   every DIR (or, while it is not made yet, the folder
#                            it will be made in) needs FREE_SPACE_MIN_GB GB free
#                            (10^9 bytes) on its disk; otherwise the script ends
#                            with exit code 1 and says how much is free where
#
# A full disk truncated a source file in the middle of a build and made a test
# measure nothing (0.9.2). The minimum is set here, not taken from the
# environment. Tested by scripts/bench/test_free_space.py.
FREE_SPACE_MIN_GB=15
need_free_space() {
  local d at avail mount
  for d in "$@"; do
    at=$(realpath -m -- "$d")
    while [ ! -e "$at" ]; do at=$(dirname -- "$at"); done
    read -r avail mount < <(df -B1 --output=avail,target -- "$at" | tail -1)
    if [ "$avail" -lt $((FREE_SPACE_MIN_GB * 1000000000)) ]; then
      echo "only $(awk -v b="$avail" 'BEGIN { printf "%.1f", b / 1e9 }') GB free on $mount (for $d);" \
        "the tests need at least $FREE_SPACE_MIN_GB GB: free some space first" >&2
      exit 1
    fi
  done
}

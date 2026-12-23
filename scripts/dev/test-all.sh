#!/usr/bin/env bash
# The whole local set before a commit (docs: CLAUDE.md): clippy, then all tests
# of the workspace, the script tests and the release notes check. The tests are
# built once and run in groups side by side: about 1.5 minutes after the build instead of 5.
# Prints only what failed, and the logs' folder; ends with 1 when anything did.
#
# Usage: scripts/dev/test-all.sh
set -uo pipefail
cd "$(dirname "$0")/../.."
CARGO=${CARGO:-$(command -v cargo || echo "$HOME/.cargo/bin/cargo")}
OUT=target/test-all
rm -rf "$OUT"
mkdir -p "$OUT"
"$CARGO" clippy --workspace --all-targets --locked -- -D warnings >"$OUT/clippy.log" 2>&1 ||
  { tail -60 "$OUT/clippy.log"; echo "FAILED: clippy"; exit 1; }
"$CARGO" test --workspace --locked --no-run >"$OUT/build.log" 2>&1 ||
  { tail -60 "$OUT/build.log"; echo "FAILED: the build of the tests"; exit 1; }

declare -A PID
run() { # NAME COMMAND...
  local name=$1
  shift
  "$@" >"$OUT/$name.log" 2>&1 &
  PID[$name]=$!
}
# Always the whole workspace with other targets: the features stay the same, so
# nothing is built again. The names come from the folders: a new test file is never left out.
SSH=() REST=()
for t in $(for f in crates/*/tests/*.rs vendor/*/tests/*.rs; do [ -e "$f" ] && basename "$f" .rs; done | sort -u); do
  if [ "$t" = evil_server ]; then continue
  elif [ -e "crates/rolid-ssh/tests/$t.rs" ]; then SSH+=(--test "$t")
  else REST+=(--test "$t"); fi
done
T=("$CARGO" test --workspace --locked --no-fail-fast)
run ssh-evil "${T[@]}" --test evil_server
run ssh "${T[@]}" "${SSH[@]}"
run bins "${T[@]}" --bins
run rest "${T[@]}" --lib "${REST[@]}"
run doc "${T[@]}" --doc
run scripts bash -c 'r=0; for d in dev release bench; do python3 -m unittest discover -s scripts/$d || r=1; done
  python3 scripts/release/notes.py check || r=1; exit $r'
bad=0
for name in "${!PID[@]}"; do
  if ! wait "${PID[$name]}"; then
    bad=1
    echo "FAILED: $name ($OUT/$name.log)"
    grep -E "FAILED|panicked|^error|^FAIL|^ERROR" -A4 "$OUT/$name.log" | head -40
  fi
done
grep -hE "^test result:" "$OUT"/*.log | awk '{p += $4; f += $6; i += $8} END {print "tests: " p " passed, " f " failed, " i " ignored"}'
[ "$bad" = 0 ] && echo "ALL OK"
exit "$bad"

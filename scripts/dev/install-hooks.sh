#!/bin/bash
# Turns on the checks of this repository on this computer (run again after a
# fresh clone; running it twice changes nothing):
#
#   scripts/dev/install-hooks.sh [--reply-language cs]
#
# - git: core.hooksPath = scripts/dev/git-hooks (git_checks.py: no private
#   names or addresses, no Czech outside the Czech files, identity, English
#   commit messages without attribution, the last release verified; before a
#   push clippy as in CI and the script tests).
# - Claude Code: .claude/settings.local.json (not in git) gets the hooks of
#   claude_hooks.py: the program is never started with the real HOME, git hooks
#   are never skipped, and with --reply-language the answers are checked to be
#   in that language. Claude Code takes changed hooks after a restart (or after
#   a look at /hooks).
set -euo pipefail
REPLY_LANGUAGE=
case ${1:-} in
  --reply-language) REPLY_LANGUAGE=${2:?language, e.g. cs} ;;
  "") ;;
  *) sed -n '2,16p' "$0"; exit 2 ;;
esac
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$ROOT"

git config core.hooksPath scripts/dev/git-hooks
echo "git hooks: $(git config core.hooksPath)"

mkdir -p .claude
REPLY_LANGUAGE=$REPLY_LANGUAGE python3 - .claude/settings.local.json <<'EOF'
import json, os, sys
path = sys.argv[1]
data = {}
if os.path.exists(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
script = '"$CLAUDE_PROJECT_DIR"/scripts/dev/claude_hooks.py'
ours = {
    "PreToolUse": {"matcher": "Bash", "hooks": [
        {"type": "command", "command": f"python3 {script} guard-bash"}]},
}
lang = os.environ.get("REPLY_LANGUAGE", "")
if lang:
    ours["Stop"] = {"hooks": [
        {"type": "command", "command": f"ROLIDSCP_REPLY_LANGUAGE={lang} python3 {script} stop-language"}]}
hooks = data.setdefault("hooks", {})
for event in ("PreToolUse", "Stop"):
    # Drop earlier entries of this script, keep everything else.
    kept = [m for m in hooks.get(event, [])
            if not any("claude_hooks.py" in h.get("command", "") for h in m.get("hooks", []))]
    if event in ours:
        kept.append(ours[event])
    if kept:
        hooks[event] = kept
    else:
        hooks.pop(event, None)
with open(path + ".new", "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2)
    f.write("\n")
os.replace(path + ".new", path)
print(f"Claude Code hooks: {', '.join(sorted(ours))} in {path}")
EOF

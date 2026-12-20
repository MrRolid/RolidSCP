#!/usr/bin/env python3
"""Checks run by the git hooks in scripts/dev/git-hooks (scripts/dev/install-hooks.sh
turns them on with core.hooksPath).

  git_checks.py pre-commit        the staged changes: no private names or
                                  addresses, no Czech outside the Czech files,
                                  the author's identity, the last release verified
  git_checks.py commit-msg FILE   the message: English, no attribution lines
  git_checks.py pre-push          clippy as in CI, the script tests, the notes check

Private values never go into this file: they are read from the ignored
internal/ folder (internal/testmachine.env, internal/private-patterns.txt,
internal/git-identity) and from the local user name. On a clone without
internal/ only the general checks run.
"""
import getpass
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
INTERNAL = os.path.join(ROOT, "internal")

# Letters of Czech that none of the other seven languages of the program uses.
CZECH = re.compile("[\u011b\u0161\u010d\u0159\u017e\u016f\u0165\u010f\u0148\u00fd"
                   "\u011a\u0160\u010c\u0158\u017d\u016e\u0164\u010e\u0147\u00dd]")
CZECH_FILES = {"po/cs.po", "help/cs.md", "docs/README.cs.md"}
TEXT_FILES = re.compile(r"\.(md|po|sh|py|ya?ml|toml|txt)$")
PRIVATE_IP = re.compile(r"\b(?:10\.\d{1,3}|192\.168|172\.(?:1[6-9]|2\d|3[01]))\.\d{1,3}\.\d{1,3}\b")
DOC_FILES = re.compile(r"\.(md|po|ya?ml|txt)$")
ATTRIBUTION = re.compile(r"(?im)^\s*co-authored-by:|generated with \[?claude|claude\.ai/code|"
                         r"anthropic\.com|noreply@anthropic")


def git(*args, check=True):
    return subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True,
                          check=check).stdout


# ------------------------------------------------------------ private values

def env_values(path):
    out = {}
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
        for line in lines:
            m = re.match(r"\s*(?:export\s+)?([A-Z_][A-Z0-9_]*)=(.*)", line)
            if m:
                out[m.group(1)] = m.group(2).strip().strip("'\"")
    return out


def private_patterns(internal=INTERNAL, user=None):
    """Literal strings that must never be published."""
    pats = set()
    tm = env_values(os.path.join(internal, "testmachine.env"))
    for key in ("TM_HOST", "TM_USER"):
        if tm.get(key):
            pats.add(tm[key])
    if tm.get("TM_KEY"):
        pats.add(os.path.basename(tm["TM_KEY"]))
    extra = os.path.join(internal, "private-patterns.txt")
    if os.path.exists(extra):
        with open(extra, encoding="utf-8") as f:
            lines = f.read().splitlines()
        for line in lines:
            line = line.strip()
            if line and not line.startswith("#"):
                pats.add(line)
    user = user if user is not None else getpass.getuser()
    if len(user) >= 4:
        pats.add(user)
    return {p for p in pats if len(p) >= 4}


def added_lines(diff):
    """(file, line) for every added line of a unified diff."""
    path = None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
        elif line.startswith("+") and path:
            yield path, line[1:]


def diff_problems(diff, patterns):
    out = []
    for path, line in added_lines(diff):
        for p in patterns:
            if p.lower() in line.lower() or p.lower() in path.lower():
                out.append(f"{path}: a private name or address ({p[:3]}...): {line.strip()[:80]}")
        if DOC_FILES.search(path) and PRIVATE_IP.search(line):
            out.append(f"{path}: a private network address: {line.strip()[:80]}")
        if TEXT_FILES.search(path) and path not in CZECH_FILES and CZECH.search(line):
            out.append(f"{path}: Czech outside the Czech files: {line.strip()[:80]}")
    return out


# ------------------------------------------------------------ the last release

def latest_tag():
    tags = git("tag", "-l", "v*", "--sort=-v:refname").split()
    return tags[0] if tags else None


def release_verified(version, internal=INTERNAL):
    """The log of verify-release.sh says the release is verified: all of it
    ("RESULT: OK"), or all that could be done ("RESULT: PARTIAL", from
    verify-release.sh --without-test-machine) with every deferred step named
    and its reason ("DEFERRED: what | WHY: why"), the one command that verifies
    the rest ("REMAINING: ...") and no step failed."""
    log = os.path.join(internal, "mereni", version, "overeni-vydani.log")
    if not os.path.exists(log):
        return False
    with open(log, encoding="utf-8", errors="replace") as f:
        lines = [line.strip() for line in f]
    if f"RESULT: OK {version}" in lines:
        return True
    if f"RESULT: PARTIAL {version}" not in lines or any(l.startswith(f"RESULT: FAILED {version}") for l in lines):
        return False
    deferred = [l[len("DEFERRED:"):] for l in lines if l.startswith("DEFERRED:")]
    if not deferred:
        return False
    for d in deferred:
        what, sep, why = d.partition("| WHY:")
        if not sep or not what.strip() or not why.strip():
            return False
    return any(l.startswith("REMAINING:") and l[len("REMAINING:"):].strip() for l in lines)


def release_problem(internal=INTERNAL, tag=None):
    if not os.path.isdir(internal):
        return None
    tag = tag or latest_tag()
    if not tag:
        return None
    version = tag[1:]
    if release_verified(version, internal):
        return None
    return (f"release {version} is not verified yet: run scripts/release/verify-release.sh {version} "
            f"(the whole of it; without the test machine: --without-test-machine REASON) "
            f"before anything else is committed")


# ------------------------------------------------------------ identity

def identity_problem(internal=INTERNAL):
    path = os.path.join(internal, "git-identity")
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as f:
        want = f.read().strip()
    out = []
    for var in ("GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"):
        ident = re.sub(r"\s+\d+ [+-]\d{4}$", "", git("var", var).strip())
        if ident != want:
            out.append(f"{var} is {ident!r}, not the identity in internal/git-identity")
    return "; ".join(out) or None


# ------------------------------------------------------------ the commit message

def message_problems(text):
    body = "\n".join(l for l in text.splitlines() if not l.startswith("#"))
    out = []
    if ATTRIBUTION.search(body):
        out.append("the message has an attribution line (Co-Authored-By, Generated with, a link)")
    if CZECH.search(body):
        out.append("the message is not in English (Czech letters)")
    return out


# ------------------------------------------------------------ hooks

def pre_commit():
    problems = diff_problems(git("diff", "--cached", "-U0", "--no-color"), private_patterns())
    for p in (release_problem(), identity_problem()):
        if p:
            problems.append(p)
    return problems


def pre_push():
    cargo = os.path.expanduser("~/.cargo/bin/cargo")
    cargo = cargo if os.path.exists(cargo) else "cargo"
    steps = [
        [cargo, "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"],
        [sys.executable, "-m", "unittest", "discover", "-s", "scripts/dev", "-q"],
        [sys.executable, "-m", "unittest", "discover", "-s", "scripts/release", "-q"],
        [sys.executable, "-m", "unittest", "discover", "-s", "scripts/bench", "-q"],
        [sys.executable, "scripts/release/notes.py", "check"],
    ]
    for cmd in steps:
        if subprocess.run(cmd, cwd=ROOT).returncode != 0:
            return [f"failed: {' '.join(cmd)}"]
    return []


def main(argv):
    if len(argv) >= 2 and argv[1] == "pre-commit":
        problems = pre_commit()
    elif len(argv) == 3 and argv[1] == "commit-msg":
        with open(argv[2], encoding="utf-8") as f:
            problems = message_problems(f.read())
    elif len(argv) >= 2 and argv[1] == "pre-push":
        problems = pre_push()
    else:
        print(__doc__, file=sys.stderr)
        return 1
    for p in problems:
        print(f"{argv[1]}: {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

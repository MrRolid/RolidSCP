#!/usr/bin/env python3
"""Hooks for Claude Code working on this repository (scripts/dev/install-hooks.sh
turns them on in .claude/settings.local.json).

  claude_hooks.py guard-bash      PreToolUse on Bash: a command that starts the
                                  program (rolidscp, RolidSCP-*.AppImage) must
                                  give it a throwaway HOME. Run with the real
                                  HOME it writes its log and settings there.
  claude_hooks.py stop-language   Stop: the last answer to the user must be in
                                  the language set in ROLIDSCP_REPLY_LANGUAGE
                                  (only "cs" is known; unset = no check).

Both read the hook's JSON on stdin. Exit status 2 refuses (the reason goes to
stderr, which Claude Code shows to Claude); 0 lets it through.
"""
import json
import os
import pwd
import re
import shlex
import sys

# ---------------------------------------------------------------- guard-bash

ASSIGN = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*)=(.*)$", re.S)
SEPARATORS = {";", "&&", "||", "|", "&", "|&", ";;", "(", ")", "\n"}
REDIRECTS = {"<", ">", ">>", "<<<", ">&", "<&", "&>", "&>>", ">|"}
XDG = ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME")
# Wrappers that run their arguments as a command, with the options that take a value.
WRAPPERS = {
    "nohup": set(),
    "exec": {"-a"},
    "setsid": set(),
    "command": set(),
    "time": {"-f", "-o"},
    "dbus-run-session": {"--config-file", "--dbus-daemon"},
    "nice": {"-n", "--adjustment"},
    "ionice": {"-c", "-n", "-p"},
    "stdbuf": {"-i", "-o", "-e"},
    "taskset": set(),
    "unbuffer": set(),
    "sudo": {"-u", "-g", "-C", "-D", "-h", "-p", "-r", "-t", "-U"},
    "xvfb-run": {"-n", "--server-num", "-s", "--server-args", "-e", "--error-file", "-f",
                 "--auth-file", "-p", "--xauth-protocol", "-w", "--wait"},
}
# Tools that run a program somewhere among their arguments.
TRACERS = {"strace", "ltrace", "gdb", "valgrind", "perf", "heaptrack", "rr"}
SHELLS = {"bash", "sh", "dash", "zsh"}


def is_program(word):
    base = word.strip("`'\"").rsplit("/", 1)[-1]
    return base == "rolidscp" or re.match(r"(?i)^rolidscp.*\.appimage$", base) is not None


def real_homes():
    homes = {os.path.normpath(pwd.getpwuid(os.getuid()).pw_dir)}
    if os.environ.get("HOME"):
        homes.add(os.path.normpath(os.environ["HOME"]))
    return homes


def is_real_home(value):
    """True when HOME=value is the user's real home (or none at all)."""
    if value is None or value.strip() == "":
        return True  # unset or empty: the program falls back to the passwd entry
    v = value.strip()
    if v in ("~", "~/", "$HOME", "${HOME}", "$HOME/", "${HOME}/"):
        return True
    if "$" in v or "`" in v:
        return False  # another variable: cannot tell, scripts use their own folders
    return os.path.normpath(os.path.expanduser(v)) in real_homes()


def strip_heredocs(command):
    """Drops the bodies of here-documents: they are data, not commands."""
    out, lines, i = [], command.split("\n"), 0
    while i < len(lines):
        line = lines[i]
        out.append(line)
        ends = re.findall(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1", line)
        i += 1
        for _, word in ends:
            while i < len(lines) and lines[i].strip() != word:
                i += 1
            i += 1  # the closing word
    return "\n".join(out)


def tokens(command):
    lex = shlex.shlex(strip_heredocs(command).replace("\n", " \n "), posix=True,
                      punctuation_chars=";&|()<>")
    lex.whitespace = " \t\r"
    lex.whitespace_split = True
    return list(lex)


def simple_commands(toks):
    cur = []
    for t in toks:
        if t in SEPARATORS:
            if cur:
                yield cur
            cur = []
        else:
            cur.append(t)
    if cur:
        yield cur


class Env:
    def __init__(self, home=None, inherited=True):
        self.home = home
        self.inherited = inherited  # the hook's own environment reaches the program
        self.xdg = {}

    def copy(self):
        e = Env(self.home, self.inherited)
        e.xdg = dict(self.xdg)
        return e

    def set(self, name, value):
        if name == "HOME":
            self.home = value
        elif name in XDG:
            self.xdg[name] = value


def skip_redirects(words):
    out, i = [], 0
    while i < len(words):
        w = words[i]
        if w in REDIRECTS or re.fullmatch(r"\d*[<>]+&?", w):
            i += 2
            continue
        out.append(w)
        i += 1
    return out


def runs(words, env):
    """The program starts in this simple command: [(word, Env)]."""
    words = skip_redirects(words)
    env = env.copy()
    i = 0
    while i < len(words) and ASSIGN.match(words[i]):
        env.set(*ASSIGN.match(words[i]).groups())
        i += 1
    while i < len(words):
        base = words[i].rsplit("/", 1)[-1]
        if base == "env":
            i += 1
            while i < len(words):
                t = words[i]
                if t in ("-i", "--ignore-environment", "-"):
                    env.home, env.inherited, env.xdg = None, False, {}
                    i += 1
                elif t in ("-u", "--unset"):
                    if i + 1 < len(words):
                        env.set(words[i + 1], None)
                    i += 2
                elif t.startswith("--unset="):
                    env.set(t.split("=", 1)[1], None)
                    i += 1
                elif t in ("-C", "--chdir"):
                    i += 2
                elif t in ("-S", "--split-string"):
                    return runs(tokens(" ".join(words[i + 1:])), env)
                elif t == "--":
                    i += 1
                    break
                elif ASSIGN.match(t):
                    env.set(*ASSIGN.match(t).groups())
                    i += 1
                elif t.startswith("-"):
                    i += 1
                else:
                    break
            continue
        if base == "timeout":
            i += 1
            while i < len(words) and words[i].startswith("-"):
                i += 2 if words[i] in ("-s", "--signal", "-k", "--kill-after") else 1
            i += 1  # the duration
            continue
        if base in WRAPPERS:
            takes = WRAPPERS[base]
            i += 1
            while i < len(words) and words[i].startswith("-"):
                i += 2 if words[i] in takes else 1
            continue
        if base in TRACERS:
            return [(w, env) for w in words[i + 1:] if is_program(w)]
        if base in SHELLS:
            rest = words[i + 1:]
            if "-c" in rest and rest.index("-c") + 1 < len(rest):
                return check_command(rest[rest.index("-c") + 1], env)
            return []
        break
    if i < len(words) and is_program(words[i]):
        return [(words[i], env)]
    return []


def check_command(command, env=None):
    env = env or Env(home=os.environ.get("HOME"))
    try:
        toks = tokens(command)
    except ValueError:
        # Unbalanced quotes: look at the text itself.
        if re.search(r"(^|[\s;&|(`])(\S*/)?(rolidscp|RolidSCP\S*\.AppImage)(\s|$)", command) \
                and "HOME=" not in command:
            return [("rolidscp", Env())]
        return []
    found = []
    for words in simple_commands(toks):
        found += runs(words, env)
    return found


def problems(command):
    out = []
    for word, env in check_command(command):
        if is_real_home(env.home):
            out.append(f"{word} would run with the real HOME")
            continue
        if env.inherited:
            for name in XDG:
                if name not in env.xdg and os.environ.get(name):
                    out.append(f"{word} would use the real {name}={os.environ[name]}")
        real_xdg = {os.path.join(h, d) for h in real_homes()
                    for d in (".config", ".local/share", ".local/state", ".cache")}
        for name, value in env.xdg.items():
            if value and "$" not in value and os.path.normpath(os.path.expanduser(value)) in real_xdg:
                out.append(f"{word} would use the real {name}={value}")
    return out


def hook_bypass(command):
    """git commit/push past the repository's hooks (scripts/dev/git-hooks)."""
    try:
        toks = tokens(command)
    except ValueError:
        return "--no-verify" in command or "hooksPath" in command
    for words in simple_commands(toks):
        words = [w for w in words if not ASSIGN.match(w)]
        if not words or words[0].rsplit("/", 1)[-1] != "git":
            continue
        if any("hookspath" in w.lower() for w in words) or "--no-verify" in words:
            return True
        sub, i = "", 1
        while i < len(words):
            if words[i] in ("-C", "-c", "--git-dir", "--work-tree", "--namespace"):
                i += 2
            elif words[i].startswith("-"):
                i += 1
            else:
                sub = words[i]
                break
        if sub == "commit" and any(re.fullmatch(r"-[a-zA-Z]*n[a-zA-Z]*", w) for w in words):
            return True
    return False


def guard_bash(data):
    if data.get("tool_name") != "Bash":
        return 0
    command = (data.get("tool_input") or {}).get("command") or ""
    if hook_bypass(command):
        print("Refused: git hooks may not be skipped or changed (--no-verify, -n, core.hooksPath). "
              "Fix what the hook reports instead. See CLAUDE.md.", file=sys.stderr)
        return 2
    found = problems(command)
    if not found:
        return 0
    print("Refused: " + "; ".join(found) + ".\n"
          "Start the program only with a throwaway HOME (and XDG_* folders) in the scratchpad, "
          "e.g. env -i PATH=/usr/bin:/bin HOME=$T/home XDG_RUNTIME_DIR=$T/run DISPLAY=... rolidscp, "
          "or through scripts/bench/*.sh, which make their own. See CLAUDE.md.", file=sys.stderr)
    return 2


# ------------------------------------------------------------ stop-language

# Czech letters (written as escapes: no Czech outside the Czech files).
CZECH = re.compile("[\u011b\u0161\u010d\u0159\u017e\u00fd\u00e1\u00ed\u00e9\u016f\u00fa\u0165\u010f\u0148"
                   "\u011a\u0160\u010c\u0158\u017d\u00dd\u00c1\u00cd\u00c9\u016e\u00da\u0164\u010e\u0147]")


def prose(text):
    text = re.sub(r"```.*?```", " ", text, flags=re.S)
    text = re.sub(r"`[^`\n]*`", " ", text)
    text = re.sub(r"https?://\S+", " ", text)
    text = re.sub(r"(?:~|\.{0,2})?/[\w./-]+", " ", text)  # paths
    return text


def last_answer(transcript_path):
    """The text Claude wrote after the last message to it (not a tool result)."""
    texts = []
    with open(transcript_path, encoding="utf-8") as f:
        for line in f:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            msg = e.get("message") or {}
            content = msg.get("content")
            if e.get("type") == "user":
                if isinstance(content, str) or any(
                        isinstance(c, dict) and c.get("type") == "text" for c in content or []):
                    texts = []
            elif e.get("type") == "assistant" and isinstance(content, list):
                texts += [c.get("text", "") for c in content if isinstance(c, dict) and c.get("type") == "text"]
    return "\n".join(texts)


def wrong_language(text, language):
    if language != "cs":
        return False
    p = prose(text)
    letters = sum(ch.isalpha() for ch in p)
    return letters >= 60 and not CZECH.search(p)


def stop_language(data):
    language = os.environ.get("ROLIDSCP_REPLY_LANGUAGE", "")
    if not language or data.get("stop_hook_active"):
        return 0
    path = data.get("transcript_path")
    if not path or not os.path.exists(path):
        return 0
    if wrong_language(last_answer(path), language):
        print("Your last answer to the user is not in Czech. The user writes Czech and wants "
              "answers in Czech, also after the context was summarized in English. "
              "Write the answer again in Czech.", file=sys.stderr)
        return 2
    return 0


def main(argv):
    if len(argv) != 2 or argv[1] not in ("guard-bash", "stop-language"):
        print(__doc__, file=sys.stderr)
        return 1
    try:
        data = json.load(sys.stdin)
    except ValueError:
        return 0
    return guard_bash(data) if argv[1] == "guard-bash" else stop_language(data)


if __name__ == "__main__":
    sys.exit(main(sys.argv))

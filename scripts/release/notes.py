#!/usr/bin/env python3
"""The summary of a release, made from ROADMAP.md and docs/releases/<version>.md
so that nothing in them is left out, and the check that both agree.

  notes.py summary [VERSION]   prints the summary (default: the version in Cargo.toml)
  notes.py check   [VERSION]   fails when the release notes, the roadmap entry
                               and the news in the About dialog do not agree

The check (in CI and before every push): docs/releases/<v>.md exists with
"## New in <v>", ROADMAP.md has "- **<v> ...", every issue (#N) named in the
roadmap entry is in the notes and the other way round, and the About dialog
has news for <v>.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SKIPPED = {"Requirements", "Install", "License"}


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def cargo_version(text):
    m = re.search(r'(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"', text)
    return m.group(1) if m else None


def items(lines, indent):
    """Bullets at this indent, with their continuation lines joined."""
    out = []
    for line in lines:
        if line.startswith(" " * indent + "- "):
            out.append(line[indent + 2:].strip())
        elif out and line.startswith(" " * (indent + 2)) and line.strip() and \
                not line.strip().startswith("- "):
            out[-1] += " " + line.strip()
    return out


def roadmap_entry(text, version):
    """(title, [items]) of the roadmap entry "- **<version> Title:**", or None."""
    lines = text.splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"- \*\*" + re.escape(version) + r"\s+(.*?):?\*\*:?\s*$", line)
        if not m:
            continue
        body = []
        for nxt in lines[i + 1:]:
            if not nxt.startswith("  ") and nxt.strip():
                break
            body.append(nxt)
        return m.group(1).rstrip(":"), items(body, 2)
    return None


def notes_sections(text):
    """[(level, heading, [bullets])] of the release notes, without the fixed sections."""
    out, cur = [], None
    for line in text.splitlines():
        m = re.match(r"(#{2,3}) (.*)", line)
        if m:
            cur = (len(m.group(1)), m.group(2).strip(), [])
            if cur[1] not in SKIPPED:
                out.append(cur)
            continue
        if cur is not None and line.startswith("- "):
            cur[2].append(line[2:].strip())
        elif cur is not None and cur[2] and line.startswith("  ") and line.strip() \
                and not line.strip().startswith(("|", "- ")):
            cur[2][-1] += " " + line.strip()
    return out


def first_sentence(text, limit):
    first = re.split(r"(?<=[.;])\s", text, maxsplit=1)[0].rstrip(".;")
    return first if len(first) <= limit else first[:limit].rsplit(" ", 1)[0] + "..."


def lead(text, limit=160):
    """The bold lead of a bullet (with the rest of its sentence when it is short),
    or its first sentence."""
    m = re.match(r"\*\*(.+?)\*\*[:.]?\s*(.*)", text)
    if m:
        bold, rest = m.group(1).rstrip(":."), m.group(2)
        if len(bold) < 40 and rest:
            return f"{bold}: {first_sentence(rest, limit - len(bold))}"
        return bold
    return first_sentence(text, limit)


def issues(text):
    return set(re.findall(r"(?<![\w&])#(\d+)\b", text))


def problems(version, roadmap, notes, menu):
    out = []
    if notes is None:
        return [f"docs/releases/{version}.md is missing"]
    if not re.search(r"(?m)^## New in " + re.escape(version) + r"\b", notes):
        out.append(f"docs/releases/{version}.md has no \"## New in {version}\"")
    entry = roadmap_entry(roadmap, version)
    if entry is None:
        out.append(f"ROADMAP.md has no entry \"- **{version} ...\"")
    else:
        in_roadmap = issues(" ".join(entry[1]))
        in_notes = issues(notes)
        for n in sorted(in_roadmap - in_notes, key=int):
            out.append(f"issue #{n} is in the roadmap entry of {version} but not in its release notes")
        for n in sorted(in_notes - in_roadmap, key=int):
            out.append(f"issue #{n} is in the release notes of {version} but not in its roadmap entry")
    if not re.search(r'trc!\(\s*"news",\s*"' + re.escape(version) + r" ", menu):
        out.append(f"the About dialog has no news for {version} (crates/rolid-ui/src/app/menu.rs)")
    return out


def summary(version, roadmap, notes):
    out = [f"# RolidSCP {version}: summary",
           "", f"Made by scripts/release/notes.py from ROADMAP.md and docs/releases/{version}.md."]
    entry = roadmap_entry(roadmap, version)
    if entry:
        out += ["", f"## Roadmap: {entry[0]}"]
        out += [f"- {lead(i)}" for i in entry[1]]
    if notes:
        out += ["", "## Release notes"]
        for level, heading, bullets in notes_sections(notes):
            out.append(f"{'#' * (level + 1)} {heading}")
            out += [f"- {lead(b)}" for b in bullets]
    return "\n".join(out) + "\n"


def main(argv):
    if len(argv) < 2 or argv[1] not in ("summary", "check"):
        print(__doc__, file=sys.stderr)
        return 1
    version = argv[2] if len(argv) > 2 else cargo_version(read("Cargo.toml"))
    path = os.path.join(ROOT, "docs", "releases", f"{version}.md")
    notes = read(path) if os.path.exists(path) else None
    roadmap = read("ROADMAP.md")
    if argv[1] == "summary":
        sys.stdout.write(summary(version, roadmap, notes))
        return 0
    found = problems(version, roadmap, notes, read("crates/rolid-ui/src/app/menu.rs"))
    for p in found:
        print(f"notes check: {p}", file=sys.stderr)
    if not found:
        print(f"notes check: {version} ok")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

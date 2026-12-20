# Working on RolidSCP with Claude Code

Rules for an agent working in this repository. Most of them are checked by
scripts; what no script can check is written here. The owner's personal rules
and private details (machines, addresses, the language of the answers) are in
the ignored `internal/` folder:

@internal/claude-private.md

## Set up first

Run `scripts/dev/install-hooks.sh` once per clone (the owner adds
`--reply-language cs`). It turns on:

- the git hooks in `scripts/dev/git-hooks` (`scripts/dev/git_checks.py`): no
  private names or addresses in a commit, no Czech outside `po/cs.po`,
  `help/cs.md` and `docs/README.cs.md`, the commit identity, English commit
  messages without attribution lines, and no commit while the newest release
  is not verified; before a push clippy as in CI, the script tests and the
  release notes check;
- the Claude Code hooks (`scripts/dev/claude_hooks.py`, in the ignored
  `.claude/settings.local.json`): the program is never started with the real
  HOME, git hooks are never skipped, and the answers are in the owner's language.

Never skip or change the hooks (`--no-verify`, `-n`, `core.hooksPath`): fix what
they report.

## Running the program

- Only with a throwaway HOME and XDG folders, in the scratchpad or `target/`,
  with Xvfb or a nested compositor; never with the real HOME. This includes
  "harmless" runs such as `--version`: since 0.9.2 it creates nothing (ADR 0015),
  but the rule has no exception for it. The hook refuses such commands.
- `cargo run` and `cargo test` get `target/test-home` from `.cargo/config.toml`;
  `crates/rolid-config/tests/test_home.rs` fails if that is lost. Do not remove it.
- The scripts in `scripts/bench` and `scripts/compat` make their own HOME.
- Stop test processes only by the PID saved when they were started.

## Commits

- After each finished part: commit, push to main, wait for the CI run of the
  workflow "Build" for that commit to be green. Never commit when clippy or a test
  fails (the pre-push hook runs clippy; do not chain a commit after a check that
  can fail without stopping on its failure).
- Commit messages in English, no Co-Authored-By or other attribution.
- No machine names, addresses or user names in the repository, release notes or
  screenshots (only example.com, example.net, example.org, the user alex).

## Releases

1. Before a release: the kill, bad-line and two-copies tests (and the cable test
   when it is planned), results in `internal/mereni/<version>/`.
2. `docs/releases/<version>.md`, the roadmap entry and the news in the About
   dialog must agree: `scripts/release/notes.py check` (also in CI).
3. **A summary of a release for the owner is the output of
   `scripts/release/notes.py summary`, translated, never written from memory**:
   after the context was summarized, earlier work (for example the Wayland part of
   0.9.1) is no longer in view and gets left out.
4. Never create or push a tag. Give the owner the line, with the commit:
   `! git tag -a v<version> -m "RolidSCP <version>" <commit> && git push origin v<version>`.
5. **As soon as the release build of the tag is green, run
   `scripts/release/verify-release.sh <version>`, the whole of it, without being
   asked.** It downloads the release, checks the signature with
   `docs/release-key.asc`, the checksums and the files, updates the AppImage of the
   release before on the test machine with AppImageUpdate, starts it, deletes
   everything and checks that nothing was left outside the test folder. Its log
   in `internal/mereni/<version>/overeni-vydani.log` must end with
   `RESULT: OK <version>`; until then the pre-commit hook refuses commits. The CI
   workflow "Verify release" runs the public part after every tag on its own.
   Only when the owner says the test machine cannot be used:
   `verify-release.sh --without-test-machine "<why>" <version>` does all the rest
   on this computer and ends with `RESULT: PARTIAL <version>`, the deferred steps
   and why, and the one command for the rest (the whole check again), which the
   hook also takes; write the deferred part into `internal/odlozene-zkousky.md`.

## Steps the owner does by hand

- Physical steps (a network cable out and in, a computer put to sleep) are cued
  at the moment, not by clock times given in advance. Start
  `scripts/bench/outage.sh -p WAIT:LENGTH,...`, watch its output with Monitor and
  pass every `CUE:` line on to the owner at once ("now pull the cable out", "now
  plug it back in"). Say beforehand only roughly when the first cue comes.
- When root or apt is needed, write the exact commands and wait.

## The test machine

- Change nothing outside the test user's home folder; reinstall nothing; stay
  within the size limit in `internal/claude-private.md`.
- Every script that runs there keeps its temporary files inside its own folder
  (`TMPDIR`; `--appimage-extract-and-run` unpacks to TMPDIR and keeps it) and
  checks afterwards that nothing new is left in `/tmp` or `/var/tmp`, as
  `scripts/release/verify-release.sh` does.
- Its address, user and key are only in the ignored `internal/testmachine.env`.

## After the context was summarized

The summary is written in English and keeps only what it names. Before going on,
read this file and `internal/claude-private.md` again, answer in the owner's
language, and take open steps of a release from the list above, not from the
summary alone.

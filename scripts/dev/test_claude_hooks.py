#!/usr/bin/env python3
"""Tests of claude_hooks.py:  python3 -m unittest discover -s scripts/dev"""
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import claude_hooks as h  # noqa: E402

HOME = "/home/u"
CLEAN_ENV = {"HOME": HOME, "PATH": "/usr/bin:/bin"}


class GuardBash(unittest.TestCase):
    def setUp(self):
        p1 = mock.patch.dict(os.environ, CLEAN_ENV, clear=True)
        p2 = mock.patch.object(h, "real_homes", return_value={HOME})
        p1.start(), p2.start()
        self.addCleanup(p1.stop)
        self.addCleanup(p2.stop)

    def refused(self, command):
        return bool(h.problems(command))

    def test_runs_with_the_real_home_are_refused(self):
        for c in [
            "deb/usr/bin/rolidscp --version",  # the run that wrote to the real log (0.9.1)
            "cd /tmp/x && deb/usr/bin/rolidscp --version",
            "WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage",
            "target/release/rolidscp &",
            "rolidscp",
            "bash -c 'target/debug/rolidscp'",
            "sh -c \"cd /x; ./rolidscp\"",
            "xvfb-run -a -s '-screen 0 800x600x24' target/debug/rolidscp",
            "timeout 5 target/release/rolidscp",
            "nohup setsid target/release/rolidscp > log 2>&1 &",
            "strace -f target/release/rolidscp",
            "env -i PATH=/bin target/release/rolidscp",  # no HOME: the passwd entry is used
            "HOME= target/release/rolidscp",
            "HOME=~ target/release/rolidscp",
            "HOME=$HOME target/release/rolidscp",
            "HOME=/home/u target/release/rolidscp",
            "HOME=/home/u/ target/release/rolidscp",
            "env HOME=/tmp/t -u HOME target/release/rolidscp",
            "HOME=/tmp/t true; target/release/rolidscp",  # the assignment ends with its command
            "HOME=/tmp/t ./rolidscp; ./rolidscp",
            "(cd deb && usr/bin/rolidscp)",
            "x=$(echo 1) && RolidSCP-0.9.1-x86_64.AppImage --appimage-extract-and-run",
            "env HOME=/tmp/t XDG_CONFIG_HOME=/home/u/.config rolidscp",
            "echo 'unbalanced && rolidscp",
        ]:
            with self.subTest(c=c):
                self.assertTrue(self.refused(c), c)

    def test_runs_with_a_throwaway_home_pass(self):
        for c in [
            "env -i PATH=/usr/bin:/bin HOME=$H XDG_CONFIG_HOME=$H/.config ./RolidSCP-0.9.1-x86_64.AppImage",
            "HOME=/tmp/t target/release/rolidscp &",
            "HOME=\"$D/home\" XDG_RUNTIME_DIR=$D/run target/release/rolidscp",
            "timeout 5 env HOME=/tmp/t rolidscp",
            "env -i HOME=/home/u/RolidSCP/target/test-home rolidscp",  # below the real home is fine
            "xvfb-run -a env HOME=/tmp/t target/debug/rolidscp",
            "bash -c 'HOME=/tmp/t target/debug/rolidscp'",
        ]:
            with self.subTest(c=c):
                self.assertFalse(self.refused(c), c)

    def test_commands_that_only_name_the_program_pass(self):
        for c in [
            "ls -la target/release/rolidscp",
            "cp target/release/rolidscp /tmp/x/",
            "sha256sum RolidSCP-0.9.1-x86_64.AppImage rolidscp_0.9.1_amd64.deb",
            "chmod +x RolidSCP-0.9.1-x86_64.AppImage",
            "dpkg-deb -x rolidscp_0.9.1_amd64.deb out",
            "echo rolidscp; grep -n rolidscp Cargo.toml",
            "ssh -i k user@host 'rolidscp --version'",
            "scripts/bench/outage.sh -g 1 base /r out -- target/release/rolidscp",
            "./appimageupdatetool --appimage-extract-and-run RolidSCP-0.9.0-x86_64.AppImage",
            "cat > run.sh <<'EOF'\ntarget/release/rolidscp\nEOF\nchmod +x run.sh",
            "git log -- crates/rolid-ui/src/bin/rolidscp.rs",
            "~/.cargo/bin/cargo build --release --bin rolidscp",
            "readelf -d target/release/rolidscp | grep NEEDED",
        ]:
            with self.subTest(c=c):
                self.assertFalse(self.refused(c), c)

    def test_xdg_folders_of_the_real_environment_are_refused(self):
        with mock.patch.dict(os.environ, {"XDG_CONFIG_HOME": "/home/u/.config"}):
            self.assertTrue(self.refused("HOME=/tmp/t target/release/rolidscp"))
            self.assertFalse(self.refused("env -i HOME=/tmp/t target/release/rolidscp"))
            self.assertFalse(self.refused(
                "HOME=/tmp/t XDG_CONFIG_HOME=/tmp/t/c target/release/rolidscp"))

    def test_git_hooks_cannot_be_skipped(self):
        for c in ["git commit --no-verify -m x", "git -C /r commit -n -m x", "git commit -anm x",
                  "git push --no-verify origin main", "git -c core.hooksPath=/dev/null commit -m x",
                  "git config --unset core.hooksPath", "cd r && git commit -qn -m 'x'"]:
            with self.subTest(c=c):
                self.assertTrue(h.hook_bypass(c), c)
        for c in ["git commit -q -m 'no -n here'", "git -C /r commit -m x && git push -q origin main",
                  "git log -n 3", "git tag -n", "grep -n no-verify CLAUDE.md"]:
            with self.subTest(c=c):
                self.assertFalse(h.hook_bypass(c), c)
        err = io.StringIO()
        with mock.patch("sys.stderr", err):
            self.assertEqual(h.guard_bash({"tool_name": "Bash",
                                           "tool_input": {"command": "git commit --no-verify -m x"}}), 2)

    def test_the_hook_refuses_with_status_2_and_a_reason(self):
        data = {"tool_name": "Bash", "tool_input": {"command": "target/release/rolidscp"}}
        err = io.StringIO()
        with mock.patch("sys.stderr", err):
            self.assertEqual(h.guard_bash(data), 2)
        self.assertIn("throwaway HOME", err.getvalue())
        self.assertEqual(h.guard_bash({"tool_name": "Bash", "tool_input": {"command": "ls"}}), 0)
        self.assertEqual(h.guard_bash({"tool_name": "Read", "tool_input": {}}), 0)


def transcript(entries):
    f = tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False, encoding="utf-8")
    for e in entries:
        f.write(json.dumps(e) + "\n")
    f.close()
    return f.name


def user(text):
    return {"type": "user", "message": {"role": "user", "content": text}}


def tool_result():
    return {"type": "user", "message": {"role": "user", "content": [
        {"type": "tool_result", "tool_use_id": "x", "content": "ok"}]}}


def said(text):
    return {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": text}]}}


ENGLISH = ("The cable test is running since 15:35:42. Pull the cable of the test machine "
           "three minutes after the start for thirty seconds, then plug it back in.")
# Czech, as escapes (no Czech outside the Czech files).
CZECH = ("Zkou\u0161ka b\u011b\u017e\u00ed od 15:35:42. Kabel testovac\u00edho stroje vyt\u00e1hn\u011bte t\u0159i minuty po startu "
         "na t\u0159icet sekund a pak ho zastr\u010dte zp\u011bt.")


class StopLanguage(unittest.TestCase):
    def run_hook(self, entries, language="cs", active=False):
        path = transcript(entries)
        self.addCleanup(os.unlink, path)
        with mock.patch.dict(os.environ, {"ROLIDSCP_REPLY_LANGUAGE": language}), \
                mock.patch("sys.stderr", io.StringIO()):
            return h.stop_language({"transcript_path": path, "stop_hook_active": active})

    def test_an_english_answer_is_sent_back(self):
        self.assertEqual(self.run_hook([user("start"), said(ENGLISH)]), 2)

    def test_a_czech_answer_passes(self):
        self.assertEqual(self.run_hook([user("start"), said(CZECH)]), 0)

    def test_the_whole_answer_after_the_last_message_counts(self):
        # Czech text before a tool call and English after it: Czech is there.
        self.assertEqual(self.run_hook([user("x"), said(CZECH), tool_result(), said("Done.")]), 0)
        # An English answer to an earlier message does not count any more.
        self.assertEqual(self.run_hook([user("x"), said(ENGLISH), user("y"), said(CZECH)]), 0)
        self.assertEqual(self.run_hook([user("x"), said(CZECH), user("y"), tool_result(),
                                        said(ENGLISH)]), 2)

    def test_short_answers_code_and_paths_are_not_judged(self):
        self.assertEqual(self.run_hook([user("x"), said("OK.")]), 0)
        self.assertEqual(self.run_hook([user("x"), said(
            "```\ngit tag -a v0.9.1 -m \"RolidSCP 0.9.1\" 3129588 && git push origin v0.9.1\n```\n"
            "`/home/u/RolidSCP/internal/mereni/0.9.1/README.md`")]), 0)

    def test_off_without_a_language_and_after_one_refusal(self):
        self.assertEqual(self.run_hook([user("x"), said(ENGLISH)], language=""), 0)
        self.assertEqual(self.run_hook([user("x"), said(ENGLISH)], active=True), 0)


if __name__ == "__main__":
    unittest.main()

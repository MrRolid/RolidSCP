#!/usr/bin/env python3
"""Tests of git_checks.py:  python3 -m unittest discover -s scripts/dev"""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import git_checks as g  # noqa: E402

# Czech, as escapes (no Czech outside the Czech files).
CZECH_LINE = "Kabel vyt\u00e1hn\u011bte te\u010f."


def diff(path, *lines):
    return (f"diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -0,0 +1 @@\n"
            + "".join(f"+{l}\n" for l in lines))


class Private(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        with open(os.path.join(self.dir.name, "testmachine.env"), "w") as f:
            f.write("# a comment\nTM_HOST=203.0.113.7\nTM_USER=tester\nTM_KEY=/home/me/.ssh/tester_key\n")
        with open(os.path.join(self.dir.name, "private-patterns.txt"), "w") as f:
            f.write("# names\nbuildbox-7\n\n")
        self.pats = g.private_patterns(self.dir.name, user="someone")

    def test_patterns_come_from_the_ignored_files_and_the_user_name(self):
        self.assertEqual(self.pats, {"203.0.113.7", "tester", "tester_key", "buildbox-7", "someone"})
        self.assertEqual(g.private_patterns(os.path.join(self.dir.name, "none"), user="ab"), set())

    def test_private_values_are_found_in_any_file(self):
        for d in [diff("crates/x/src/lib.rs", "let host = \"203.0.113.7\";"),
                  diff("docs/releases/1.0.md", "Tested on BuildBox-7."),
                  diff("scripts/bench/x.sh", "ssh tester@host"),
                  diff("README.md", "/home/someone/RolidSCP")]:
            with self.subTest(d=d):
                self.assertTrue(g.diff_problems(d, self.pats))

    def test_private_network_addresses_in_documents(self):
        self.assertTrue(g.diff_problems(diff("docs/releases/1.0.md", "the server 192.168.1.20"), set()))
        self.assertTrue(g.diff_problems(diff("ROADMAP.md", "at 10.0.0.5"), set()))
        # Made-up addresses in code tests stay possible.
        self.assertFalse(g.diff_problems(diff("crates/x/src/t.rs", "(\"10.0.0.5\", 22)"), set()))
        self.assertFalse(g.diff_problems(diff("README.md", "1.10.0.5 and 127.0.0.1"), set()))

    def test_czech_only_in_the_czech_files(self):
        self.assertTrue(g.diff_problems(diff("README.md", CZECH_LINE), set()))
        self.assertTrue(g.diff_problems(diff("scripts/bench/x.sh", "# " + CZECH_LINE), set()))
        self.assertTrue(g.diff_problems(diff("po/de.po", "msgstr \"" + CZECH_LINE + "\""), set()))
        for path in ["po/cs.po", "help/cs.md", "docs/README.cs.md", "crates/x/src/tests.rs",
                     "packaging/rolidscp.desktop"]:
            with self.subTest(path=path):
                self.assertFalse(g.diff_problems(diff(path, CZECH_LINE), set()))
        # The other languages keep their letters.
        self.assertFalse(g.diff_problems(diff("help/pl.md", "Gr\u00f6\u00dfe \u017c\u00f3\u0142\u0107 \u00e1 \u00e9 \u00f1"), set()))

    def test_removed_lines_do_not_count(self):
        d = "--- a/README.md\n+++ b/README.md\n@@ -1 +0,0 @@\n-at 192.168.1.20 as tester\n"
        self.assertFalse(g.diff_problems(d, self.pats))


class Messages(unittest.TestCase):
    def test_attribution_and_czech_are_refused(self):
        self.assertTrue(g.message_problems("Fix x\n\nCo-Authored-By: Someone <a@b.c>\n"))
        self.assertTrue(g.message_problems("Fix x\n\nGenerated with [Claude Code](https://claude.ai/code)\n"))
        self.assertTrue(g.message_problems("Oprava: " + CZECH_LINE))
        self.assertFalse(g.message_problems("Trash: F8 moves local files to the trash\n\n# Please enter\n"))


class Release(unittest.TestCase):
    def test_the_latest_release_must_be_verified(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIn("verify-release.sh 9.9.9", g.release_problem(d, tag="v9.9.9"))
            os.makedirs(os.path.join(d, "mereni", "9.9.9"))
            log = os.path.join(d, "mereni", "9.9.9", "overeni-vydani.log")
            with open(log, "w") as f:
                f.write("== something\nRESULT: FAILED 9.9.9\n")
            self.assertTrue(g.release_problem(d, tag="v9.9.9"))
            with open(log, "a") as f:
                f.write("RESULT: OK 9.9.8\n")  # another version does not count
            self.assertTrue(g.release_problem(d, tag="v9.9.9"))
            with open(log, "a") as f:
                f.write("RESULT: OK 9.9.9\n")
            self.assertIsNone(g.release_problem(d, tag="v9.9.9"))
        # A clone without the private folder is not checked.
        self.assertIsNone(g.release_problem("/nonexistent/internal", tag="v9.9.9"))

    def partial(self, d, text):
        os.makedirs(os.path.join(d, "mereni", "9.9.9"), exist_ok=True)
        with open(os.path.join(d, "mereni", "9.9.9", "overeni-vydani.log"), "w") as f:
            f.write(text)
        return g.release_problem(d, tag="v9.9.9")

    def test_a_partial_verification_counts_only_with_what_was_deferred_and_why(self):
        rest = "REMAINING: scripts/release/verify-release.sh 9.9.9\n"
        deferred = "DEFERRED: the AppImage update on the test machine | WHY: the test machine is off\n"
        with tempfile.TemporaryDirectory() as d:
            self.assertIsNone(self.partial(d, "== published\n" + deferred + rest + "RESULT: PARTIAL 9.9.9\n"))
            # Nothing deferred, no reason, an empty reason or no command for the rest: not enough.
            self.assertTrue(self.partial(d, rest + "RESULT: PARTIAL 9.9.9\n"))
            self.assertTrue(self.partial(d, "DEFERRED: the update\n" + rest + "RESULT: PARTIAL 9.9.9\n"))
            self.assertTrue(self.partial(d, "DEFERRED: the update | WHY:  \n" + rest + "RESULT: PARTIAL 9.9.9\n"))
            self.assertTrue(self.partial(d, "DEFERRED:  | WHY: off\n" + rest + "RESULT: PARTIAL 9.9.9\n"))
            self.assertTrue(self.partial(d, deferred + "RESULT: PARTIAL 9.9.9\n"))
            # Another version, or a step that failed, does not count.
            self.assertTrue(self.partial(d, deferred + rest + "RESULT: PARTIAL 9.9.8\n"))
            self.assertTrue(self.partial(d, deferred + rest + "RESULT: FAILED 9.9.9 (published)\nRESULT: PARTIAL 9.9.9\n"))
            # The message says how to verify the rest.
            self.assertIn("verify-release.sh 9.9.9", self.partial(d, "RESULT: PARTIAL 9.9.9\n"))


if __name__ == "__main__":
    unittest.main()

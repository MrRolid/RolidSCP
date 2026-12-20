#!/usr/bin/env python3
"""Tests of verify-release.sh:  python3 -m unittest discover -s scripts/release"""
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "verify-release.sh")
sys.path.insert(0, os.path.join(HERE, "..", "dev"))
import git_checks  # noqa: E402


class WithoutTestMachine(unittest.TestCase):
    def test_a_reason_is_needed(self):
        for reason in ["", "  "]:
            r = subprocess.run(["bash", SCRIPT, "--without-test-machine", reason, "9.9.9"],
                               capture_output=True, text=True)
            self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
            self.assertIn("REASON", r.stderr)

    def test_the_partial_log_is_one_the_pre_commit_hook_takes(self):
        # The lines the script writes at the end of a partial check, with its
        # variables filled in, make a log the hook accepts.
        with open(SCRIPT, encoding="utf-8") as f:
            src = f.read()
        lines = re.findall(r'echo "((?:DEFERRED|REMAINING|RESULT: PARTIAL)[^"]*(?:\\"[^"]*)*)"', src)
        self.assertGreaterEqual(len([l for l in lines if l.startswith("DEFERRED")]), 1)
        fill = {"$V": "9.9.9", "$PREV": "9.9.8", "$LOCAL": "the test machine is off"}
        text = []
        for l in lines:
            for k, v in fill.items():
                l = l.replace(k, v)
            self.assertNotIn("$", l)
            text.append(l)
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "mereni", "9.9.9"))
            with open(os.path.join(d, "mereni", "9.9.9", "overeni-vydani.log"), "w") as f:
                f.write("== published\n" + "\n".join(text) + "\n")
            self.assertTrue(git_checks.release_verified("9.9.9", d), text)
            self.assertIn("REMAINING: scripts/release/verify-release.sh 9.9.9 9.9.8", text)


if __name__ == "__main__":
    unittest.main()

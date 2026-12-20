#!/usr/bin/env python3
"""Tests of packaging/ci/zypper-refresh.sh with a fake zypper:
python3 -m unittest discover -s scripts/release"""
import os
import subprocess
import tempfile
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
SCRIPT = os.path.join(ROOT, "packaging", "ci", "zypper-refresh.sh")

FAKE = r"""#!/bin/bash
echo "$*" >> "$FAKE_DIR/calls"
case "$*" in
*"--xmlout lr"*|*"-x lr"*)
  echo '<?xml version="1.0"?><stream><repo-list>'
  for a in repo-oss repo-non-oss repo-openh264 repo-update; do
    echo "<repo alias=\"$a\" name=\"$a\" enabled=\"1\"><url>http://example.org/$a</url></repo>"
  done
  echo '</repo-list></stream>'
  ;;
*refresh*)
  n=$(cat "$FAKE_DIR/fails" 2>/dev/null || echo 0)
  if [ "$n" -gt 0 ]; then echo $((n - 1)) > "$FAKE_DIR/fails"
    echo "[repo-oss|http://example.org/repo-oss] Failed to retrieve new repository metadata."; exit 4; fi
  ;;
esac
exit 0
"""


class ZypperRefresh(unittest.TestCase):
    def run_with(self, fails, tries=4):
        d = tempfile.mkdtemp()
        self.addCleanup(subprocess.run, ["rm", "-rf", d])
        with open(os.path.join(d, "zypper"), "w") as f:
            f.write(FAKE)
        os.chmod(os.path.join(d, "zypper"), 0o755)
        with open(os.path.join(d, "fails"), "w") as f:
            f.write(str(fails))
        env = dict(os.environ, PATH=d + ":" + os.environ["PATH"], FAKE_DIR=d,
                   ZYPPER_TRIES=str(tries), ZYPPER_WAIT="0")
        r = subprocess.run(["bash", SCRIPT], env=env, capture_output=True, text=True)
        with open(os.path.join(d, "calls")) as f:
            calls = f.read().splitlines()
        return r, calls

    def test_repositories_the_test_does_not_need_are_disabled(self):
        r, calls = self.run_with(0)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        disabled = [c for c in calls if "modifyrepo" in c]
        self.assertTrue(any("repo-non-oss" in c and "--disable" in c for c in disabled), calls)
        self.assertTrue(any("repo-openh264" in c and "--disable" in c for c in disabled), calls)
        self.assertFalse(any(c.endswith(" repo-oss") or c.endswith(" repo-update") for c in disabled), calls)
        # Disabled before the metadata are fetched.
        first_refresh = next(i for i, c in enumerate(calls) if "refresh" in c)
        self.assertLess(max(i for i, c in enumerate(calls) if "modifyrepo" in c), first_refresh)

    def test_a_mirror_that_fails_is_tried_again(self):
        r, calls = self.run_with(3, tries=4)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(len([c for c in calls if "refresh" in c]), 4)
        self.assertIn("try 1 of 4", r.stdout + r.stderr)

    def test_it_still_fails_when_every_try_fails(self):
        r, calls = self.run_with(10, tries=3)
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(len([c for c in calls if "refresh" in c]), 3)
        self.assertIn("Failed to retrieve", r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()

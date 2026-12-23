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


# The archive of the daily snapshots: a listing, or nothing when it does not answer.
FAKE_CURL = r"""#!/bin/bash
echo "$*" >> "$FAKE_DIR/curl"
[ -s "$FAKE_DIR/listing" ] || exit 22
cat "$FAKE_DIR/listing"
"""

# Knows the repositories it was given; a snapshot named in "broken" cannot be refreshed.
FAKE_TUMBLEWEED = r"""#!/bin/bash
echo "$*" >> "$FAKE_DIR/calls"
case "$*" in
*"--xmlout lr"*)
  echo '<?xml version="1.0"?><stream><repo-list>'
  for a in repo-oss repo-non-oss repo-openh264 repo-update; do
    echo "<repo alias=\"$a\" name=\"$a\" enabled=\"1\"><url>http://example.org/$a</url></repo>"
  done
  echo '</repo-list></stream>'
  ;;
*addrepo*) echo "$*" | grep -oE '[0-9]{8}' > "$FAKE_DIR/now" ;;
*refresh*)
  if grep -qx "$(cat "$FAKE_DIR/now" 2>/dev/null || echo none)" "$FAKE_DIR/broken"; then
    echo "File './repodata/appdata-icons.tar.gz' not found on medium"; exit 4; fi
  ;;
esac
exit 0
"""


class Tumbleweed(unittest.TestCase):
    """The snapshot of the archive that belongs to the image, never the daily
    changing repository (it failed three times on files a mirror did not have)."""

    def run_with(self, version, snapshots, broken=()):
        d = tempfile.mkdtemp()
        self.addCleanup(subprocess.run, ["rm", "-rf", d])
        files = {
            "zypper": FAKE_TUMBLEWEED,
            "curl": FAKE_CURL,
            "listing": "".join('<a href="./%s/">%s/</a>\n' % (x, x) for x in snapshots),
            "broken": "".join(x + "\n" for x in broken),
            "os-release": 'ID="opensuse-tumbleweed"\nVERSION_ID="%s"\n' % version,
        }
        for name, text in files.items():
            with open(os.path.join(d, name), "w") as f:
                f.write(text)
        for name in ("zypper", "curl"):
            os.chmod(os.path.join(d, name), 0o755)
        env = dict(os.environ, PATH=d + ":" + os.environ["PATH"], FAKE_DIR=d, ZYPPER_WAIT="0",
                   OS_RELEASE=os.path.join(d, "os-release"))
        r = subprocess.run(["bash", SCRIPT], env=env, capture_output=True, text=True)
        # Without a listing zypper is not called at all.
        with open(os.path.join(d, "calls"), "a+") as f:
            f.seek(0)
            calls = f.read().splitlines()
        used = [w for c in calls if "addrepo" in c for w in c.split() if "/history/" in w]
        return r, calls, used

    def test_the_snapshot_of_the_image_is_used_and_nothing_else(self):
        r, calls, used = self.run_with("20261221", ["20261219", "20261220", "20261221", "20261222"])
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(used, ["http://download.opensuse.org/history/20261221/tumbleweed/repo/oss/"])
        disabled = [c.split()[-1] for c in calls if "--disable" in c]
        self.assertEqual(disabled, ["repo-oss", "repo-non-oss", "repo-openh264", "repo-update"])
        self.assertFalse(any("no-gpg" in c or "auto-import" in c for c in calls), "signatures stay checked")

    def test_without_it_the_nearest_older_one(self):
        r, _, used = self.run_with("20261222", ["20261219", "20261220", "20261224"])
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual([u.split("/")[4] for u in used], ["20261220"])
        self.assertIn("20261222 is not in the archive", r.stdout)

    def test_an_incomplete_snapshot_is_left_for_an_older_one(self):
        r, _, used = self.run_with("20261221", ["20261219", "20261220", "20261221"], broken=["20261221"])
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(used[-1].split("/")[4], "20261220")

    def test_an_image_without_a_version_fails(self):
        r, _, used = self.run_with("", ["20261220", "20261221"])
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(used, [])

    def test_it_fails_when_no_snapshot_can_be_used(self):
        for snapshots, broken in ((["20261220", "20261221"], ["20261220", "20261221"]), (["20261225"], []), ([], [])):
            r, _, _ = self.run_with("20261221", snapshots, broken)
            self.assertNotEqual(r.returncode, 0, (snapshots, r.stdout))
            self.assertIn("FAIL", r.stderr)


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
                   ZYPPER_TRIES=str(tries), ZYPPER_WAIT="0", OS_RELEASE="/dev/null")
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

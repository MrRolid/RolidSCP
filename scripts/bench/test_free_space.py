#!/usr/bin/env python3
"""Tests of free-space.sh and of the test scripts that use it:
python3 -m unittest discover -s scripts/bench

A full disk truncated a source file in the middle of a build and made a test
measure nothing (0.9.2), so every test script refuses to start with less than
15 GB free, on the disk of its data folder and, when it builds, of the build.
"""
import os
import re
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
LIB = os.path.join(HERE, "free-space.sh")
GB = 10**9

# Every script that runs a test on this computer. Helpers that only a test
# script runs, and libraries, are listed apart; a new script has to be put in
# one of the two lists.
GUARDED = [
    "scripts/bench/badnet.sh",
    "scripts/bench/big.sh",
    "scripts/bench/big-remote.sh",
    "scripts/bench/gui-frames.sh",
    "scripts/bench/kill.sh",
    "scripts/bench/measure.sh",
    "scripts/bench/outage.sh",
    "scripts/bench/overnight.sh",
    "scripts/bench/proxy-tm.sh",
    "scripts/bench/space.sh",
    "scripts/bench/space-live.sh",
    "scripts/compat/distros.sh",
    "scripts/compat/gui-scenario.sh",
    "scripts/compat/servers.sh",
]
NOT_GUARDED = [
    "scripts/bench/free-space.sh",  # the check itself
    "scripts/bench/sshd-lib.sh",  # sourced by the test scripts
    "scripts/bench/test-home.sh",  # sourced by the test scripts
    "scripts/compat/inroot.sh",  # runs a command in a tree distros.sh or servers.sh unpacked
    "scripts/compat/rootfs.sh",  # unpacks an image for distros.sh or servers.sh
]
# The first line that writes, builds or starts something (naming the cargo to
# use is not running it).
WORK = re.compile(r"\bmkdir\b|\bcargo\b|\$CARGO\b|\bstart_sshd\b|\bunshare\b|\bXvfb\b|^\s*: >|\bcp\b|\bssh\b")
ASSIGNS_CARGO = re.compile(r"\s*CARGO=")


def fake_df(folder, avail):
    """A df that answers `avail` bytes free and writes down what it was asked."""
    path = os.path.join(folder, "df")
    with open(path, "w") as f:
        f.write(
            "#!/bin/sh\n"
            f'echo "$@" >>"{folder}/df-args"\n'
            "echo 'Avail Mounted on'\n"
            f"echo '{avail} /some/disk'\n"
        )
    os.chmod(path, 0o755)


def check(dirs, avail=None, minimum=None):
    """Sources the library, runs need_free_space DIRS, says whether it went on."""
    with tempfile.TemporaryDirectory() as t:
        env = dict(os.environ)
        if avail is not None:
            fake_df(t, avail)
            env["PATH"] = t + os.pathsep + env["PATH"]
        set_min = f"FREE_SPACE_MIN_GB={minimum}; " if minimum is not None else ""
        r = subprocess.run(
            ["bash", "-c", f'set -euo pipefail; . "$1"; shift; {set_min}need_free_space "$@"; echo went-on', "_", LIB, *dirs],
            env=env, capture_output=True, text=True, timeout=30,
        )
        asked = ""
        if os.path.exists(os.path.join(t, "df-args")):
            with open(os.path.join(t, "df-args")) as f:
                asked = f.read()
        return r, asked


class Library(unittest.TestCase):
    def test_less_than_15_gb_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            r, _ = check([d], avail=15 * GB - 1)
        self.assertNotEqual(r.returncode, 0)
        self.assertNotIn("went-on", r.stdout)
        self.assertIn("15 GB", r.stderr)
        self.assertIn("/some/disk", r.stderr)

    def test_15_gb_is_enough(self):
        with tempfile.TemporaryDirectory() as d:
            r, _ = check([d], avail=15 * GB)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("went-on", r.stdout)

    def test_every_folder_is_checked(self):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            r, asked = check([a, b], avail=20 * GB)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn(a, asked)
        self.assertIn(b, asked)

    def test_a_folder_not_made_yet_is_checked_where_it_will_be(self):
        with tempfile.TemporaryDirectory() as d:
            r, asked = check([os.path.join(d, "new", "deeper")], avail=20 * GB)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(asked.split()[-1], d)

    def test_the_real_df_is_understood(self):
        with tempfile.TemporaryDirectory() as d:
            ok, _ = check([d], minimum=0)
            too_much, _ = check([d], minimum=10**9)
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertNotEqual(too_much.returncode, 0)
        self.assertIn("GB", too_much.stderr)

    def test_the_minimum_is_not_taken_from_the_environment(self):
        with tempfile.TemporaryDirectory() as d:
            env_before = os.environ.get("FREE_SPACE_MIN_GB")
            os.environ["FREE_SPACE_MIN_GB"] = "0"
            try:
                r, _ = check([d], avail=GB)
            finally:
                if env_before is None:
                    del os.environ["FREE_SPACE_MIN_GB"]
                else:
                    os.environ["FREE_SPACE_MIN_GB"] = env_before
        self.assertNotEqual(r.returncode, 0)


class Scripts(unittest.TestCase):
    def test_every_script_is_listed(self):
        found = sorted(
            f"scripts/{d}/{n}"
            for d in ("bench", "compat")
            for n in os.listdir(os.path.join(ROOT, "scripts", d))
            if n.endswith(".sh")
        )
        self.assertEqual(found, sorted(GUARDED + NOT_GUARDED))

    def test_every_test_script_checks_before_it_starts(self):
        for name in GUARDED:
            with self.subTest(script=name):
                with open(os.path.join(ROOT, name)) as f:
                    lines = f.read().splitlines()
                body = [(i, l) for i, l in enumerate(lines) if not l.lstrip().startswith("#")]
                sources = [i for i, l in body if re.search(r'(\.|source) "[^"]*free-space\.sh"', l)]
                calls = [i for i, l in body if re.match(r"\s*need_free_space\b", l)]
                work = [i for i, l in body if WORK.search(l) and not ASSIGNS_CARGO.match(l)]
                self.assertTrue(sources, "does not source free-space.sh")
                self.assertTrue(calls, "does not call need_free_space")
                self.assertLess(sources[0], calls[0])
                if work:
                    self.assertLess(calls[0], work[0], f"line {work[0] + 1} runs first: {lines[work[0]]}")
                if any(re.search(r"\bcargo\b|\$CARGO\b", l) for _, l in body):
                    self.assertIn('"$ROOT"', lines[calls[0]], "builds, but does not check the disk of the build")


if __name__ == "__main__":
    unittest.main()

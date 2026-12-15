#!/usr/bin/env python3
"""Tests of the bad-line test's proxy scenarios and of stale.py:
python3 -m unittest discover -s scripts/bench

0.9.3 (ADR 0024): a frozen line through a SOCKS5 proxy (`ssh -D`) and through
a proxy command (`ssh -W`); with ROLIDSCP_NET_SFTP_TRACE the server's SFTP
trace is checked by stale.py for requests of an old session carried out after
the next connection was made.
"""
import os
import re
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
STALE = os.path.join(HERE, "stale.py")
BADNET = os.path.join(HERE, "badnet.sh")
BENCH_NET = os.path.join(ROOT, "crates", "rolid-ui", "src", "bench_net.rs")


def trace(lines):
    f = tempfile.NamedTemporaryFile("w", suffix=".log", delete=False)
    f.write("".join(l + "\n" for l in lines))
    f.close()
    return f.name


def stale(path):
    return subprocess.run(["python3", "-I", STALE, path], capture_output=True, text=True, timeout=30)


@unittest.skip("tests first (0.9.3): stale.py in scripts/bench")
class Stale(unittest.TestCase):
    def test_a_request_of_an_old_session_after_the_next_connection_is_found(self):
        p = trace([
            "10:00:00.000 100 session opened for local user alex from [127.0.0.1]",
            "10:00:00.100 101 session opened for local user alex from [127.0.0.1]",
            "10:00:01.000 101 open \"/w/up/big.bin.filepart\" flags WRITE,CREATE,TRUNCATE mode 0644",
            "10:01:30.000 200 session opened for local user alex from [127.0.0.1]",
            "10:01:30.100 201 session opened for local user alex from [127.0.0.1]",
            "10:01:31.000 101 open \"/w/up/big.bin.filepart\" flags WRITE,CREATE,TRUNCATE mode 0644",
            "10:01:31.500 101 session closed for local user alex from [127.0.0.1]",
        ])
        r = stale(p)
        os.unlink(p)
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertIn("requests carried out after the next connection: 1", r.stdout)

    def test_old_sessions_that_end_in_time_are_clean(self):
        p = trace([
            "10:00:00.000 100 session opened for local user alex from [127.0.0.1]",
            "10:00:01.000 100 open \"/w/up/a.filepart\" flags WRITE,CREATE,TRUNCATE mode 0644",
            "10:01:30.000 200 session opened for local user alex from [127.0.0.1]",
            "10:01:30.500 100 forced close \"/w/up/a.filepart\" bytes read 0 written 5",
            "10:01:30.600 100 session closed for local user alex from [127.0.0.1]",
            "10:01:31.000 200 open \"/w/up/a.filepart\" flags WRITE mode 0644",
        ])
        r = stale(p)
        os.unlink(p)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("requests carried out after the next connection: 0", r.stdout)

    def test_an_empty_trace_is_clean(self):
        p = trace([])
        r = stale(p)
        os.unlink(p)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)


@unittest.skip("tests first (0.9.3): the frozen line through a proxy")
class Badnet(unittest.TestCase):
    def setUp(self):
        with open(BADNET) as f:
            self.text = f.read()

    def scenarios(self):
        block = re.search(r"^SCENARIOS=\((.*?)^\)", self.text, re.S | re.M).group(1)
        return {m.group(1): m.group(3) for m in re.finditer(r'"([a-z_0-9]+)\|([^|]*)\|([^"]*)"', block)}

    def test_the_frozen_line_runs_through_a_socks_proxy_and_a_proxy_command(self):
        s = self.scenarios()
        self.assertEqual(s.get("frozen_socks"), "frozen")
        self.assertEqual(s.get("frozen_cmd"), "frozen")

    def test_the_proxy_scenarios_start_their_proxy_and_hand_it_to_the_program(self):
        self.assertRegex(self.text, r"ssh [^\n]*-D\b")
        self.assertRegex(self.text, r"-W %h:%p")
        self.assertIn("ROLIDSCP_NET_PROXY=", self.text)
        self.assertIn("ROLIDSCP_NET_PROXY_COMMAND=", self.text)
        with open(BENCH_NET) as f:
            bench = f.read()
        self.assertIn("ROLIDSCP_NET_PROXY", bench)
        self.assertIn("ROLIDSCP_NET_PROXY_COMMAND", bench)

    def test_the_sftp_trace_is_checked_for_late_requests(self):
        self.assertIn("stale.py", self.text)
        self.assertIn("stale_requests", self.text)


if __name__ == "__main__":
    unittest.main()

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

    def test_two_ways_switch_by_dropping_the_packets_of_one_way(self):
        """0.9.3 (ADR 0025): the connection takes the second way while the first
        drops its packets, and the reconnection after the second goes down
        starts from the first way again."""
        self.assertEqual(self.scenarios().get("ways"), "ways_switch")
        body = re.search(r"^ways_switch\(\) \{(.*?)\}$", self.text, re.M).group(1)
        self.assertLess(body.index("way_down 127.0.0.2"), body.index("way_down 127.0.0.3"))
        down = re.search(r"^way_down\(\) \{(.*?)^\}", self.text, re.S | re.M).group(1)
        self.assertRegex(down, r"u32 match ip dst \"\$1/32\"")
        self.assertRegex(down, r"u32 match ip src \"\$1/32\"")
        self.assertIn("loss 100%", down)
        self.assertIn('ROLIDSCP_NET_WAYS="127.0.0.2 127.0.0.3"', self.text)
        self.assertIn('SSHD_LISTEN_EXTRA="127.0.0.2 127.0.0.3"', self.text)
        with open(os.path.join(HERE, "sshd-lib.sh")) as f:
            self.assertIn("SSHD_LISTEN_EXTRA", f.read())
        with open(BENCH_NET) as f:
            bench = f.read()
        for word in ("ROLIDSCP_NET_WAYS", "connect_way", "last_way", "host_key_alias"):
            self.assertIn(word, bench)
        # The scenario fails unless it went by the second way, then the first.
        self.assertRegex(self.text, r"net\.ways\.connect_way")
        self.assertRegex(self.text, r"net\.ways\.last_way")

    def test_the_running_program_goes_through_a_bad_line(self):
        """0.9.4 (ADR 0027, 0028): the question before a copy that does not
        fit, the free space and the color scheme during transfers."""
        s = self.scenarios()
        self.assertEqual(s.get("app_outages"), "outages")
        self.assertEqual(s.get("app_frozen"), "frozen")
        self.assertEqual(s.get("app_check"), "frozen")
        self.assertEqual(s.get("app_everything"), "everything")
        self.assertIn('--exact "bench_net::$BENCH"', self.text)
        self.assertEqual(self.text.count("BENCH=bench_net_app"), 2)


class TestHome(unittest.TestCase):
    """The scripts start the test binary without cargo: a home of their own."""

    def test_the_scripts_give_the_program_a_throwaway_home(self):
        for name, binary in (("badnet.sh", '"$TEST_BIN" --ignored'), ("kill.sh", 'stage prepare prepare |')):
            with open(os.path.join(HERE, name)) as f:
                text = f.read()
            self.assertIn('use_test_home "$BASE/home"', text, name)
            self.assertLess(text.index('use_test_home "$BASE/home"'), text.index(binary), name)

    def test_every_folder_of_the_program_is_in_it(self):
        with tempfile.TemporaryDirectory() as d:
            r = subprocess.run(["bash", "-c", '. "$1/test-home.sh"; use_test_home "$2/h"; env', "_", HERE, d],
                               capture_output=True, text=True, timeout=30, check=True)
            env = dict(l.split("=", 1) for l in r.stdout.splitlines() if "=" in l)
            for v in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME", "XDG_RUNTIME_DIR",
                      "ROLIDSCP_CONFIG_DIR", "ROLIDSCP_STATE_DIR", "ROLIDSCP_LOG_DIR"):
                self.assertTrue(env[v].startswith(d + "/h"), f"{v}={env.get(v)}")


if __name__ == "__main__":
    unittest.main()

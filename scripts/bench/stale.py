#!/usr/bin/env python3
"""Requests of an old SFTP session carried out after the next connection was
made (late requests, ADR 0024), from the server's trace of the bad-line test
(ROLIDSCP_NET_SFTP_TRACE, see sshd-lib.sh):

    stale.py SFTP-TRACE.log

Each line of the trace is `HH:MM:SS.nnn PID message`. The SFTP sessions a
connection opens come within a few seconds of each other; the sessions of one
connection are its PIDs. For every connection but the last it prints how many
of its requests the server carried out after the next connection opened its
first session (closing a session or its files does not count). Exits with 1
when there is any.
"""
import sys

# Sessions opened within this many seconds belong to one connection.
SAME_CONNECTION_S = 5
NOT_REQUESTS = ("forced close", "session closed")


def seconds(t):
    h, m, s = t.split(":")
    return int(h) * 3600 + int(m) * 60 + float(s)


def main(path):
    lines = []
    with open(path, encoding="utf-8", errors="replace") as f:
        for l in f:
            parts = l.rstrip("\n").split(" ", 2)
            if len(parts) == 3:
                lines.append((seconds(parts[0]), parts[0], parts[1], parts[2]))
    conns = []
    for t, shown, pid, msg in lines:
        if not msg.startswith("session opened"):
            continue
        if conns and t - conns[-1][0] < SAME_CONNECTION_S:
            conns[-1][2].append(pid)
        else:
            conns.append((t, shown, [pid]))
    found = 0
    for i, (t, shown, pids) in enumerate(conns[:-1]):
        nt, nshown, _ = conns[i + 1]
        after = [(s, p, m) for tt, s, p, m in lines if p in pids and tt > nt]
        closed = [s for s, p, m in after if m.startswith("session closed")]
        late = [(s, p, m) for s, p, m in after if not m.startswith(NOT_REQUESTS)]
        found += len(late)
        print(f"connection {i + 1} {pids} opened {shown}; next connection {nshown}; "
              f"old sessions closed {closed}; requests carried out after the next connection: {len(late)}")
        for s, p, m in late[:10]:
            print("   ", s, p, m[:160])
    if not conns[:-1]:
        print("requests carried out after the next connection: 0 (no reconnection in the trace)")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))

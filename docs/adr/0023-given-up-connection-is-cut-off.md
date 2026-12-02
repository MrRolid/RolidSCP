# 0023. A given-up connection is cut off, not closed

- Status: Accepted (0.9.2); extended by 0024
- Sources: the bad-line test of 0.9.2 (scenario "frozen"); `crates/rolid-ssh/src/lib.rs`
  (`SshConnection::cut`), `crates/rolid-ssh/src/link.rs` (`Link::mark_lost`),
  `crates/rolid-ssh/tests/given_up.rs`; `scripts/bench/badnet.sh` (`ROLIDSCP_NET_SFTP_TRACE`)

## Context

[0007](0007-dead-connection-and-reconnection.md) gives a connection up when nothing comes from
the server for 15 s, and the transfer goes on over a new connection. Up to 0.9.1 the old
connection was then closed the usual way. The kernel keeps what it has not delivered yet (SFTP
requests: open a `.filepart`, write, close, rename) and goes on sending it, together with the end
of the connection, until the line comes back. The server still has the old connection and its
SFTP sessions, and carries the requests out, after the new connection already did the same work.

In the bad-line test of 0.9.2 the line was dead for 75 s in the middle of an upload of 200 small
files. Once in seven runs a stray file was left in the target folder and one file had other
content. In the passing runs, with every SFTP operation of the server logged, the old sessions
got the end of their connection about 7 s after the new connection had started, from the client's
kernel sending again. Their files were still open then. In those runs nothing came before the
end; in the failed run the requests the kernel still held came with it.

## Decision

- A connection that is given up for any reason (lost, stalled, not answering after a wake or a
  network change, closed by the SSH layer) is **cut off at once**. It is not closed the usual
  way. The program disconnects the socket (`connect` with `AF_UNSPEC`) and sets `SO_LINGER` to
  0 for the moment russh closes it. The kernel throws away everything not yet delivered and sends
  a reset.
- The program keeps a second descriptor of the socket, because russh owns the stream after the
  handshake.
- Through a jump host the server's requests travel inside the jump host's connection, so that
  one is cut off too.
- A connection the user ends normally (closing a tab, ending the program) is closed as before.

## Why

The server must never act on a request the program already gave up on. Once a connection is
replaced, its requests are either done by the new connection or not wanted. A transfer that
continues from a `.filepart` measures it again on the new connection
([0002](0002-part-files.md)). A late open with "truncate" would cut off the part the new
connection is writing, and a late rename would put an old file in place.

## Consequences

- The server sees "connection reset" instead of a clean end, once the line is back.
- Not covered:
  - Requests that already reached the server and wait in its SFTP process (a very slow disk) are
    still carried out.
  - A `ProxyCommand` (a program of its own) and a SOCKS5/HTTP proxy may still hold some data on
    their way.

## What breaks if it is simplified

- **Closing the usual way (or just dropping the connection):** the kernel delivers the old
  requests later, and files are changed after the transfer reported them as done.
- **Cutting off only on the stall limit:** a connection ended by russh's keepalive is closed the
  usual way.
- **Not keeping the second descriptor:** once russh has dropped the stream, there is nothing left
  to cut off.

## Open questions

- Should a transfer that continues after a reconnection write to a `.filepart` of its own (a new
  name per connection)? That would also protect against requests already waiting at the server.
  Answered (0.9.3) by [0024](0024-old-session-ended-on-the-server.md): the old session is ended
  on the server; a new part file only as the fallback through a proxy.

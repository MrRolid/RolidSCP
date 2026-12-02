# 0013. SOCKS5 and HTTP CONNECT proxies are set per saved server, never from the environment

- Status: Accepted (0.9.2); extended by 0026
- Sources: the owner's answers to the 0.9.2 questions 5, 6 and 10; 0012

## Context

Some networks reach servers only through a proxy. The environment variables `ALL_PROXY` and
`https_proxy` are meant for HTTP, and company proxies often do not allow port 22; a connection
that silently takes another way is hard to debug.

## Decision

- A saved server can have a proxy: SOCKS5 or HTTP CONNECT, address, port, optional user and
  password. Settings can give a default proxy for servers that have none ("no proxy" is a choice
  of its own).
- The environment variables are **not** read.
- Names are resolved by the proxy (SOCKS5 with the name, as `socks5h`; HTTP CONNECT always
  sends the name).
- The proxy password is kept only in the saved passwords.
- An HTTP proxy with a password over an unencrypted connection to the proxy is allowed only
  after a visible warning in the manager.
- The proxy is used only for the **first connection that leaves this computer**: the first jump
  host, or the server itself when it has none. `ProxyJump` and `ProxyCommand` exclude each other
  (0012); a proxy and `ProxyCommand` too.
- Tests: locally against a SOCKS5 server and a small HTTP CONNECT proxy in the test suite and
  `ssh -D`; on the test machine against `ssh -D` and `tinyproxy` run as the test user in its home
  folder. No real company proxy is available.

## Why

- A proxy per server is visible where the server is set; nothing changes behind the user's back.
- Resolving names at the proxy is what makes a proxy work for names only it can resolve.

## Consequences

- A user with `ALL_PROXY` set has to set the proxy in the program too.
- A proxy for a later hop (after a jump host) is not possible; that is what the jump host is for.

## What breaks if it is simplified

- Reading `ALL_PROXY`: SSH goes through an HTTP proxy that refuses port 22, and the connection
  fails for a reason the user does not see.
- Resolving names locally: names that only the proxy's network knows do not work, and DNS
  queries leave the computer around the proxy.
- A proxy on every hop: it is unclear from where the proxy is reached.

## Decided while implementing (0.9.2)

- The proxy of a route is the choice of the server connected to (its own, none, or the default);
  a jump host's own choice is not used when it serves as a jump host. A quick connection takes
  the default. Hosts of `~/.ssh/config`, and routes whose first connection is one of them or has a
  `ProxyCommand`, never get the default proxy: the file or the command decides the way.
- The proxy password is saved in the vault under `proxy:<server id>` (`proxy:default` for the
  default); it is not copied by "Duplicate". The vault keeps these entries when it prunes.
- The terminal (Ctrl+P): OpenSSH has no SOCKS5 with a password and no HTTP CONNECT of its own, so
  ssh gets this program as its `ProxyCommand` (`rolidscp --proxy-relay`). The relay asks for the
  proxy password through the same one-time offer as the ssh password (never on a command line, in
  an environment variable or a file).
- An HTTP proxy that answers a wrong password with `401` instead of `407` (tinyproxy does) is a
  refused password too.
- Settings → Default proxy… is a small dialog of its own; the server manager has the choice per
  server. Replaced in 0.9.3 by a section of the settings window ([0026](0026-default-proxy-in-the-settings-window.md)).

## Open questions

- None.

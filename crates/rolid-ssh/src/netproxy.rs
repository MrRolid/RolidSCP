//! SOCKS5 (RFC 1928, user and password RFC 1929) and HTTP CONNECT proxies
//! (ADR 0013). The name of the server goes to the proxy, which resolves it.
//! The proxy is used only for the first connection that leaves this
//! computer.

use rolid_text::txt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::{Proxy, ProxyKind, SshError};

/// The longest answer head an HTTP proxy may send.
const HTTP_HEAD_MAX: usize = 16 * 1024;

fn label(p: &Proxy) -> String {
    if p.host.contains(':') { format!("[{}]:{}", p.host, p.port) } else { format!("{}:{}", p.host, p.port) }
}

fn failed(p: &Proxy, server: &str, why: impl Into<rolid_text::Arg>) -> SshError {
    SshError::Other(txt!("the proxy {proxy} did not connect to {server}: {reason}", proxy = label(p), server = server.to_owned(), reason = why))
}

/// Asks `p` (already connected as `s`) for a connection to `host:port`.
pub(crate) async fn open(s: &mut TcpStream, p: &Proxy, host: &str, port: u16) -> Result<(), SshError> {
    let server = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    match p.kind {
        ProxyKind::Socks5 => socks5(s, p, host, port, &server).await,
        ProxyKind::HttpConnect => http(s, p, &server).await,
    }
}

async fn socks5(s: &mut TcpStream, p: &Proxy, host: &str, port: u16, server: &str) -> Result<(), SshError> {
    let io = |e: std::io::Error| failed(p, server, e.to_string());
    let auth = p.user.is_some();
    // Offered: no authentication, and user and password when there is one.
    let hello: &[u8] = if auth { &[5, 2, 0, 2] } else { &[5, 1, 0] };
    s.write_all(hello).await.map_err(io)?;
    let mut a = [0u8; 2];
    s.read_exact(&mut a).await.map_err(io)?;
    if a[0] != 5 {
        return Err(failed(p, server, txt!("it is not a SOCKS5 proxy")));
    }
    match a[1] {
        0 => {}
        2 if auth => {
            let user = p.user.as_deref().unwrap_or_default().as_bytes();
            let pass = p.password.as_deref().unwrap_or_default().as_bytes();
            if user.len() > 255 || pass.len() > 255 {
                return Err(failed(p, server, txt!("the user name or password is longer than 255 bytes")));
            }
            let mut m = vec![1, user.len() as u8];
            m.extend_from_slice(user);
            m.push(pass.len() as u8);
            m.extend_from_slice(pass);
            let r = s.write_all(&m).await;
            zeroize::Zeroize::zeroize(&mut m);
            r.map_err(io)?;
            let mut r = [0u8; 2];
            s.read_exact(&mut r).await.map_err(io)?;
            if r[1] != 0 {
                return Err(SshError::ProxyAuthFailed { proxy: label(p) });
            }
        }
        // It wants a user name and password we do not have (or a method we do not know).
        _ => return Err(SshError::ProxyAuthFailed { proxy: label(p) }),
    }
    // CONNECT with the name (or the address when one is given).
    let mut m = vec![5, 1, 0];
    match host.trim_matches(['[', ']']).parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(a)) => {
            m.push(1);
            m.extend_from_slice(&a.octets());
        }
        Ok(std::net::IpAddr::V6(a)) => {
            m.push(4);
            m.extend_from_slice(&a.octets());
        }
        Err(_) => {
            if host.len() > 255 {
                return Err(failed(p, server, txt!("the name is longer than 255 bytes")));
            }
            m.push(3);
            m.push(host.len() as u8);
            m.extend_from_slice(host.as_bytes());
        }
    }
    m.extend_from_slice(&port.to_be_bytes());
    s.write_all(&m).await.map_err(io)?;
    let mut r = [0u8; 4];
    s.read_exact(&mut r).await.map_err(io)?;
    if r[1] != 0 {
        let why = match r[1] {
            1 => txt!("general failure of the proxy"),
            2 => txt!("not allowed by the proxy's rules"),
            3 => txt!("network unreachable"),
            4 => txt!("host unreachable"),
            5 => txt!("connection refused"),
            6 => txt!("time to live expired"),
            7 => txt!("command not supported"),
            8 => txt!("address type not supported"),
            n => txt!("error {code}", code = n.to_string()),
        };
        return Err(failed(p, server, why));
    }
    // The bound address (not needed): skip it.
    let skip = match r[3] {
        1 => 4,
        4 => 16,
        3 => {
            let mut n = [0u8; 1];
            s.read_exact(&mut n).await.map_err(io)?;
            n[0] as usize
        }
        _ => return Err(failed(p, server, txt!("an answer that cannot be read"))),
    };
    let mut rest = vec![0u8; skip + 2];
    s.read_exact(&mut rest).await.map_err(io)?;
    Ok(())
}

async fn http(s: &mut TcpStream, p: &Proxy, server: &str) -> Result<(), SshError> {
    use base64ct::Encoding;
    let io = |e: std::io::Error| failed(p, server, e.to_string());
    let mut req = format!("CONNECT {server} HTTP/1.1\r\nHost: {server}\r\n");
    if let Some(u) = &p.user {
        let mut cred = format!("{u}:{}", p.password.as_deref().unwrap_or_default());
        req.push_str(&format!("Proxy-Authorization: Basic {}\r\n", base64ct::Base64::encode_string(cred.as_bytes())));
        zeroize::Zeroize::zeroize(&mut cred);
    }
    req.push_str("\r\n");
    let r = s.write_all(req.as_bytes()).await;
    zeroize::Zeroize::zeroize(&mut req);
    r.map_err(io)?;
    // The head of the answer, byte by byte: nothing of the SSH stream after it is read.
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= HTTP_HEAD_MAX {
            return Err(failed(p, server, txt!("an answer that cannot be read")));
        }
        s.read_exact(&mut b).await.map_err(io)?;
        head.push(b[0]);
    }
    let head = String::from_utf8_lossy(&head);
    let status = head.lines().next().unwrap_or_default().trim().to_owned();
    match status.split_whitespace().nth(1).and_then(|c| c.parse::<u16>().ok()) {
        Some(200..=299) => Ok(()),
        // 407 by the standard; tinyproxy answers a wrong password with 401.
        Some(401 | 407) => Err(SshError::ProxyAuthFailed { proxy: label(p) }),
        _ => Err(failed(p, server, status)),
    }
}

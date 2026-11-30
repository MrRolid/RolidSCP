//! An idle connection (nothing waits for the server) is noticed as lost within
//! the stall limit, and at once when asked after a network change (ADR 0016).

mod sshd;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use rolid_ssh::link::STALL_LIMIT;
use rolid_ssh::{Link, SshConnection, PROBE_TIMEOUT};

async fn env(name: &str, keepalive: Option<(Duration, usize)>) -> Option<(sshd::Sshd, sshd::Proxy, std::sync::Arc<Link>)> {
    let srv = sshd::Sshd::start(name)?;
    let proxy = sshd::Proxy::start(srv.port).await;
    srv.add_known_port(proxy.port);
    let mut params = srv.params(proxy.port);
    params.keepalive = keepalive;
    let conn = SshConnection::connect(&params).await.expect("connect");
    Some((srv, proxy, Link::new(conn)))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "tests first (0.9.2): idle connections, ADR 0016"]
async fn an_idle_connection_on_a_dead_line_is_lost_within_the_stall_limit() {
    // The program's own keepalive (no override).
    let Some((_srv, proxy, link)) = env("idle", None).await else { return };
    proxy.frozen.store(true, Ordering::SeqCst);
    let t = Instant::now();
    while link.state().is_up() && t.elapsed() < Duration::from_secs(60) {
        link.check();
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let took = t.elapsed();
    assert!(!link.state().is_up(), "still up after {took:?}");
    assert!(took <= STALL_LIMIT + Duration::from_secs(3), "noticed only after {took:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "tests first (0.9.2): idle connections, ADR 0016"]
async fn a_probe_gives_up_a_dead_connection_at_once() {
    // A keepalive of 3 minutes: only the probe can notice it in time.
    let Some((_srv, proxy, link)) = env("probe-dead", Some((Duration::from_secs(60), 3))).await else { return };
    let gen = link.generation();
    proxy.frozen.store(true, Ordering::SeqCst);
    let t = Instant::now();
    let up = link.probe(PROBE_TIMEOUT).await;
    let took = t.elapsed();
    assert!(!up, "the probe said a frozen line is up");
    assert!(!link.state().is_up());
    assert!(took >= PROBE_TIMEOUT - Duration::from_millis(200) && took < PROBE_TIMEOUT + Duration::from_secs(2), "{took:?}");
    assert_eq!(link.generation(), gen);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_probe_keeps_a_live_connection() {
    let Some((_srv, _proxy, link)) = env("probe-live", Some((Duration::from_secs(60), 3))).await else { return };
    let gen = link.generation();
    let t = Instant::now();
    assert!(link.probe(PROBE_TIMEOUT).await);
    assert!(t.elapsed() < Duration::from_secs(2), "{:?}", t.elapsed());
    assert!(link.state().is_up());
    assert_eq!(link.generation(), gen);
}

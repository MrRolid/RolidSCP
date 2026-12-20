//! The free space of a server panel is the available space of `df` on the
//! server, and the reserve is known (ADR 0027), against a real OpenSSH server.

mod sshd;

use rolid_core::Vfs;
use rolid_ssh::SshConnection;

/// `stat -f` of `path`: (blocks, free, available, block size).
fn statfs(path: &std::path::Path) -> (u64, u64, u64, u64) {
    let out = std::process::Command::new("stat").args(["-f", "-c", "%b %f %a %S"]).arg(path).output().expect("stat -f");
    let v: Vec<u64> = String::from_utf8_lossy(&out.stdout).split_whitespace().map(|n| n.parse().unwrap()).collect();
    (v[0], v[1], v[2], v[3])
}

/// Other programs write meanwhile: the numbers may move a little.
fn close(a: u64, b: u64, what: &str) {
    let tolerance = 256 << 20;
    assert!(a.abs_diff(b) <= tolerance, "{what}: {a} and {b} differ by more than 256 MiB");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "tests first: ADR 0027"]
async fn server_space_is_df_available_with_the_reserve() {
    let Some(srv) = sshd::Sshd::start("space") else { return };
    // The source tree is on a real disk (a temp folder is often tmpfs, without a reserve).
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let conn = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let fs = conn.sftp().await.unwrap();
    let sp = fs.space(&dir.to_string_lossy()).await.expect("statvfs").expect("OpenSSH offers statvfs");
    let (blocks, free, avail, bsize) = statfs(&dir);
    close(sp.avail, avail * bsize, "available");
    close(sp.free, free * bsize, "free with the reserve");
    assert_eq!(sp.total, blocks * bsize, "size");
    close(sp.reserved(), (free - avail) * bsize, "reserve");
}

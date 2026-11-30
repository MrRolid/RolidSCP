//! The commit the program is built from, for `--version` (ADR 0015). A build
//! outside a git checkout has none, unless ROLIDSCP_COMMIT is set.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}

fn main() {
    println!("cargo:rerun-if-env-changed=ROLIDSCP_COMMIT");
    if std::env::var_os("ROLIDSCP_COMMIT").is_some() {
        return;
    }
    // Built again when HEAD moves, also through a branch or packed refs.
    for p in ["HEAD", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", p]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", &r]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(c) = git(&["rev-parse", "--short=12", "HEAD"]) {
        println!("cargo:rustc-env=ROLIDSCP_COMMIT={c}");
    }
}

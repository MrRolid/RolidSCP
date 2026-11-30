//! The options of ADR 0015 run the real binary in an empty HOME: they print,
//! end with their code and leave HOME empty (no log, no configuration).

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Runs the program with `args` in an empty HOME without a display; ends it by
/// its own handle if it is still running after 20 s (it started the window).
fn run(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    run_with(home, args, &[])
}

fn run_with(home: &Path, args: &[&str], env: &[(&str, &str)]) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rolidscp"));
    cmd.args(args).env_clear().env("HOME", home).env("PATH", "/usr/bin:/bin").env("LANG", "C.UTF-8").envs(env.iter().copied());
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let out = child.wait_with_output().unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

fn left_in(home: &Path) -> Vec<String> {
    walk(home).into_iter().map(|p| p.strip_prefix(home).unwrap().display().to_string()).collect()
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut all = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            all.extend(walk(&p));
        }
        all.push(p);
    }
    all
}

#[test]
#[ignore = "tests first (0.9.2): command line options, ADR 0015"]
fn version_and_help_print_and_leave_home_empty() {
    for (args, code, out) in [(&["--version"][..], 0, "RolidSCP "), (&["--help"], 0, "--version")] {
        let home = tempfile::tempdir().unwrap();
        let (got, stdout, stderr) = run(home.path(), args);
        assert_eq!(got, Some(code), "{args:?}: stdout {stdout} stderr {stderr}");
        assert!(stdout.contains(out), "{args:?}: {stdout}");
        assert_eq!(left_in(home.path()), Vec::<String>::new(), "{args:?} created files");
    }
}

#[test]
#[ignore = "tests first (0.9.2): command line options, ADR 0015"]
fn an_unknown_option_ends_with_2_and_leaves_home_empty() {
    let home = tempfile::tempdir().unwrap();
    let (got, stdout, stderr) = run(home.path(), &["--verison"]);
    assert_eq!(got, Some(2), "stdout {stdout} stderr {stderr}");
    assert!(stderr.contains("--verison"), "{stderr}");
    assert_eq!(left_in(home.path()), Vec::<String>::new());
}

#[test]
fn the_password_helper_still_comes_first() {
    // ssh starts the helper with its prompt as the argument; with the helper's
    // environment the argument is not an unknown option.
    // "none": a notice, answered without reading anything.
    let home = tempfile::tempdir().unwrap();
    let sock = home.path().join("no-such-socket");
    let env = [("ROLIDSCP_ASKPASS", sock.to_str().unwrap()), ("ROLIDSCP_ASKPASS_TOKEN", "0"), ("SSH_ASKPASS_PROMPT", "none")];
    let (got, _, stderr) = run_with(home.path(), &["alex@example.com's password: "], &env);
    assert!(matches!(got, Some(0 | 1)), "{got:?} {stderr}");
    assert_eq!(left_in(home.path()), Vec::<String>::new());
}

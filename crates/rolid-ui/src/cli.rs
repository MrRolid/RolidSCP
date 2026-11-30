//! Command line options (ADR 0015): `--version` and `--help` print and end
//! without creating anything; an unknown option ends with code 2 instead of
//! opening the window. Checked before the log is opened.

use std::ffi::OsString;

/// What to do with the arguments.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// No arguments: start the program.
    Run,
    /// Print and end with `code`, without starting anything.
    Exit { code: i32, stdout: String, stderr: String },
}

/// The commit the program was built from, when the build knew it.
pub const COMMIT: Option<&str> = option_env!("ROLIDSCP_COMMIT");

/// `args` without the program's own name.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Action {
    let args: Vec<OsString> = args.into_iter().collect();
    let Some(first) = args.first() else { return Action::Run };
    // Only the language from the environment: nothing is read from disk.
    rolid_i18n::set_language(None, false, None);
    let shown = |a: &OsString| a.to_string_lossy().into_owned();
    if args.len() > 1 {
        return usage_error(&shown(&args[1]));
    }
    match first.to_str() {
        Some("--version" | "-V") => Action::Exit { code: 0, stdout: version_text(), stderr: String::new() },
        Some("--help" | "-h") => Action::Exit { code: 0, stdout: help_text(), stderr: String::new() },
        _ => usage_error(&shown(first)),
    }
}

fn version_text() -> String {
    let mut t = format!("RolidSCP {}\n", crate::version::full_version());
    if let Some(c) = COMMIT {
        t.push_str(&format!("commit {c}\n"));
    }
    t
}

fn help_text() -> String {
    format!(
        "{}\n\n{}\n  rolidscp\n  rolidscp --version\n  rolidscp --help\n\n{}\n  -V, --version  {}\n  -h, --help     {}\n",
        tr!("RolidSCP: a dual-panel file manager for local disks and SFTP servers."),
        tr!("Usage:"),
        tr!("Options:"),
        tr!("print the version and end"),
        tr!("print this help and end"),
    )
}

fn usage_error(arg: &str) -> Action {
    let stderr = format!(
        "rolidscp: {}\n{}\n",
        tr!("unknown option or argument “{arg}”", arg = arg),
        tr!("Try “rolidscp --help”."),
    );
    Action::Exit { code: 2, stdout: String::new(), stderr }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Action {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn no_arguments_start_the_program() {
        assert_eq!(run(&[]), Action::Run);
    }

    #[test]
    fn version_prints_the_version_and_ends_with_0() {
        let Action::Exit { code, stdout, stderr } = run(&["--version"]) else { panic!("--version started the program") };
        assert_eq!(code, 0);
        assert!(stderr.is_empty(), "{stderr}");
        let first = stdout.lines().next().unwrap_or_default();
        assert_eq!(first, format!("RolidSCP {}", crate::version::full_version()));
        if let Some(c) = COMMIT {
            assert!(stdout.contains(&format!("commit {c}")), "{stdout}");
        }
        assert!(stdout.ends_with('\n'));
    }

    #[test]
    fn help_names_every_option_and_ends_with_0() {
        for a in ["--help", "-h"] {
            let Action::Exit { code, stdout, stderr } = run(&[a]) else { panic!("{a} started the program") };
            assert_eq!(code, 0, "{a}");
            assert!(stderr.is_empty(), "{stderr}");
            for o in ["--version", "--help"] {
                assert!(stdout.contains(o), "{a}: {o} missing in {stdout}");
            }
        }
    }

    #[test]
    fn an_unknown_option_or_argument_ends_with_2_and_says_why() {
        for args in [&["--verison"][..], &["-x"], &["file.txt"], &["--version", "extra"], &["--version="]] {
            let Action::Exit { code, stdout, stderr } = run(args) else { panic!("{args:?} started the program") };
            assert_eq!(code, 2, "{args:?}");
            assert!(stdout.is_empty(), "{args:?}: {stdout}");
            assert!(stderr.contains(args.last().unwrap()), "{args:?}: {stderr}");
            assert!(stderr.contains("--help"), "{args:?}: {stderr}");
        }
    }

    #[test]
    fn an_argument_that_is_not_text_is_refused_not_a_panic() {
        use std::os::unix::ffi::OsStringExt;
        let Action::Exit { code, .. } = parse([OsString::from_vec(vec![0x2d, 0x2d, 0xff])]) else { panic!("started") };
        assert_eq!(code, 2);
    }
}

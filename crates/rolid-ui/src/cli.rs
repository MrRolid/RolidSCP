//! Command line options (ADR 0015): `--version` and `--help` print and end
//! without creating anything; an unknown option ends with code 2 instead of
//! opening the window. Checked before the log is opened.

// Tests first: removed with the implementation.
#![allow(dead_code)]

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
    let _ = args.into_iter();
    Action::Run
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
    #[ignore = "tests first (0.9.2): command line options, ADR 0015"]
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
    #[ignore = "tests first (0.9.2): command line options, ADR 0015"]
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
    #[ignore = "tests first (0.9.2): command line options, ADR 0015"]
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
    #[ignore = "tests first (0.9.2): command line options, ADR 0015"]
    fn an_argument_that_is_not_text_is_refused_not_a_panic() {
        use std::os::unix::ffi::OsStringExt;
        let Action::Exit { code, .. } = parse([OsString::from_vec(vec![0x2d, 0x2d, 0xff])]) else { panic!("started") };
        assert_eq!(code, 2);
    }
}

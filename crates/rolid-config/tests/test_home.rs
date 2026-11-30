//! `cargo test` and `cargo run` give the program a throwaway home folder
//! (.cargo/config.toml), so that no test and no trial run writes settings,
//! logs, keys or trash into the real one. This test fails when that is lost:
//! the config file deleted, or the tests started some other way.

use std::path::{Path, PathBuf};

fn test_home() -> PathBuf {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).unwrap();
    workspace.join("target").join("test-home")
}

#[test]
fn tests_run_in_the_throwaway_home_of_the_cargo_config() {
    let home = test_home();
    for var in ["HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME"] {
        let value = std::env::var_os(var).map(PathBuf::from).unwrap_or_default();
        assert!(
            value.starts_with(&home),
            "{var} is {value:?}, not in {home:?}: run the tests with cargo, which reads .cargo/config.toml"
        );
    }
}

#[test]
fn the_program_finds_its_folders_in_the_throwaway_home() {
    let home = test_home();
    // Unless a test sets them on purpose, the overrides are not set.
    if std::env::var_os("ROLIDSCP_CONFIG_DIR").is_none() {
        assert!(rolid_config::config_dir().starts_with(&home), "{:?}", rolid_config::config_dir());
    }
    if std::env::var_os("ROLIDSCP_STATE_DIR").is_none() {
        assert!(rolid_config::state_dir().starts_with(&home), "{:?}", rolid_config::state_dir());
    }
    if std::env::var_os("ROLIDSCP_LOG_DIR").is_none() {
        assert!(rolid_config::log_path().starts_with(&home), "{:?}", rolid_config::log_path());
    }
    assert!(std::env::home_dir().is_some_and(|h| h.starts_with(&home)));
}

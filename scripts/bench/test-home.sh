# A throwaway home for a test binary started without cargo (sourced).
#
#   use_test_home DIR   HOME, the XDG folders and the program's own folders
#                       (ROLIDSCP_CONFIG_DIR, _STATE_DIR, _LOG_DIR) in DIR
#
# Cargo gives the tests target/test-home (.cargo/config.toml); a script that
# starts the test binary itself has to do the same, or the program's code
# would write into the real home. Call it after the build (cargo and rustup
# need the real home).
use_test_home() {
  mkdir -p "$1/config" "$1/state" "$1/log" "$1/run"
  chmod 700 "$1/run"
  export HOME=$1 XDG_CONFIG_HOME="$1/.config" XDG_DATA_HOME="$1/.local/share" XDG_STATE_HOME="$1/.local/state" \
    XDG_CACHE_HOME="$1/.cache" XDG_RUNTIME_DIR="$1/run" \
    ROLIDSCP_CONFIG_DIR="$1/config" ROLIDSCP_STATE_DIR="$1/state" ROLIDSCP_LOG_DIR="$1/log"
}

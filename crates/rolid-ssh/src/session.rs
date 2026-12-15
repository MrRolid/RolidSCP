//! The server session of a connection (ADR 0024): the process of sshd that
//! serves it, learned right after the connection is made, so that after a
//! reconnection the new connection can end it and late requests of the
//! given-up connection are refused by the server.

use std::time::Duration;

/// The process of sshd serving one connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerSession {
    pub pid: u32,
    /// The process's start time as the server gives it (Linux: field 22 of
    /// `/proc/<pid>/stat`; elsewhere `ps -o lstart=`).
    pub start: String,
    /// The boot id of the server (Linux), so a start time of another boot
    /// never matches.
    pub boot: Option<String>,
}

/// What is known about the server session of a connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionInfo {
    /// Still being learned.
    Pending,
    Known(ServerSession),
    /// Not known, and why (for the log).
    Unknown(String),
}

/// How long learning the session may take; after it the session is unknown.
pub const LEARN_LIMIT: Duration = Duration::from_secs(10);

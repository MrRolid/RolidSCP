//! OpenSSH's `ProxyCommand` (ADR 0012): the connection goes over the standard
//! input and output of a command run with `sh -c`. Its standard error goes to
//! the log, and the last lines of it explain a failed connection. The child
//! is ended through its own handle when the connection ends; no other
//! process is touched.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rolid_text::txt;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::SshError;

/// The lines of standard error kept to explain a failure.
const KEEP_LINES: usize = 5;

/// The running command; dropping it ends the command, and so does [`Child::end`].
pub(crate) struct Child {
    child: Mutex<tokio::process::Child>,
    stderr: Arc<Mutex<VecDeque<String>>>,
    reader: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

pub(crate) type Stream = tokio::io::Join<tokio::process::ChildStdout, tokio::process::ChildStdin>;

/// Starts `command` with `sh -c`.
pub(crate) fn spawn(command: &str) -> Result<(Stream, Child), SshError> {
    let mut child = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| SshError::Other(txt!("cannot run the ProxyCommand: {error}", error = e.to_string())))?;
    tracing::info!(pid = child.id(), command, "ProxyCommand started");
    let (Some(stdin), Some(stdout), Some(err)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
        return Err(SshError::Other(txt!("cannot run the ProxyCommand: {error}", error = "no pipes")));
    };
    let stderr = Arc::new(Mutex::new(VecDeque::new()));
    let kept = stderr.clone();
    let reader = tokio::spawn(async move {
        let mut lines = BufReader::new(err).lines();
        while let Ok(Some(l)) = lines.next_line().await {
            tracing::warn!(line = %l, "ProxyCommand");
            let mut k = kept.lock().unwrap();
            if k.len() == KEEP_LINES {
                k.pop_front();
            }
            k.push_back(l);
        }
    });
    Ok((tokio::io::join(stdout, stdin), Child { child: Mutex::new(child), stderr, reader: Mutex::new(Some(reader)) }))
}

impl Child {
    /// End the command now (a given-up connection, ADR 0024): through its own
    /// handle, so only this process gets the signal, also when it has ended
    /// and its PID was given to another process (the handle knows it was reaped).
    pub(crate) fn end(&self) {
        let mut c = self.child.lock().unwrap();
        let pid = c.id();
        match c.start_kill() {
            Ok(()) => tracing::info!(pid, "ProxyCommand ended"),
            Err(e) => tracing::debug!(pid, "ProxyCommand not ended: {e}"),
        }
    }

    /// A failed connection with what the command wrote (it may still be
    /// writing it: waited for a moment).
    pub(crate) async fn explain(&self, e: SshError) -> SshError {
        let SshError::Other(t) = &e else { return e };
        let reader = self.reader.lock().unwrap().take();
        if let Some(r) = reader {
            let _ = tokio::time::timeout(Duration::from_millis(500), r).await;
        }
        let said: Vec<String> = self.stderr.lock().unwrap().iter().cloned().collect();
        if said.is_empty() {
            return e;
        }
        SshError::Other(txt!("{error}; the ProxyCommand wrote: {output}", error = t.clone(), output = said.join(" / ")))
    }
}

//! Sessions: connecting panels to servers, the site manager (saved profiles),
//! saved passwords (vault, legacy keyring) and workspace persistence.

use std::sync::Arc;
use std::time::SystemTime;

use async_trait::async_trait;
use eframe::egui::{self, Stroke, Vec2};
use rolid_config::{secrets, Location, PanelTab, Profile, Profiles, RemoteTarget, SideState, Workspace};
use rolid_core::color::{Rgb, PASTEL_PRESETS};
use rolid_core::vfs::{Reader, Writer};
use rolid_core::{Entry, Vfs, VfsError, VfsResult};
use rolid_i18n::rolid_text::txt;
use rolid_local::LocalFs;
use rolid_ssh::{KbdPrompter, KbdRequest, SftpFs, SshConnection, SshError};
use zeroize::Zeroizing;

use super::{rgb32, Action, App, Dialog, Msg, PaneRef};
use crate::dialog;
use crate::look::Role;
use crate::pane::{text_on, Pane, RemoteInfo};

/// Placeholder backend for a remote panel that is not connected (yet).
pub struct OfflineFs {
    pub label: String,
}

fn offline() -> VfsError {
    VfsError::Backend(txt!("not connected"))
}

#[async_trait]
impl Vfs for OfflineFs {
    fn label(&self) -> String {
        self.label.clone()
    }
    fn is_remote(&self) -> bool {
        true
    }
    fn join(&self, dir: &str, name: &str) -> String {
        rolid_ssh::posix_join(dir, name)
    }
    fn parent(&self, path: &str) -> Option<String> {
        rolid_ssh::posix_parent(path)
    }
    async fn home(&self) -> VfsResult<String> {
        Err(offline())
    }
    async fn canonicalize(&self, _: &str) -> VfsResult<String> {
        Err(offline())
    }
    async fn list(&self, _: &str) -> VfsResult<Vec<Entry>> {
        Err(offline())
    }
    async fn stat(&self, _: &str) -> VfsResult<Entry> {
        Err(offline())
    }
    async fn mkdir(&self, _: &str) -> VfsResult<()> {
        Err(offline())
    }
    async fn remove_file(&self, _: &str) -> VfsResult<()> {
        Err(offline())
    }
    async fn remove_dir(&self, _: &str) -> VfsResult<()> {
        Err(offline())
    }
    async fn rename(&self, _: &str, _: &str) -> VfsResult<()> {
        Err(offline())
    }
    async fn open_read_at(&self, _: &str, _: u64) -> VfsResult<Reader> {
        Err(offline())
    }
    async fn open_write_at(&self, _: &str, _: u64) -> VfsResult<Writer> {
        Err(offline())
    }
    async fn set_attrs(&self, _: &str, _: Option<u32>, _: Option<SystemTime>) -> VfsResult<()> {
        Err(offline())
    }
}

pub fn offline_pane(
    target: RemoteTarget,
    name: Option<String>,
    production: bool,
    path: String,
) -> Pane {
    let fs = Arc::new(OfflineFs {
        label: format!("{}@{}", target.user, target.host),
    });
    let mut p = Pane::new(fs, path);
    p.remote = Some(RemoteInfo {
        target,
        name,
        production,
    });
    p.offline = true;
    p
}

/// Answers keyboard-interactive questions through a dialog in the UI thread.
struct UiPrompter {
    tx: std::sync::mpsc::Sender<Msg>,
    ctx: egui::Context,
    at: PaneRef,
}

#[async_trait]
impl KbdPrompter for UiPrompter {
    async fn prompt(&self, req: KbdRequest) -> Option<Vec<Zeroizing<String>>> {
        let (reply, rx) = tokio::sync::oneshot::channel();
        let answers = (0..req.prompts.len()).map(|_| Zeroizing::default()).collect();
        let form = AuthPromptForm { at: self.at, req, answers, reply: Some(reply), focus: true };
        self.tx.send(Msg::AuthPrompt(Box::new(form))).ok()?;
        self.ctx.request_repaint();
        rx.await.ok().flatten()
    }
}

/// A keyboard-interactive question waiting for the user's answer.
pub struct AuthPromptForm {
    pub at: PaneRef,
    pub req: KbdRequest,
    answers: Vec<Zeroizing<String>>,
    reply: Option<tokio::sync::oneshot::Sender<Option<Vec<Zeroizing<String>>>>>,
    focus: bool,
}

impl Drop for AuthPromptForm {
    fn drop(&mut self) {
        self.answers.iter_mut().for_each(crate::secret::wipe);
        // Dropping an unanswered form cancels the login (the sender is dropped).
    }
}

/// Everything needed to (re)connect one panel.
pub struct ConnectRequest {
    pub target: RemoteTarget,
    pub name: Option<String>,
    pub production: bool,
    pub color: Option<Rgb>,
    pub path: Option<String>,
    pub password: Option<Zeroizing<String>>,
    pub passphrase: Option<Zeroizing<String>>,
    /// A server key the user trusted: (address, port, SHA256 fingerprint) of
    /// the server of the route it belongs to.
    pub accept_fingerprint: Option<(String, u16, String)>,
    /// Use the profile's saved password (vault, or the keyring for 0.3/0.4 profiles).
    pub use_saved: bool,
    /// After success, save `password` for the profile (in the vault).
    pub store_password: bool,
    /// Started from the dialog (errors are shown there).
    pub interactive: bool,
}

/// Non-secret part of a request, carried back with the result.
pub struct ConnectMeta {
    pub target: RemoteTarget,
    pub name: Option<String>,
    pub production: bool,
    pub color: Option<Rgb>,
    pub interactive: bool,
    pub store: Option<(String, Zeroizing<String>)>,
}

pub type ConnectResult = Result<(SshConnection, SftpFs, String), SshError>;

/// State of the site manager / connect dialog.
#[derive(Default)]
pub struct ConnectForm {
    pub target: Option<PaneRef>,
    /// Profile being edited (None = quick connect / new profile).
    pub selected: Option<String>,
    pub name: String,
    pub host: String,
    pub port: String,
    pub user: String,
    pub password: Zeroizing<String>,
    pub save_password: bool,
    /// The selected profile has a saved password.
    pub password_saved: bool,
    /// ... and it is still in the system keyring (saved by 0.3/0.4).
    pub saved_in_keyring: bool,
    pub key_path: String,
    pub passphrase: Zeroizing<String>,
    pub start_path: String,
    pub color: Option<Rgb>,
    pub production: bool,
    pub busy: bool,
    pub error: Option<String>,
    pub info: Option<String>,
    /// A server of the route sent an unknown key: (address, port, type, fingerprint).
    pub unknown_host: Option<(String, u16, String, String)>,
    pub accept_fingerprint: Option<(String, u16, String)>,
    /// Connect through this saved server (a jump host).
    pub jump: Option<String>,
    pub focus: bool,
    pub confirm_delete: bool,
    /// "Duplicate" was pressed: the choice whether to copy the password shows.
    pub confirm_duplicate: bool,
    /// ... copy the saved password too (off unless chosen).
    pub duplicate_password: bool,
    /// The hosts of `~/.ssh/config`, read when the manager opened (ADR 0010).
    pub ssh: crate::ssh_hosts::Group,
    /// A host of that group is selected (its alias) instead of a saved server.
    pub ssh_host: Option<String>,
    /// `ProxyCommand` of the saved server, as typed (ADR 0012).
    pub proxy_command: String,
    /// A `ProxyCommand` of `~/.ssh/config` waits for the user's consent:
    /// (server, the exact command).
    pub proxy_consent: Option<(String, String)>,
    /// The SOCKS5 or HTTP proxy of the saved server (ADR 0013).
    pub proxy: super::proxy_ui::ProxyEdit,
    /// The other ways of the server, after the address above (ADR 0025).
    pub ways: Vec<super::ways_ui::WayEdit>,
}

impl ConnectForm {
    pub fn wipe_secrets(&mut self) {
        crate::secret::wipe(&mut self.password);
        crate::secret::wipe(&mut self.passphrase);
        self.proxy.wipe();
    }

    /// Password for a connection attempt: exactly what is typed in the form right
    /// now (never trimmed or otherwise changed, saved profile or not); if the field
    /// is empty, the saved password is used when the profile has one.
    /// Returns (password, use the saved password).
    pub fn password_source(&self, profile_saves_password: bool) -> (Option<Zeroizing<String>>, bool) {
        if self.password.is_empty() {
            (None, profile_saves_password)
        } else {
            (Some(self.password.clone()), false)
        }
    }

    fn load_profile(&mut self, p: &Profile) {
        self.wipe_secrets();
        self.ssh_host = None;
        self.selected = Some(p.id.clone());
        self.name = p.name.clone();
        self.host = p.host.clone();
        self.port = p.port.to_string();
        self.user = p.user.clone();
        self.save_password = p.save_password;
        self.password_saved = p.save_password;
        self.saved_in_keyring = p.password_in_keyring();
        self.key_path = p.key_path.clone().unwrap_or_default();
        self.start_path = p.start_path.clone().unwrap_or_default();
        self.color = p.color.as_deref().and_then(Rgb::from_hex);
        self.production = p.production;
        self.jump = p.jump.clone();
        self.proxy_command = p.proxy_command.clone().unwrap_or_default();
        self.proxy = super::proxy_ui::ProxyEdit::from_choice(&p.proxy);
        self.ways = p.ways.iter().map(super::ways_ui::WayEdit::from_way).collect();
        self.proxy_consent = None;
        self.error = None;
        self.info = None;
        self.unknown_host = None;
        self.accept_fingerprint = None;
        self.confirm_delete = false;
        self.confirm_duplicate = false;
        self.duplicate_password = false;
    }

    fn clear_for_new(&mut self) {
        let target = self.target;
        let user = default_user();
        let ssh = std::mem::take(&mut self.ssh);
        *self = ConnectForm {
            target,
            port: "22".into(),
            user,
            focus: true,
            ssh,
            ..Default::default()
        };
    }

    /// Why the route cannot be saved: a `ProxyCommand` and a jump host
    /// exclude each other (ADR 0012).
    fn route_error(&self) -> Option<String> {
        if self.proxy_opt().is_some() && self.jump.is_some() {
            return Some(tr!("A proxy command and “Connect through” cannot be used together (OpenSSH does not allow it either): remove one of them."));
        }
        if self.proxy_opt().is_some() && self.proxy.mode == super::proxy_ui::Mode::Own {
            return Some(tr!("A proxy command and a SOCKS5 or HTTP proxy cannot be used together: remove one of them."));
        }
        self.proxy.to_config().err()
    }

    /// The proxy command as it is saved: `None` for an empty field.
    fn proxy_opt(&self) -> Option<String> {
        Some(self.proxy_command.trim().to_owned()).filter(|c| !c.is_empty())
    }

    /// Selects a host of `~/.ssh/config`: the form shows it read only.
    fn select_ssh_host(&mut self, alias: &str) {
        self.clear_for_new();
        self.focus = false;
        self.ssh_host = Some(alias.to_owned());
        self.name = alias.to_owned();
    }

    /// Accept `user@host:port` in the host field and validate.
    fn normalize(&mut self) -> Result<(String, u16, String), String> {
        let mut host = self.host.trim().to_string();
        if let Some((u, h)) = host.split_once('@') {
            self.user = u.to_string();
            host = h.to_string();
        }
        if let Some((h, p)) = host.rsplit_once(':') {
            if p.parse::<u16>().is_ok() && !h.contains(':') {
                self.port = p.to_string();
                host = h.to_string();
            }
        }
        self.host = host.clone();
        let port = self
            .port
            .trim()
            .parse::<u16>()
            .map_err(|_| tr!("Invalid port"))?;
        let user = self.user.trim().to_string();
        if host.is_empty() || user.is_empty() {
            return Err(tr!("Fill in the server and the user"));
        }
        Ok((host, port, user))
    }

    fn key_path_opt(&self) -> Option<String> {
        let k = self.key_path.trim();
        (!k.is_empty()).then(|| k.to_string())
    }
}

/// The choice of a jump host in the connection form: directly, or another
/// saved server (not one whose route comes back to this one).
fn jump_choice(ui: &mut egui::Ui, f: &mut ConnectForm, profiles: &rolid_config::Profiles) {
    let own = f.selected.clone().unwrap_or_default();
    let label = |p: &Profile| format!("{}  ({}@{}:{})", p.name, p.user, p.host, p.port);
    let current = match f.jump.as_deref() {
        None => tr!("directly"),
        Some(id) => match profiles.get(id) {
            Some(p) => label(p),
            None => tr!("(deleted server)"),
        },
    };
    egui::ComboBox::from_id_salt("cf-jump").width(300.0).selected_text(current).show_ui(ui, |ui| {
        ui.selectable_value(&mut f.jump, None, tr!("directly"));
        for p in &profiles.list {
            if p.id == own {
                continue;
            }
            let problem = profiles.route_problem(&own, &p.id);
            let r = ui.add_enabled(problem.is_none(), egui::Button::selectable(f.jump.as_deref() == Some(p.id.as_str()), label(p)));
            let r = match problem {
                Some(rolid_config::RouteProblem::Loop) => r.on_disabled_hover_text(tr!("It goes through this server itself.")),
                Some(_) => r.on_disabled_hover_text(tr!("Too many jump hosts one after another (at most {n}).", n = rolid_config::MAX_JUMPS)),
                None => r,
            };
            if r.clicked() {
                f.jump = Some(p.id.clone());
            }
        }
    });
}

type Act = Option<Box<dyn FnOnce(&mut App)>>;

/// The group "From ~/.ssh/config" under the saved servers (ADR 0010).
fn ssh_group_ui(ui: &mut egui::Ui, f: &mut ConnectForm, act: &mut Act) {
    if f.ssh.hosts.is_empty() && f.ssh.problems.is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr!("From ~/.ssh/config")).strong());
        dialog::help(
            ui,
            tr!(
                "The hosts of your ~/.ssh/config, read only: the file is read again on every connection and never changed. Settings that would weaken the check of server keys are ignored, and Match exec blocks are skipped. “Save as server” makes an ordinary saved server of a host; the file then no longer changes it."
            ),
        );
    });
    for p in &f.ssh.problems {
        dialog::note(ui, p.as_str());
    }
    let mut chosen: Option<(String, bool)> = None;
    for h in &f.ssh.hosts {
        let sel = f.ssh_host.as_deref() == Some(h.alias.as_str());
        let label = if h.notes.is_empty() && h.target.is_ok() { h.alias.clone() } else { format!("{} ⚠", h.alias) };
        let b = egui::Button::new(label)
            .stroke(if sel { Stroke::new(2.0, ui.visuals().text_color()) } else { Stroke::NONE })
            .min_size(Vec2::new(210.0, 24.0));
        let hover = match &h.target {
            Ok(t) => crate::ssh_hosts::route_text(t),
            Err(e) => e.clone(),
        };
        let r = ui.add(b).on_hover_text(hover);
        if r.clicked() {
            chosen = Some((h.alias.clone(), false));
        }
        if r.double_clicked() {
            chosen = Some((h.alias.clone(), true));
        }
    }
    if let Some((alias, connect)) = chosen {
        f.select_ssh_host(&alias);
        if connect {
            *act = Some(Box::new(|a: &mut App| a.submit_connect()));
        }
    }
}

/// A host of `~/.ssh/config` in place of the form: what the file says, read
/// only, and the password fields for this connection.
fn ssh_host_ui(ui: &mut egui::Ui, f: &mut ConnectForm) {
    let Some(alias) = f.ssh_host.clone() else { return };
    let Some(h) = f.ssh.hosts.iter().find(|h| h.alias == alias).cloned() else { return };
    dialog::form(ui, "cf-ssh", |ui| {
        ui.label(tr!("Host:"));
        ui.label(egui::RichText::new(&h.alias).strong());
        ui.end_row();
        match &h.target {
            Ok(t) => {
                ui.label(tr!("Server:"));
                ui.label(if t.port == 22 { format!("{}@{}", t.user, t.host) } else { format!("{}@{}:{}", t.user, t.host, t.port) });
                ui.end_row();
                if t.jump.is_some() {
                    ui.label(tr!("Connect through:"));
                    ui.label(t.jumps().iter().map(|j| format!("{}@{}:{}", j.user, j.host, j.port)).collect::<Vec<_>>().join(" ← "));
                    ui.end_row();
                }
            }
            Err(e) => {
                ui.label("");
                dialog::warn(ui, e.as_str(), false);
                ui.end_row();
            }
        }
        ui.label(tr!("Password:"));
        crate::secret::edit(ui, &mut f.password, true, &tr!("optional, not saved"), 300.0);
        ui.end_row();
        ui.label(tr!("Key passphrase:"));
        crate::secret::edit(ui, &mut f.passphrase, true, &tr!("optional, not saved"), 300.0);
        ui.end_row();
    });
    dialog::note(
        ui,
        tr!("Read only: from ~/.ssh/config. To give it a color, a start folder, a saved password or the production mark, save it as a server."),
    );
    for n in &h.notes {
        dialog::warn(ui, n.as_str(), false);
    }
}

/// The local user: `$USER`, `$LOGNAME`, `$USERNAME`, else the name of this
/// process's user in `/etc/passwd` (as OpenSSH, which does not need the
/// variables).
pub fn default_user() -> String {
    for v in ["USER", "LOGNAME", "USERNAME"] {
        if let Ok(u) = std::env::var(v) {
            if !u.is_empty() {
                return u;
            }
        }
    }
    passwd_name().unwrap_or_default()
}

#[cfg(unix)]
fn passwd_name() -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata("/proc/self").ok()?.uid().to_string();
    let text = std::fs::read_to_string("/etc/passwd").ok()?;
    text.lines().find_map(|l| {
        let mut f = l.split(':');
        let (name, _, id) = (f.next()?, f.next()?, f.next()?);
        (id == uid).then(|| name.to_owned())
    })
}

#[cfg(not(unix))]
fn passwd_name() -> Option<String> {
    None
}

impl App {
    // ------------------------------------------------------------ connecting

    /// Start connecting panel `at`. The pane shows "connecting…" until done.
    pub(super) fn connect(&mut self, at: PaneRef, mut req: ConnectRequest) {
        if let Some(p) = self.pane_mut(at) {
            p.connecting = true;
        }
        // The route of a saved server is the one saved now (it may have changed
        // since the tab was opened). The form gives its own (maybe not saved yet).
        if let Some(p) = req.target.profile.as_deref().and_then(|id| self.profiles.get(id)).filter(|_| !req.interactive) {
            let t = &req.target;
            if p.host == t.host && p.port == t.port && p.user == t.user {
                let saved = self.profiles.target(p);
                req.target.jump = saved.jump;
                req.target.ways = saved.ways;
            }
        }
        let key = req.target.key();
        let cached = self.live_connection(&key);
        let prof = req.target.profile.as_ref().and_then(|id| self.profiles.get(id)).cloned();
        // A saved server whose jump host is gone (deleted in another window) is
        // not connected directly instead.
        if let Some(p) = prof.as_ref().filter(|_| req.target.jump.is_none()) {
            if let Some(j) = &p.jump {
                if self.profiles.route_problem(&p.id, j).is_some() {
                    let msg = tr!("Not connected: the jump host of this server is no longer among the saved servers. Choose another in Connect through.");
                    if let Some(pane) = self.pane_mut(at) {
                        pane.connecting = false;
                        pane.error = Some(msg.clone());
                    }
                    if let Dialog::Connect(f) = &mut self.dialog {
                        f.busy = false;
                        f.error = Some(msg);
                    }
                    return;
                }
            }
        }
        let mut keyring_lookup = false;
        if req.password.is_none() && req.use_saved {
            match &prof {
                Some(p) if p.password_in_vault() && self.vault.open.is_some() => {
                    req.password = self.vault_password(&p.id);
                }
                // An open connection to this server is reused: no password needed.
                Some(p) if p.password_in_vault() && self.vault.exists() && cached.is_none() => {
                    // Locked: ask for the master password first, then connect.
                    let name = p.name.clone();
                    self.with_vault(
                        tr!("The connection to “{name}” uses a saved password.", name = name),
                        Box::new(move |a: &mut App| a.connect(at, req)),
                        Some(Box::new(move |a: &mut App| {
                            if let Some(p) = a.pane_mut(at) {
                                p.connecting = false;
                                p.error = Some(tr!(
                                    "Not connected: the saved passwords are locked (Enter or Ctrl+R = try again)"
                                ));
                            }
                        })),
                    );
                    return;
                }
                Some(p) if p.password_in_keyring() => keyring_lookup = true,
                _ => {}
            }
        }
        // A jump host with a saved password: the vault has to be open too.
        let (hops, hop_needs) = self.hop_passwords(&req.target);
        let (routes, way_needs) = self.way_routes(&req.target);
        if cached.is_none() && self.vault.open.is_none() && self.vault.exists() && (hop_needs.iter().any(|n| *n) || way_needs) {
            let jump = req.target.jumps().into_iter().zip(&hop_needs).find(|(_, n)| **n).map(|(j, _)| j.clone());
            let name = jump
                .as_ref()
                .and_then(|j| j.profile.as_deref())
                .and_then(|id| self.profiles.get(id))
                .map(|p| p.name.clone())
                .unwrap_or_default();
            // Not a jump host: the proxy's password (the last entry, ADR 0013).
            let why = match jump {
                Some(_) => tr!("The connection goes through the jump host “{name}”, which uses a saved password.", name = name),
                None => tr!("The connection goes through a proxy with a saved password."),
            };
            self.with_vault(
                why,
                Box::new(move |a: &mut App| a.connect(at, req)),
                Some(Box::new(move |a: &mut App| {
                    if let Some(p) = a.pane_mut(at) {
                        p.connecting = false;
                        p.error = Some(tr!("Not connected: the saved passwords are locked (Enter or Ctrl+R = try again)"));
                    }
                })),
            );
            return;
        }
        let ConnectRequest {
            target,
            name,
            production,
            color,
            path,
            password,
            passphrase,
            accept_fingerprint,
            use_saved: _,
            store_password,
            interactive,
        } = req;
        let store = match (&target.profile, &password, store_password) {
            (Some(id), Some(pw), true) => Some((id.clone(), pw.clone())),
            _ => None,
        };
        let meta = ConnectMeta {
            target: target.clone(),
            name,
            production,
            color,
            interactive,
            store,
        };
        let prompter: Arc<dyn KbdPrompter> = Arc::new(UiPrompter {
            tx: self.tx.clone(),
            ctx: self.ctx.clone(),
            at,
        });
        let proxy = super::link_ui::effective_proxy(&target, self.settings.default_proxy.as_ref()).map(|p| p.0);
        // Connected by hand while the old connection is given up: its server
        // session is ended before anything is done (ADR 0024).
        let given_up = self.link(&target.key()).filter(|l| l.has_given_up());
        self.spawn(async move {
            let key = target.key();
            let result: ConnectResult = async {
                // Reuse an existing connection to the same server (only a new SFTP channel).
                let conn = match cached {
                    Some(c) if c.sftp().await.is_ok() => {
                        tracing::info!("connection attempt to {key}: the open connection is used");
                        c
                    }
                    _ => {
                        let mut password = password;
                        let mut keyring_note = None;
                        if password.is_none() && keyring_lookup {
                            if let Some(id) = target.profile.clone() {
                                match tokio::task::spawn_blocking(move || secrets::get(&id)).await {
                                    Ok(Ok(Some(p))) => password = Some(Zeroizing::new(p)),
                                    Ok(Ok(None)) => {}
                                    Ok(Err(e)) => keyring_note = Some(e),
                                    Err(e) => keyring_note = Some(e.to_string()),
                                }
                            }
                        }
                        let mut params = super::link_ui::params_for(
                            &target,
                            password.as_deref().map(|p| p.as_str()),
                            passphrase.as_deref().map(|p| p.as_str()),
                            accept_fingerprint.as_ref(),
                            &hops,
                            Some(prompter),
                            proxy.as_ref(),
                            &routes,
                        );
                        drop(hops);
                        // Every attempt goes to the log with its address and phase (0.9.3).
                        let trace = Arc::new(std::sync::Mutex::new(rolid_ssh::ConnectTrace::default()));
                        params.trace = Some(trace.clone());
                        let r = SshConnection::connect(&params).await;
                        // ConnectParams holds plain copies of the secrets: wipe them.
                        params.wipe();
                        let t = trace.lock().unwrap_or_else(|e| e.into_inner()).clone();
                        match &r {
                            Ok(_) => tracing::info!("{}", attempt_line(&key, &t, None)),
                            Err(e) => tracing::warn!("{}", attempt_line(&key, &t, Some(e))),
                        }
                        match r {
                            Err(SshError::AuthFailed(m)) if keyring_note.is_some() => {
                                return Err(SshError::AuthFailed(txt!(
                                    "{report}; system keyring unavailable: {error}",
                                    report = m,
                                    error = keyring_note.unwrap_or_default()
                                )));
                            }
                            r => r?,
                        }
                    }
                };
                if let Some(link) = given_up {
                    link.end_old_sessions(&conn).await;
                }
                let sftp = conn.sftp().await?;
                let home = sftp.home().await.unwrap_or_else(|_| "/".into());
                let start = match path {
                    Some(p) if !p.trim().is_empty() => {
                        let p = if let Some(rest) = p.strip_prefix("~/") {
                            rolid_ssh::posix_join(&home, rest)
                        } else {
                            p
                        };
                        // Fall back to home if the remembered directory is gone.
                        match sftp.stat(&p).await {
                            Ok(e) if e.is_dir_like() => sftp.canonicalize(&p).await.unwrap_or(p),
                            _ => home,
                        }
                    }
                    _ => home,
                };
                Ok((conn, sftp, start))
            }
            .await;
            Msg::Connected { at, meta, result: Box::new(result) }
        });
    }

    /// Reconnect a remote panel from its remembered target (no dialog).
    pub(super) fn connect_pane(&mut self, at: PaneRef) {
        let Some(p) = self.pane(at) else { return };
        let Some(r) = p.remote.clone() else { return };
        if p.connecting {
            return;
        }
        let path = Some(p.path.clone());
        let prof = r
            .target
            .profile
            .as_ref()
            .and_then(|id| self.profiles.get(id))
            .cloned();
        self.connect(
            at,
            ConnectRequest {
                target: r.target,
                name: prof.as_ref().map(|p| p.name.clone()).or(r.name),
                production: prof.as_ref().map(|p| p.production).unwrap_or(r.production),
                color: None, // keep the tab's current color on reconnect
                path,
                password: None,
                passphrase: None,
                accept_fingerprint: None,
                use_saved: prof.as_ref().is_some_and(|p| p.save_password),
                store_password: false,
                interactive: false,
            },
        );
    }

    pub(super) fn on_connected(&mut self, at: PaneRef, meta: ConnectMeta, result: ConnectResult) {
        if let Some(p) = self.pane_mut(at) {
            p.connecting = false;
        }
        match result {
            Ok((conn, sftp, path)) => {
                let link = self.register_connection(&meta.target, conn);
                // Replacements cut off at the last visit (lost connection, crash).
                self.repair_replacements(meta.target.key(), false);
                self.check_server_clock(&meta.target.key());
                let sftp: Arc<dyn Vfs> = Arc::new(rolid_ssh::RemoteFs::with_session(link, sftp));
                if let Dialog::Connect(f) = &mut self.dialog {
                    if f.target == Some(at) {
                        f.wipe_secrets();
                        self.dialog = Dialog::None;
                    }
                }
                let Some(tab) = self.tab_mut(at) else {
                    return;
                };
                if let Some(c) = meta.color {
                    tab.color = c;
                }
                let mut p = Pane::new(sftp, path.clone());
                p.remote = Some(RemoteInfo {
                    target: meta.target,
                    name: meta.name,
                    production: meta.production,
                });
                tab.pane = p;
                self.load(at, path, None);
                self.adopt_pending(at);
                if let Some((id, pw)) = meta.store {
                    self.store_password(id, pw);
                }
            }
            Err(e) => {
                if let Some(p) = self.pane_mut(at) {
                    if p.offline {
                        p.error = Some(tr!(
                            "Not connected: {error}  (Enter or Ctrl+R = try again)",
                            error = e.text()
                        ));
                    }
                }
                let form_open = matches!(&self.dialog, Dialog::Connect(f) if f.target == Some(at));
                if !form_open && !meta.interactive && matches!(self.dialog, Dialog::None) {
                    // Automatic reconnect failed: let the user fix it in the dialog,
                    // except for a changed host key, which must never be "accepted" here.
                    // Network errors (server down, timeout) only show in the panel;
                    // Enter / Ctrl+R retries.
                    if matches!(e, SshError::AuthFailed(_) | SshError::UnknownHostKey { .. } | SshError::ProxyCommandNotApproved { .. }) {
                        self.open_connect_for(at, Some(&meta.target));
                    }
                }
                match &mut self.dialog {
                    Dialog::Connect(f) if f.target == Some(at) => {
                        f.busy = false;
                        match e {
                            SshError::UnknownHostKey { host, port, algorithm, fingerprint } => {
                                f.unknown_host = Some((host, port, algorithm, fingerprint));
                            }
                            SshError::ProxyCommandNotApproved { host, command } => f.proxy_consent = Some((host, command)),
                            other => f.error = Some(rolid_i18n::t(&other.text())),
                        }
                    }
                    _ => self.last_error = Some(rolid_i18n::t(&e.text())),
                }
            }
        }
    }

    /// Open the site manager for panel `at`, preselecting a profile/target if given.
    pub(super) fn open_connect_for(&mut self, at: PaneRef, target: Option<&RemoteTarget>) {
        let mut f = ConnectForm {
            target: Some(at),
            ..Default::default()
        };
        f.ssh = crate::ssh_hosts::load_own();
        f.clear_for_new();
        f.target = Some(at);
        if let Some(t) = target {
            if let Some(p) = t.profile.as_ref().and_then(|id| self.profiles.get(id)) {
                f.load_profile(p);
            } else if let Some(alias) = t.ssh_config.as_deref().filter(|a| f.ssh.hosts.iter().any(|h| h.alias == *a)) {
                f.select_ssh_host(alias);
            } else {
                f.host = t.host.clone();
                f.port = t.port.to_string();
                f.user = t.user.clone();
                f.key_path = t.key_path.clone().unwrap_or_default();
            }
            f.focus = false;
        }
        self.dialog = Dialog::Connect(Box::new(f));
    }

    /// The server manager with the first host of `~/.ssh/config` selected
    /// (menu Settings → Hosts from ~/.ssh/config).
    pub(super) fn open_ssh_hosts(&mut self) {
        self.open_connect_for(self.active_ref(), None);
        if let Dialog::Connect(f) = &mut self.dialog {
            match f.ssh.hosts.first().map(|h| h.alias.clone()) {
                Some(alias) => f.select_ssh_host(&alias),
                None => {
                    let file = crate::ssh_hosts::config_path().map(|p| p.display().to_string()).unwrap_or_default();
                    f.info = Some(tr!("There are no hosts in {file}.", file = file));
                }
            }
        }
    }

    /// The server manager on the saved server of the active panel, where its
    /// other ways are edited (menu Settings → Ways to this server, ADR 0025).
    pub(super) fn open_ways(&mut self) {
        self.open_connect();
        if let Dialog::Connect(f) = &mut self.dialog {
            f.info = Some(match f.selected {
                Some(_) => tr!("The other ways to this server are under “Other ways”: tried in order after the address above."),
                None => tr!("Only saved servers have other ways: choose a saved server or save this one first."),
            });
        }
    }

    pub(super) fn open_connect(&mut self) {
        let at = self.active_ref();
        let target = self
            .pane(at)
            .and_then(|p| p.remote.as_ref().map(|r| r.target.clone()));
        self.open_connect_for(at, target.as_ref());
    }

    /// Connect using the dialog's values.
    fn submit_connect(&mut self) {
        let Dialog::Connect(f) = &mut self.dialog else {
            return;
        };
        if let Some(alias) = f.ssh_host.clone() {
            return self.submit_ssh_host(&alias);
        }
        if let Some(e) = f.route_error() {
            f.error = Some(e);
            return;
        }
        let (host, port, user) = match f.normalize() {
            Ok(v) => v,
            Err(e) => {
                f.error = Some(e);
                return;
            }
        };
        // The other ways as the form shows them, saved or not.
        let ways = match super::ways_ui::to_ways(&f.ways) {
            Ok(w) => w,
            Err(e) => {
                f.error = Some(e);
                return;
            }
        };
        let own = f.selected.clone().unwrap_or_default();
        if let Some(e) = super::ways_ui::chain_error(&self.profiles, &own, &ways) {
            f.error = Some(e);
            return;
        }
        let way_targets = self.profiles.target(&Profile { id: own, host: host.clone(), port, user: user.clone(), key_path: f.key_path_opt(), ways, ..Default::default() }).ways;
        f.busy = true;
        f.error = None;
        let profile = f
            .selected
            .as_ref()
            .and_then(|id| self.profiles.get(id))
            .cloned();
        let (password, use_saved) =
            f.password_source(profile.as_ref().is_some_and(|p| p.save_password));
        let req = ConnectRequest {
            target: RemoteTarget {
                profile: profile.as_ref().map(|p| p.id.clone()),
                host,
                port,
                user,
                key_path: f.key_path_opt(),
                jump: f.jump.as_deref().and_then(|id| self.profiles.get(id)).map(|j| Box::new(self.profiles.target(j))),
                ssh_config: None,
                proxy_command: f.proxy_opt(),
                // What the form shows, saved or not (checked by route_error).
                proxy: f.proxy.to_choice().unwrap_or_default(),
                // The other ways (0.9.3).
                ways: way_targets,
            },
            name: profile
                .as_ref()
                .map(|_| f.name.trim().to_string())
                .filter(|n| !n.is_empty()),
            production: f.production,
            color: f.color,
            path: (!f.start_path.trim().is_empty()).then(|| f.start_path.trim().to_string()),
            use_saved,
            store_password: f.save_password && profile.is_some() && password.is_some(),
            password,
            passphrase: (!f.passphrase.is_empty()).then(|| f.passphrase.clone()),
            accept_fingerprint: f.accept_fingerprint.clone(),
            interactive: true,
        };
        let at = f.target.unwrap_or_else(|| self.active_ref());
        self.connect(at, req);
    }

    /// Connect to a host of `~/.ssh/config`, read again now (ADR 0010).
    fn submit_ssh_host(&mut self, alias: &str) {
        let Dialog::Connect(f) = &mut self.dialog else {
            return;
        };
        let target = match crate::ssh_hosts::target(&crate::ssh_hosts::read(), alias, &crate::ssh_hosts::env()) {
            Ok(t) => t,
            Err(e) => {
                f.error = Some(e);
                return;
            }
        };
        f.busy = true;
        f.error = None;
        let req = ConnectRequest {
            target,
            name: Some(alias.to_owned()),
            production: false,
            color: None,
            path: None,
            use_saved: false,
            store_password: false,
            password: (!f.password.is_empty()).then(|| f.password.clone()),
            passphrase: (!f.passphrase.is_empty()).then(|| f.passphrase.clone()),
            accept_fingerprint: f.accept_fingerprint.clone(),
            interactive: true,
        };
        let at = f.target.unwrap_or_else(|| self.active_ref());
        self.connect(at, req);
    }

    /// "Save as server": the host of `~/.ssh/config` (and its jump hosts)
    /// become saved servers; the new one is selected.
    fn save_ssh_host(&mut self, alias: &str) {
        let cfg = crate::ssh_hosts::read();
        let env = crate::ssh_hosts::env();
        let target = match crate::ssh_hosts::target(&cfg, alias, &env) {
            Ok(t) => t,
            Err(e) => {
                if let Dialog::Connect(f) = &mut self.dialog {
                    f.error = Some(e);
                }
                return;
            }
        };
        let file = rolid_config::approved_commands_path();
        let new = match crate::ssh_hosts::to_profiles(&cfg, &env, &target, alias, &self.profiles.list, &|c| rolid_config::command_approved(&file, c)) {
            Ok(n) => n,
            Err(e) => {
                if let Dialog::Connect(f) = &mut self.dialog {
                    f.error = Some(e);
                }
                return;
            }
        };
        let Some(own) = new.last().cloned() else { return };
        for p in new {
            self.profiles.upsert(p);
        }
        if let Err(e) = rolid_config::save_profiles(&mut self.profiles) {
            self.last_error = Some(tr!("Cannot write the saved servers: {error}", error = e));
            return;
        }
        if let Dialog::Connect(f) = &mut self.dialog {
            f.load_profile(&own);
            f.info = Some(tr!("Saved as a server. Changes of ~/.ssh/config no longer change it."));
        }
    }

    /// Save the dialog's values as a profile (and the password into the vault).
    fn save_profile_from_form(&mut self) {
        let Dialog::Connect(f) = &mut self.dialog else {
            return;
        };
        if let Some(e) = f.route_error() {
            f.error = Some(e);
            return;
        }
        let (host, port, user) = match f.normalize() {
            Ok(v) => v,
            Err(e) => {
                f.error = Some(e);
                return;
            }
        };
        let id = f.selected.clone().unwrap_or_else(rolid_config::new_id);
        let ways = match super::ways_ui::to_ways(&f.ways) {
            Ok(w) => w,
            Err(e) => {
                f.error = Some(e);
                return;
            }
        };
        if let Some(e) = super::ways_ui::chain_error(&self.profiles, &id, &ways) {
            f.error = Some(e);
            return;
        }
        let old = self.profiles.get(&id).cloned();
        let name = match f.name.trim() {
            "" => format!("{user}@{host}"),
            n => n.to_string(),
        };
        f.name = name.clone();
        let p = Profile {
            id: id.clone(),
            name,
            host,
            port,
            user,
            key_path: f.key_path_opt(),
            color: f.color.map(|c| c.to_hex()),
            start_path: (!f.start_path.trim().is_empty()).then(|| f.start_path.trim().to_string()),
            production: f.production,
            // Becomes true once the password is really in the vault (see store_password);
            // an already saved password is kept.
            save_password: f.save_password && old.as_ref().is_some_and(|o| o.save_password),
            password_store: old.as_ref().map(|o| o.password_store).unwrap_or_default(),
            jump: f.jump.clone().filter(|j| self.profiles.route_problem(&id, j).is_none()),
            proxy_command: f.proxy_opt(),
            proxy: f.proxy.to_choice().unwrap_or_default(),
            ways,
        };
        let proxy_id = rolid_config::proxy_vault_id(&id);
        let proxy_password = f.proxy.new_password();
        let proxy_keeps = matches!(&p.proxy, rolid_config::ProxyChoice::Own(c) if c.save_password);
        crate::secret::wipe(&mut f.proxy.password);
        f.proxy.password_saved = proxy_keeps;
        f.selected = Some(id.clone());
        f.error = None;
        let password = (!f.password.is_empty()).then(|| f.password.clone());
        let save_pw = f.save_password;
        if !save_pw {
            f.password_saved = false;
            f.saved_in_keyring = false;
        }
        self.profiles.upsert(p);
        match rolid_config::save_profiles(&mut self.profiles) {
            Ok(()) => {
                if let Dialog::Connect(f) = &mut self.dialog {
                    f.info = Some(tr!("Server saved."));
                }
            }
            Err(e) => self.last_error = Some(tr!("Cannot write the saved servers: {error}", error = e)),
        }
        match (save_pw, password) {
            (true, Some(pw)) => self.store_password(id, pw),
            (false, _) => {
                self.forget_password(&id);
                if old.as_ref().is_some_and(|o| o.password_in_keyring()) {
                    self.delete_from_keyring(id);
                }
            }
            (true, None) => {} // keep the already saved password
        }
        match proxy_password {
            Some(pw) => self.store_proxy_password(proxy_id, pw),
            None if !proxy_keeps => self.forget_password(&proxy_id),
            None => {}
        }
    }

    /// The site manager shows that the profile's password is now saved.
    pub(super) fn site_manager_password_saved(&mut self, id: &str) {
        if let Dialog::Connect(f) = &mut self.dialog {
            if f.selected.as_deref() == Some(id) {
                f.password_saved = true;
                f.saved_in_keyring = false;
                f.info = Some(tr!("Password saved (protected by the master password)."));
            }
        }
    }

    /// The master password dialog was canceled: the password was not saved.
    /// One consistent message (in the site manager if it shows this profile).
    pub(super) fn password_not_saved(&mut self, id: &str) {
        let still_saved = self.profiles.get(id).is_some_and(|p| p.save_password);
        let msg = if still_saved {
            tr!("Server saved, the saved password did not change (the master password was not entered).")
        } else {
            tr!("Server saved without a password (the master password was not entered).")
        };
        match &mut self.dialog {
            Dialog::Connect(f) if f.selected.as_deref() == Some(id) => {
                f.password_saved = still_saved;
                if !still_saved {
                    f.saved_in_keyring = false;
                    f.save_password = false;
                }
                f.error = None;
                f.info = Some(msg);
            }
            _ => {
                self.last_error = Some(if still_saved {
                    tr!("The password did not change (the master password was not entered).")
                } else {
                    tr!("The password was not saved (the master password was not entered).")
                })
            }
        }
    }

    /// A copy of a saved server under a new name and id (the password is a
    /// separate entry of the vault, copied only with `with_password`). The
    /// copy is selected in the site manager.
    pub(super) fn duplicate_profile(&mut self, id: &str, with_password: bool) {
        let Some(src) = self.profiles.get(id).cloned() else { return };
        let new_id = rolid_config::new_id();
        let mut p = src.clone();
        p.id = new_id.clone();
        p.name = copy_name(&src.name, &self.profiles);
        p.save_password = false;
        p.password_store = rolid_config::PasswordStore::Vault;
        // The proxy password is not copied: typed again for the copy.
        if let rolid_config::ProxyChoice::Own(c) = &mut p.proxy {
            c.save_password = false;
        }
        self.profiles.upsert(p.clone());
        if let Err(e) = rolid_config::save_profiles(&mut self.profiles) {
            self.last_error = Some(tr!("Cannot write the saved servers: {error}", error = e));
            return;
        }
        tracing::info!("profile duplicated (password copied: {})", if with_password { "asked" } else { "no" });
        if let Dialog::Connect(f) = &mut self.dialog {
            f.load_profile(&p);
            f.info = Some(tr!("Copy created: {name}", name = p.name.as_str()));
        }
        if !with_password || !src.password_in_vault() {
            return;
        }
        let (src_id, cancel_id) = (src.id.clone(), new_id.clone());
        self.with_vault(
            tr!("The saved password of “{name}” will be copied to the new server.", name = src.name.as_str()),
            Box::new(move |a: &mut App| {
                let Some(pw) = a.vault_password(&src_id) else {
                    a.duplicate_note(&new_id, tr!("Copy created without a password: the original has no saved password."));
                    return;
                };
                let Some(v) = a.vault.open.as_mut() else { return };
                v.set(&new_id, secrecy::SecretString::from(pw.as_str()));
                if let Err(e) = v.save() {
                    a.last_error = Some(tr!("Cannot save the password: {error}", error = e.text()));
                    return;
                }
                if let Some(p) = a.profiles.list.iter_mut().find(|p| p.id == new_id) {
                    p.save_password = true;
                    p.password_store = rolid_config::PasswordStore::Vault;
                }
                a.save_profiles_or_report();
                a.site_manager_password_saved(&new_id);
                a.duplicate_note(&new_id, tr!("Copy created with the saved password."));
            }),
            Some(Box::new(move |a: &mut App| {
                a.duplicate_note(&cancel_id, tr!("Copy created without the password (the master password was not entered)."));
            })),
        );
    }

    /// A message about a copy in the site manager (if it shows the copy).
    fn duplicate_note(&mut self, id: &str, msg: String) {
        match &mut self.dialog {
            Dialog::Connect(f) if f.selected.as_deref() == Some(id) => {
                f.error = None;
                f.info = Some(msg);
            }
            _ => self.last_error = Some(msg),
        }
    }

    fn delete_profile(&mut self, id: String) {
        // A server others go through is not deleted: they would lose their way.
        let users: Vec<String> = self.profiles.used_as_jump(&id).iter().map(|p| format!("“{}”", p.name)).collect();
        if !users.is_empty() {
            if let Dialog::Connect(f) = &mut self.dialog {
                f.confirm_delete = false;
                f.error = Some(tr!(
                    "This server is the jump host of {servers}. Choose another way for them first (Connect through).",
                    servers = users.join(", ")
                ));
            }
            return;
        }
        let in_keyring = self.profiles.get(&id).is_some_and(|p| p.password_in_keyring());
        self.profiles.remove(&id);
        if let Err(e) = rolid_config::save_profiles(&mut self.profiles) {
            self.last_error = Some(tr!("Cannot write the saved servers: {error}", error = e));
        }
        self.forget_password(&id);
        if in_keyring {
            self.delete_from_keyring(id);
        }
        if let Dialog::Connect(f) = &mut self.dialog {
            f.clear_for_new();
            f.info = Some(tr!("Saved server deleted."));
        }
    }

    /// Open a saved profile: switch to a tab (in either panel) already showing it,
    /// or open it as a new tab in the active panel.
    pub(super) fn open_profile(&mut self, id: &str) {
        self.open_profile_in(id, self.active_side, true);
    }

    /// Open a saved profile as a new tab in panel `side`; with `reuse`, a tab
    /// already showing it is switched to instead.
    pub(super) fn open_profile_in(&mut self, id: &str, side: usize, reuse: bool) {
        let existing = self.sides.iter().enumerate().find_map(|(side, s)| {
            s.tabs
                .iter()
                .position(|t| {
                    t.pane.remote.as_ref().and_then(|r| r.target.profile.as_deref()) == Some(id)
                })
                .map(|i| (side, i))
        });
        if let Some((side, i)) = existing.filter(|_| reuse) {
            self.activate_tab(side, i);
            return;
        }
        let Some(p) = self.profiles.get(id).cloned() else {
            return;
        };
        let target = self.profiles.target(&p);
        let pane = offline_pane(
            target,
            Some(p.name.clone()),
            p.production,
            p.start_path.clone().unwrap_or_default(),
        );
        let color = p.color.as_deref().and_then(Rgb::from_hex);
        let at = self.push_tab(side, pane, color, None);
        self.active_side = side;
        self.connect(
            at,
            ConnectRequest {
                target: self.profiles.target(&p),
                name: Some(p.name.clone()),
                production: p.production,
                color: p.color.as_deref().and_then(Rgb::from_hex),
                path: p.start_path.clone(),
                password: None,
                passphrase: None,
                accept_fingerprint: None,
                use_saved: p.save_password,
                store_password: false,
                interactive: false,
            },
        );
    }

    // ------------------------------------------------- keyboard-interactive

    /// Dialog for the oldest pending server question. Returns nothing; answers are
    /// sent back to the waiting connection task.
    pub(super) fn auth_prompt_ui(&mut self, ctx: &egui::Context) {
        let Some(f) = self.auth_prompts.first_mut() else { return };
        let mut done: Option<bool> = None; // Some(true) = send, Some(false) = cancel
        let title = tr!("Login – {target}", target = f.req.label.as_str());
        dialog::window("auth-prompt", title).icon(Role::Unlock).min_width(420.0).show(ctx, |ui| {
            if f.req.retry {
                dialog::warn(ui, tr!("The password was not accepted. Enter it again."), true);
            }
            if !f.req.name.trim().is_empty() {
                dialog::lead(ui, egui::RichText::new(f.req.name.trim()).strong());
            }
            if !f.req.instructions.trim().is_empty() {
                dialog::lead(ui, f.req.instructions.trim());
            }
            dialog::note(ui, tr!("The server asks (keyboard-interactive):"));
            dialog::form(ui, "auth-prompt-form", |ui| {
                for (i, (text, echo)) in f.req.prompts.iter().enumerate() {
                    ui.label(text.trim());
                    let r = crate::secret::edit(ui, &mut f.answers[i], !*echo, "", 300.0);
                    if i == 0 && f.focus {
                        r.request_focus();
                        f.focus = false;
                    }
                    ui.end_row();
                }
            });
            let b = dialog::buttons(ui, [dialog::btn(Role::Send, tr!("Send")).default(true), dialog::cancel()]);
            if b[0] {
                done = Some(true);
            } else if b[1] {
                done = Some(false);
            }
        });
        if let Some(send) = done {
            let mut f = self.auth_prompts.remove(0);
            let answers = send.then(|| {
                f.answers.iter_mut().map(std::mem::take).collect()
            });
            if let Some(reply) = f.reply.take() {
                let _ = reply.send(answers);
            }
        }
    }

    // ---------------------------------------------------------- site manager

    pub(super) fn site_manager_ui(&mut self, ctx: &egui::Context) {
        let mut act: Option<Action> = None;
        let mut close = false;
        let profiles = &self.profiles;
        let Dialog::Connect(f) = &mut self.dialog else {
            return;
        };

        let win = dialog::window("connect", tr!("Server manager")).icon(Role::Connect).min_width(720.0).max_width(760.0);
        win.danger(f.production).show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                // ---- left: saved profiles
                ui.vertical(|ui| {
                    ui.set_width(220.0);
                    if ui.button(tr!("＋ New / quick connect")).clicked() {
                        f.clear_for_new();
                    }
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .max_height(380.0)
                        .show(ui, |ui| {
                            if profiles.list.is_empty() {
                                dialog::note(ui, tr!("No saved servers yet."));
                            }
                            for p in &profiles.list {
                                let c = p
                                    .color
                                    .as_deref()
                                    .and_then(Rgb::from_hex)
                                    .map(rgb32)
                                    .unwrap_or(ui.visuals().widgets.inactive.bg_fill);
                                let sel = f.selected.as_deref() == Some(p.id.as_str());
                                let label =
                                    format!("{}{}", if p.production { "⚠ " } else { "" }, p.name);
                                let b =
                                    egui::Button::new(egui::RichText::new(label).color(text_on(c)))
                                        .fill(c)
                                        .stroke(if sel {
                                            Stroke::new(2.0, crate::look::tones(ui).text)
                                        } else {
                                            Stroke::NONE
                                        })
                                        .min_size(Vec2::new(210.0, 26.0));
                                let r = ui
                                    .add(b)
                                    .on_hover_text(format!("{}@{}:{}", p.user, p.host, p.port));
                                if r.clicked() {
                                    f.load_profile(p);
                                }
                                if r.double_clicked() {
                                    f.load_profile(p);
                                    act = Some(Box::new(|a: &mut App| a.submit_connect()));
                                }
                            }
                            ssh_group_ui(ui, f, &mut act);
                        });
                    // Duplicating the selected profile (asks whether to copy the password).
                    if let Some(src) = f.selected.as_deref().and_then(|id| profiles.get(id)) {
                        ui.add_space(4.0);
                        if !f.confirm_duplicate {
                            let r = crate::look::btn(Role::Copy, tr!("Duplicate…")).ui(ui).on_hover_text(tr!(
                                "A copy of the saved server with all its settings, under a new name. Changes in the form that are not saved are not copied."
                            ));
                            if r.clicked() {
                                if src.save_password {
                                    f.confirm_duplicate = true;
                                    f.duplicate_password = false;
                                } else {
                                    let id = src.id.clone();
                                    act = Some(Box::new(move |a: &mut App| a.duplicate_profile(&id, false)));
                                }
                            }
                        } else {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(200.0);
                                let in_vault = src.password_in_vault();
                                ui.add_enabled(in_vault, egui::Checkbox::new(&mut f.duplicate_password, tr!("Copy the saved password too")));
                                if !in_vault {
                                    dialog::note(ui, tr!("The password is still in the system keyring of an older version: move it first (Settings → Master password)."));
                                } else if f.duplicate_password {
                                    dialog::note(ui, tr!("Needs the master password."));
                                }
                                ui.horizontal(|ui| {
                                    if crate::look::btn(Role::Copy, tr!("Create copy")).ui(ui).clicked() {
                                        let (id, pw) = (src.id.clone(), f.duplicate_password && in_vault);
                                        act = Some(Box::new(move |a: &mut App| a.duplicate_profile(&id, pw)));
                                    }
                                    if ui.button(tr!("Cancel")).clicked() {
                                        f.confirm_duplicate = false;
                                    }
                                });
                            });
                        }
                    }
                    // Deleting the selected profile (asks once more).
                    if let Some(id) = f.selected.clone() {
                        ui.add_space(4.0);
                        if f.confirm_delete {
                            if crate::look::btn(Role::Delete, egui::RichText::new(tr!("Really delete?")).color(crate::look::tones(ui).red).strong()).ui(ui).clicked() {
                                act = Some(Box::new(move |a: &mut App| a.delete_profile(id)));
                            }
                        } else if crate::look::btn(Role::Delete, tr!("Delete")).ui(ui).clicked() {
                            f.confirm_delete = true;
                        }
                    }
                });
                ui.add_sized([9.0, 380.0], egui::Separator::default().vertical());
                // ---- right: form
                ui.vertical(|ui| {
                    if f.ssh_host.is_some() {
                        ui.add_enabled_ui(!f.busy, |ui| ssh_host_ui(ui, f));
                        return;
                    }
                    ui.add_enabled_ui(!f.busy, |ui| {
                        dialog::form(ui, "cf", |ui| {
                            ui.label(tr!("Name:"));
                            ui.add(
                                egui::TextEdit::singleline(&mut f.name)
                                    .hint_text(tr!("e.g. Web production"))
                                    .desired_width(300.0),
                            );
                            ui.end_row();
                            ui.label(tr!("Server:"));
                            let r = ui.add(
                                egui::TextEdit::singleline(&mut f.host)
                                    .hint_text(tr!("host or user@host:port"))
                                    .desired_width(300.0),
                            );
                            if f.focus {
                                r.request_focus();
                                f.focus = false;
                            }
                            ui.end_row();
                            ui.label(tr!("Port:"));
                            ui.add(egui::TextEdit::singleline(&mut f.port).desired_width(60.0));
                            ui.end_row();
                            ui.label(tr!("User:"));
                            ui.add(egui::TextEdit::singleline(&mut f.user).desired_width(300.0));
                            ui.end_row();
                            ui.label(tr!("Password:"));
                            let hint = match (f.password_saved, f.saved_in_keyring) {
                                (true, false) => tr!("saved (protected by the master password)"),
                                (true, true) => tr!("saved in the system keyring (older version)"),
                                _ => tr!("optional"),
                            };
                            crate::secret::edit(ui, &mut f.password, true, &hint, 300.0);
                            ui.end_row();
                            ui.label(tr!("Key:"));
                            ui.add(
                                egui::TextEdit::singleline(&mut f.key_path)
                                    .hint_text(tr!("default: agent, ~/.ssh/id_*"))
                                    .desired_width(300.0),
                            );
                            ui.end_row();
                            ui.label(tr!("Key passphrase:"));
                            crate::secret::edit(ui, &mut f.passphrase, true, &tr!("optional, not saved"), 300.0);
                            ui.end_row();
                            ui.label(tr!("Connect through:"));
                            ui.horizontal(|ui| {
                                jump_choice(ui, f, profiles);
                                dialog::help(
                                    ui,
                                    tr!(
                                        "A jump host (ProxyJump in OpenSSH): the program first connects to this saved server, with its own key or saved password, and from there to the server above. The keys of both servers are checked. The server's address is then the one the jump host sees, for example an address in its local network."
                                    ),
                                );
                            });
                            ui.end_row();
                            ui.label(tr!("Proxy command:"));
                            ui.horizontal(|ui| {
                                ui.add_enabled(
                                    f.jump.is_none() || !f.proxy_command.trim().is_empty(),
                                    egui::TextEdit::singleline(&mut f.proxy_command)
                                        .hint_text(tr!("optional, e.g. nc -X connect -x proxy:3128 %h %p"))
                                        .desired_width(300.0),
                                );
                                dialog::help(
                                    ui,
                                    tr!(
                                        "ProxyCommand in OpenSSH: the connection goes through this command instead of a direct connection. It is run with sh -c on this computer; %h, %p and %r stand for the address, port and user above, %% for a percent sign. Its error output goes to the log, and it is ended when the connection ends. It cannot be used together with “Connect through”."
                                    ),
                                );
                            });
                            ui.end_row();
                            super::proxy_ui::rows(ui, &mut f.proxy, Some(tr!("the default of Settings")));
                            ui.label(tr!("Other ways:"));
                            let own = f.selected.clone().unwrap_or_default();
                            super::ways_ui::rows(ui, &mut f.ways, &own, profiles);
                            ui.end_row();
                            ui.label(tr!("Start folder:"));
                            ui.add(
                                egui::TextEdit::singleline(&mut f.start_path)
                                    .hint_text(tr!("home"))
                                    .desired_width(300.0),
                            );
                            ui.end_row();
                            ui.label(tr!("Tab color:"));
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::splat(3.0);
                                let swatch =
                                    |ui: &mut egui::Ui,
                                     color: &mut Option<Rgb>,
                                     c: Rgb,
                                     name: &'static str| {
                                        let b = egui::Button::new("")
                                            .fill(rgb32(c))
                                            .min_size(Vec2::splat(20.0))
                                            .stroke(if *color == Some(c) {
                                                Stroke::new(2.0, crate::look::tones(ui).text)
                                            } else {
                                                Stroke::new(1.0, crate::look::tones(ui).outline)
                                            });
                                        if ui.add(b).on_hover_text(rolid_i18n::t_str(name)).clicked() {
                                            *color = Some(c);
                                        }
                                    };
                                ui.horizontal(|ui| {
                                    let none = egui::Button::new("–")
                                        .min_size(Vec2::splat(20.0))
                                        .stroke(if f.color.is_none() {
                                            Stroke::new(2.0, crate::look::tones(ui).text)
                                        } else {
                                            Stroke::new(1.0, crate::look::tones(ui).outline)
                                        });
                                    if ui
                                        .add(none)
                                        .on_hover_text(tr!("Do not change the tab color"))
                                        .clicked()
                                    {
                                        f.color = None;
                                    }
                                    for (name, c) in &PASTEL_PRESETS[..8] {
                                        swatch(ui, &mut f.color, *c, name);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    let cur = f.color.unwrap_or(Rgb(0xFF, 0xFF, 0xFF));
                                    let mut rgb = [cur.0, cur.1, cur.2];
                                    if ui
                                        .color_edit_button_srgb(&mut rgb)
                                        .on_hover_text(tr!("Any color (16M shades)"))
                                        .changed()
                                    {
                                        f.color = Some(Rgb(rgb[0], rgb[1], rgb[2]));
                                    }
                                    for (name, c) in &PASTEL_PRESETS[8..] {
                                        swatch(ui, &mut f.color, *c, name);
                                    }
                                });
                            });
                            ui.end_row();
                        });
                    });
                });
            });
            // A host of ~/.ssh/config has none of these until it is saved.
            let options = f.ssh_host.is_none();
            ui.add_enabled_ui(!f.busy, |ui| {
                if !options {
                    return;
                }
                let heading = tr!("Options");
                dialog::group(ui, &heading, |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut f.save_password, tr!("Save password (protected by the master password)"));
                        dialog::help(
                            ui,
                            tr!(
                                "The password is saved in an encrypted file. The first time you create \
                                 a master password; after the application starts, you enter it once when \
                                 a saved password is first used."
                            ),
                        );
                    });
                    ui.checkbox(&mut f.production, tr!("⚠ Production server (red stripe, stricter confirmations)"));
                });
            });

            if let Some((host, port, alg, fp)) = &f.unknown_host {
                dialog::warn(ui, tr!("Unknown server: its key is neither in the program's list of known servers nor in ~/.ssh/known_hosts."), false);
                let server = if *port == 22 { host.clone() } else { format!("{host}:{port}") };
                // Through a jump host the unknown server may be the jump host.
                let route = match &f.ssh_host {
                    Some(a) => f.ssh.hosts.iter().find(|h| h.alias == *a).and_then(|h| h.target.as_ref().ok()).and_then(|t| t.jump.as_deref().cloned()),
                    None => f.jump.as_deref().and_then(|id| profiles.get(id)).map(|j| profiles.target(j)),
                };
                let is_jump = route.as_ref().is_some_and(|r| {
                    std::iter::once(r).chain(r.jumps()).any(|j| j.host == *host && j.port == *port)
                });
                if is_jump {
                    ui.label(tr!("Jump host: {server}", server = server));
                } else {
                    ui.label(tr!("Server: {server}", server = server));
                }
                ui.label(tr!("Key type: {algorithm}", algorithm = alg));
                ui.monospace(fp.as_str());
                let trust = ui
                    .horizontal(|ui| {
                        let r = crate::look::btn(Role::Trust, tr!("Trust and connect")).ui(ui).clicked();
                        dialog::help(
                            ui,
                            tr!(
                                "Check the fingerprint with the server administrator. Once confirmed, it is saved to the program's list of known servers ({file}); ~/.ssh/known_hosts is not changed.",
                                file = crate::terminal::own_known_hosts().display().to_string()
                            ),
                        );
                        r
                    })
                    .inner;
                if trust {
                    f.accept_fingerprint = Some((host.clone(), *port, fp.clone()));
                    f.unknown_host = None;
                    act = Some(Box::new(|a: &mut App| a.submit_connect()));
                }
            }
            if let Some((host, command)) = f.proxy_consent.clone() {
                dialog::warn(
                    ui,
                    tr!("~/.ssh/config reaches {host} through this command. It runs on this computer with your rights: run it only if you know it.", host = host),
                    false,
                );
                ui.monospace(command.as_str());
                let run = ui
                    .horizontal(|ui| {
                        let r = crate::look::btn(Role::Trust, tr!("Run the command and connect")).ui(ui).clicked();
                        dialog::help(
                            ui,
                            tr!("Confirmed is exactly this text. When the command in ~/.ssh/config changes, you are asked again; a reconnection never runs a changed command by itself."),
                        );
                        r
                    })
                    .inner;
                if run {
                    f.proxy_consent = None;
                    match rolid_config::approve_command(&rolid_config::approved_commands_path(), &command) {
                        Ok(()) => act = Some(Box::new(|a: &mut App| a.submit_connect())),
                        Err(e) => f.error = Some(tr!("Cannot save the confirmation: {error}", error = e)),
                    }
                }
            }
            if let Some(e) = &f.error {
                dialog::warn(ui, e.as_str(), true);
            }
            if let Some(i) = &f.info {
                ui.colored_label(crate::look::tones(ui).green, i.as_str());
            }
            if f.busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("Connecting…"));
                });
            }
            let save = match &f.ssh_host {
                Some(_) => dialog::btn(Role::Save, tr!("Save as server")),
                None => dialog::btn(Role::Save, tr!("Save server")),
            };
            let b = dialog::buttons(ui, [
                dialog::btn(Role::Connect, tr!("Connect")).default(true).enabled(!f.busy && f.unknown_host.is_none() && f.proxy_consent.is_none()),
                save,
                dialog::close(),
            ]);
            if b[0] && act.is_none() {
                act = Some(Box::new(|a: &mut App| a.submit_connect()));
            }
            if b[1] {
                act = Some(match f.ssh_host.clone() {
                    Some(alias) => Box::new(move |a: &mut App| a.save_ssh_host(&alias)),
                    None => Box::new(|a: &mut App| a.save_profile_from_form()),
                });
            }
            close |= b[2];
        });
        if close {
            f.wipe_secrets();
            self.dialog = Dialog::None;
        }
        if let Some(a) = act {
            a(self);
        }
    }

    // ------------------------------------------------------------- workspace

    pub(super) fn workspace_state(&self) -> Workspace {
        let side_state = |s: &super::Side| SideState {
            active: s.active,
            tabs: s
                .tabs
                .iter()
                .map(|t| PanelTab {
                    name: t.name.clone(),
                    color: t.color.to_hex(),
                    // Inside an archive: the folder containing it is remembered.
                    location: t.pane.location(),
                    view: (t.pane.style != rolid_config::ViewStyle::Full).then_some(t.pane.style),
                })
                .collect(),
        };
        Workspace {
            active_side: self.active_side,
            left: side_state(&self.sides[0]),
            right: side_state(&self.sides[1]),
            favorites: self.places.favorites.clone(),
            recent: self.places.recent.clone(),
            targets: self.places.targets.clone(),
            legacy_tabs: Vec::new(),
        }
    }

    pub(super) fn workspace_dirty(&self) -> bool {
        rolid_config::workspace_fingerprint(&self.workspace_state()) != self.saved_workspace
    }

    pub(super) fn save_workspace_if_changed(&mut self) {
        let mut ws = self.workspace_state();
        let fp = rolid_config::workspace_fingerprint(&ws);
        if fp != self.saved_workspace {
            match rolid_config::save_workspace(&mut ws) {
                Ok(took) => {
                    // Favorites another running copy added or removed (ADR 0018).
                    if took {
                        self.places.favorites = ws.favorites.clone();
                    }
                    self.saved_workspace = rolid_config::workspace_fingerprint(&ws);
                }
                Err(e) => self.last_error = Some(tr!("Cannot save the workspace: {error}", error = e)),
            }
        }
    }

    /// Recreate tabs from the saved workspace. Remote panels start disconnected and
    /// connect when their tab is shown.
    pub(super) fn restore_workspace(&mut self, ws: Workspace) {
        self.places = rolid_config::Places { favorites: ws.favorites, recent: ws.recent, targets: ws.targets };
        for (side, st) in [ws.left, ws.right].into_iter().enumerate() {
            for t in st.tabs {
                let pane = match t.location {
                    Location::Local { path } => {
                        let path = if std::path::Path::new(&path).is_dir() {
                            path
                        } else {
                            App::home_dir()
                        };
                        Pane::new(Arc::new(LocalFs), path)
                    }
                    Location::Remote { target, path } => {
                        let prof = target.profile.as_ref().and_then(|i| self.profiles.get(i));
                        let name = prof.map(|p| p.name.clone());
                        let production = prof.is_some_and(|p| p.production);
                        offline_pane(target, name, production, path)
                    }
                };
                let mut pane = pane;
                pane.style = t.view.unwrap_or_default();
                let color = Rgb::from_hex(&t.color).unwrap_or(PASTEL_PRESETS[0].1);
                self.push_tab(side, pane, Some(color), t.name);
            }
            let n = self.sides[side].tabs.len();
            if n > 0 {
                self.sides[side].active = st.active.min(n - 1);
            }
        }
        self.active_side = ws.active_side.min(1);
    }
}

/// The name of a copy: "Web (copy)", then "Web (copy 2)"… (unique among
/// the saved servers).
/// A copy of a copy is numbered from the original name ("Web (copy 2)",
/// not "Web (copy) (copy)").
pub fn copy_name(name: &str, profiles: &Profiles) -> String {
    let name = copy_base(name);
    let taken = |n: &str| profiles.list.iter().any(|p| p.name == n);
    let first = tr!("{name} (copy)", name = name);
    if !taken(&first) {
        return first;
    }
    (2..)
        .map(|i| tr!("{name} (copy {n})", name = name, n = i))
        .find(|n| !taken(n))
        .unwrap_or(first)
}

/// The original name of a copy ("Web" of "Web (copy)" and "Web (copy 3)");
/// any other name as it is.
fn copy_base(name: &str) -> &str {
    let one = tr!("{name} (copy)", name = "\u{1}");
    if let Some((pre, suf)) = one.split_once('\u{1}') {
        if let Some(b) = name.strip_prefix(pre).and_then(|r| r.strip_suffix(suf)).filter(|b| !b.is_empty()) {
            return b;
        }
    }
    let numbered = tr!("{name} (copy {n})", name = "\u{1}", n = "\u{2}");
    let parts: Vec<&str> = numbered.split(['\u{1}', '\u{2}']).collect();
    if let ([pre, mid, suf], true) = (parts.as_slice(), numbered.find('\u{1}') < numbered.find('\u{2}')) {
        let base = name.strip_prefix(*pre).and_then(|r| r.strip_suffix(*suf)).and_then(|r| {
            let digits = r.trim_end_matches(|c: char| c.is_ascii_digit());
            (digits.len() < r.len()).then_some(digits)?.strip_suffix(*mid)
        });
        if let Some(b) = base.filter(|b| !b.is_empty()) {
            return b;
        }
    }
    name
}

/// The log line of a connection attempt made by hand (0.9.3): the server,
/// the address the TCP connection went to and the phase it ended in. A
/// firewall that silently drops the packets left nothing in the log before.
pub(super) fn attempt_line(key: &str, t: &rolid_ssh::ConnectTrace, error: Option<&SshError>) -> String {
    let address = t.address.as_deref().unwrap_or("no address");
    match error {
        None => format!("connection attempt to {key} ({address}): connected"),
        Some(e) => format!("connection attempt to {key} ({address}): ended in the {}: {e}", t.phase.name()),
    }
}

#[cfg(test)]
impl AuthPromptForm {
    pub(super) fn sample(at: PaneRef, req: KbdRequest) -> Self {
        let answers = req.prompts.iter().map(|_| Zeroizing::default()).collect();
        Self { at, req, answers, reply: None, focus: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attempt_by_hand_is_logged_with_its_address_and_phase() {
        use rolid_ssh::{ConnectTrace, Phase};
        let t = ConnectTrace { phase: Phase::Tcp, address: Some("192.0.2.7:22".into()) };
        let e = SshError::NoAnswer { server: "srv.example.com:22".into(), detail: rolid_i18n::rolid_text::txt!("the connection timed out") };
        let line = attempt_line("alex@srv.example.com:22", &t, Some(&e));
        for part in ["alex@srv.example.com:22", "192.0.2.7:22", "TCP", "does not answer"] {
            assert!(line.contains(part), "{part} in {line}");
        }
        let ok = attempt_line("alex@srv.example.com:22", &ConnectTrace { phase: Phase::Connected, address: Some("192.0.2.7:22".into()) }, None);
        assert!(ok.contains("connected") && ok.contains("192.0.2.7:22"), "{ok}");
        // No address yet (the name was not found).
        let none = attempt_line("alex@nothing.invalid:22", &ConnectTrace::default(), Some(&e));
        assert!(none.contains("name lookup") && none.contains("no address"), "{none}");
    }

    #[test]
    fn a_copy_of_a_copy_is_numbered_from_the_original() {
        let mut ps = Profiles::default();
        let p = |id: &str, name: &str| Profile { id: id.into(), name: name.into(), ..Default::default() };
        ps.upsert(p("1", "Web"));
        ps.upsert(p("2", "Web (copy)"));
        assert_eq!(copy_name("Web (copy)", &ps), "Web (copy 2)");
        ps.upsert(p("3", "Web (copy 2)"));
        assert_eq!(copy_name("Web (copy 2)", &ps), "Web (copy 3)");
        // Names that only look a little like a copy stay whole.
        for n in ["(copy)", "Web (copy x)", "Web (copy )", "Web copy"] {
            assert_eq!(copy_base(n), n);
        }
    }

    #[test]
    fn copies_get_unique_names() {
        let mut ps = Profiles::default();
        let p = |id: &str, name: &str| Profile { id: id.into(), name: name.into(), host: "example.com".into(), port: 22, user: "alex".into(), ..Default::default() };
        ps.upsert(p("1", "Web"));
        assert_eq!(copy_name("Web", &ps), "Web (copy)");
        ps.upsert(p("2", "Web (copy)"));
        assert_eq!(copy_name("Web", &ps), "Web (copy 2)");
        ps.upsert(p("3", "Web (copy 2)"));
        assert_eq!(copy_name("Web", &ps), "Web (copy 3)");
    }

    #[test]
    fn typed_password_is_used_unchanged() {
        let f = ConnectForm {
            password: Zeroizing::new("  Žluťoučký kůň пароль \t".into()),
            ..Default::default()
        };
        let (pw, keyring) = f.password_source(true);
        assert_eq!(pw.as_deref().map(String::as_str), Some("  Žluťoučký kůň пароль \t"));
        assert!(!keyring, "a typed password wins over the keyring");
    }

    #[test]
    fn empty_field_uses_the_keyring_only_when_saved() {
        let f = ConnectForm::default();
        assert!(f.password_source(true).1);
        assert!(f.password_source(true).0.is_none());
        assert_eq!(f.password_source(false), (None, false));
    }

    #[test]
    fn a_proxy_command_and_a_jump_host_cannot_be_saved_together() {
        let mut f = ConnectForm { proxy_command: "nc %h %p".into(), ..Default::default() };
        assert!(f.route_error().is_none());
        f.jump = Some("j".into());
        assert!(f.route_error().is_some());
        f.proxy_command = "  ".into();
        assert!(f.route_error().is_none(), "an empty field is no command");
    }

    #[test]
    fn a_proxy_command_and_a_socks_or_http_proxy_cannot_be_saved_together() {
        use super::super::proxy_ui::{Mode, ProxyEdit};
        let mut f = ConnectForm { proxy_command: "nc %h %p".into(), ..Default::default() };
        f.proxy = ProxyEdit { mode: Mode::Own, host: "proxy.example.net".into(), port: "1080".into(), ..Default::default() };
        assert!(f.route_error().is_some());
        f.proxy_command.clear();
        assert!(f.route_error().is_none());
        // With a jump host: the proxy is for the jump host (the first connection).
        f.jump = Some("j".into());
        assert!(f.route_error().is_none());
        f.proxy.port = "x".into();
        assert!(f.route_error().is_some(), "a wrong port is said before saving");
    }
}


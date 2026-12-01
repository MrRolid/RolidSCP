//! The proxy of a saved server and the default proxy of Settings (0.9.2,
//! ADR 0013): SOCKS5 or HTTP CONNECT, the name resolved by the proxy, the
//! password only in the saved passwords (the vault).

use eframe::egui;
use rolid_config::{ProxyChoice, ProxyConfig, ProxyKind};
use zeroize::Zeroizing;

use super::{App, Dialog};
use crate::dialog;
use crate::look::Role;

/// What the user chose in the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// The default of Settings (saved servers only).
    #[default]
    Default,
    None,
    Own,
}

/// The editor of one proxy.
#[derive(Default)]
pub struct ProxyEdit {
    pub mode: Mode,
    pub kind: ProxyKind,
    pub host: String,
    pub port: String,
    pub user: String,
    /// Typed now; saved into the vault with the server (or the default).
    pub password: Zeroizing<String>,
    /// A password is saved already.
    pub password_saved: bool,
    /// HTTP with a password: the warning was confirmed.
    pub plain_http_ok: bool,
}

impl ProxyEdit {
    pub fn from_choice(c: &ProxyChoice) -> Self {
        match c {
            ProxyChoice::Default => ProxyEdit::default(),
            ProxyChoice::None => ProxyEdit { mode: Mode::None, ..Default::default() },
            ProxyChoice::Own(p) => ProxyEdit::own(p),
        }
    }

    /// The default proxy of Settings (no choice "default" there).
    pub fn from_default(c: Option<&ProxyConfig>) -> Self {
        match c {
            Some(p) => ProxyEdit::own(p),
            None => ProxyEdit { mode: Mode::None, ..Default::default() },
        }
    }

    fn own(p: &ProxyConfig) -> Self {
        ProxyEdit {
            mode: Mode::Own,
            kind: p.kind,
            host: p.host.clone(),
            port: p.port.to_string(),
            user: p.user.clone().unwrap_or_default(),
            password: Zeroizing::default(),
            password_saved: p.save_password,
            plain_http_ok: p.plain_http_ok,
        }
    }

    pub fn wipe(&mut self) {
        crate::secret::wipe(&mut self.password);
    }

    fn has_password(&self) -> bool {
        !self.user.trim().is_empty() && (self.password_saved || !self.password.is_empty())
    }

    /// The warning for a password sent unencrypted to an HTTP proxy is due.
    pub fn plain_http_warning(&self) -> bool {
        self.mode == Mode::Own && self.kind == ProxyKind::Http && self.has_password()
    }

    /// The proxy to save, or why it cannot be saved.
    pub fn to_config(&self) -> Result<Option<ProxyConfig>, String> {
        if self.mode != Mode::Own {
            return Ok(None);
        }
        let host = self.host.trim().trim_start_matches('[').trim_end_matches(']').to_owned();
        if host.is_empty() || host.contains(char::is_whitespace) || host.contains('/') {
            return Err(tr!("Enter the address of the proxy."));
        }
        let Some(port) = self.port.trim().parse::<u16>().ok().filter(|p| *p != 0) else {
            return Err(tr!("The port of the proxy must be a number from 1 to 65535."));
        };
        if self.plain_http_warning() && !self.plain_http_ok {
            return Err(tr!("Confirm the warning about the password for the HTTP proxy, or choose SOCKS5."));
        }
        let user = Some(self.user.trim().to_owned()).filter(|u| !u.is_empty());
        Ok(Some(ProxyConfig {
            kind: self.kind,
            host,
            port,
            save_password: user.is_some() && self.has_password(),
            plain_http_ok: self.plain_http_warning() && self.plain_http_ok,
            user,
        }))
    }

    pub fn to_choice(&self) -> Result<ProxyChoice, String> {
        Ok(match self.mode {
            Mode::Default => ProxyChoice::Default,
            Mode::None => ProxyChoice::None,
            Mode::Own => ProxyChoice::Own(Box::new(self.to_config()?.unwrap_or_default())),
        })
    }

    /// The password typed now, to save into the vault (`None` = keep what is
    /// saved; an own proxy without a user drops it).
    pub fn new_password(&self) -> Option<Zeroizing<String>> {
        (self.mode == Mode::Own && !self.user.trim().is_empty() && !self.password.is_empty()).then(|| self.password.clone())
    }
}

/// The rows of the editor (in a two-column grid). `default` = the text of
/// the choice "the default of Settings", `None` in Settings themselves.
pub fn rows(ui: &mut egui::Ui, e: &mut ProxyEdit, default: Option<String>) {
    ui.label(tr!("Proxy:"));
    ui.horizontal(|ui| {
        let text = |m: Mode| match m {
            Mode::Default => default.clone().unwrap_or_default(),
            Mode::None => tr!("no proxy"),
            Mode::Own => tr!("SOCKS5 or HTTP proxy"),
        };
        egui::ComboBox::from_id_salt(("proxy-mode", default.is_some())).selected_text(text(e.mode)).width(300.0).show_ui(ui, |ui| {
            if default.is_some() {
                ui.selectable_value(&mut e.mode, Mode::Default, text(Mode::Default));
            }
            ui.selectable_value(&mut e.mode, Mode::None, text(Mode::None));
            ui.selectable_value(&mut e.mode, Mode::Own, text(Mode::Own));
        });
        dialog::help(
            ui,
            tr!(
                "The connection to the server (or to the first jump host) goes through this proxy. The proxy resolves the server's name, so names only its network knows work too. The environment variables ALL_PROXY and https_proxy are not used. A proxy cannot be used together with a proxy command."
            ),
        );
    });
    ui.end_row();
    if e.mode != Mode::Own {
        return;
    }
    ui.label("");
    ui.horizontal(|ui| {
        ui.radio_value(&mut e.kind, ProxyKind::Socks5, "SOCKS5");
        ui.radio_value(&mut e.kind, ProxyKind::Http, "HTTP CONNECT");
    });
    ui.end_row();
    ui.label(tr!("Proxy address:"));
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut e.host).hint_text(tr!("e.g. proxy.example.net")).desired_width(220.0));
        ui.label(tr!("port"));
        ui.add(egui::TextEdit::singleline(&mut e.port).hint_text(if e.kind == ProxyKind::Socks5 { "1080" } else { "3128" }).desired_width(60.0));
    });
    ui.end_row();
    ui.label(tr!("Proxy user:"));
    ui.add(egui::TextEdit::singleline(&mut e.user).hint_text(tr!("optional")).desired_width(220.0));
    ui.end_row();
    if !e.user.trim().is_empty() {
        ui.label(tr!("Proxy password:"));
        ui.horizontal(|ui| {
            let hint = if e.password_saved { tr!("saved (type to change)") } else { tr!("saved with the server") };
            ui.add(egui::TextEdit::singleline(&mut *e.password).password(true).hint_text(hint).desired_width(220.0));
            dialog::help(ui, tr!("The proxy password is kept only in the saved passwords, protected by the master password."));
        });
        ui.end_row();
    }
    if e.plain_http_warning() {
        ui.label("");
        ui.vertical(|ui| {
            dialog::warn(
                ui,
                tr!("⚠ The user name and password go to the HTTP proxy unencrypted: anyone on the network between this computer and the proxy can read them. Use it only in a network you trust."),
                false,
            );
            ui.checkbox(&mut e.plain_http_ok, tr!("I understand, send the password to the HTTP proxy"));
        });
        ui.end_row();
    }
}

/// The dialog "Default proxy…" of the Settings menu.
pub struct DefaultProxy {
    pub edit: ProxyEdit,
    pub error: Option<String>,
}

impl App {
    pub(super) fn open_default_proxy(&mut self) {
        self.dialog = Dialog::DefaultProxy(Box::new(DefaultProxy { edit: ProxyEdit::from_default(self.settings.default_proxy.as_ref()), error: None }));
    }

    pub(super) fn default_proxy_ui(&mut self, ctx: &egui::Context) {
        let Dialog::DefaultProxy(d) = &mut self.dialog else { return };
        let mut press = None;
        dialog::window("default-proxy", tr!("Default proxy")).icon(Role::Connect).show(ctx, |ui| {
            ui.label(tr!("Saved servers whose proxy is “the default of Settings” and quick connections go through this proxy."));
            ui.add_space(6.0);
            egui::Grid::new("default-proxy-grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| rows(ui, &mut d.edit, None));
            if let Some(e) = &d.error {
                dialog::warn(ui, e.clone(), true);
            }
            let b = dialog::buttons(ui, [dialog::confirm(Role::Save, tr!("Save"), false), dialog::cancel()]);
            press = if b[0] {
                Some(true)
            } else if b[1] {
                Some(false)
            } else {
                None
            };
        });
        match press {
            Some(true) => self.save_default_proxy(),
            Some(false) => {
                if let Dialog::DefaultProxy(mut d) = std::mem::replace(&mut self.dialog, Dialog::None) {
                    d.edit.wipe();
                }
            }
            None => {}
        }
    }

    fn save_default_proxy(&mut self) {
        let Dialog::DefaultProxy(d) = &mut self.dialog else { return };
        let cfg = match d.edit.to_config() {
            Ok(c) => c,
            Err(e) => {
                d.error = Some(e);
                return;
            }
        };
        let password = d.edit.new_password();
        if let Dialog::DefaultProxy(mut d) = std::mem::replace(&mut self.dialog, Dialog::None) {
            d.edit.wipe();
        }
        let keeps = cfg.as_ref().is_some_and(|c| c.save_password);
        self.settings.default_proxy = cfg;
        self.save_settings();
        let id = rolid_config::DEFAULT_PROXY_VAULT_ID.to_owned();
        match password {
            Some(pw) => self.store_proxy_password(id, pw),
            None if !keeps => self.forget_password(&id),
            None => {}
        }
    }

    /// Saves a proxy password into the vault under `id` (asks for the master
    /// password when needed). The proxy is saved already.
    pub(super) fn store_proxy_password(&mut self, id: String, pw: Zeroizing<String>) {
        self.with_vault(
            tr!("The proxy password will be saved protected by the master password."),
            Box::new(move |a: &mut App| {
                let Some(v) = a.vault.open.as_mut() else { return };
                v.set(&id, secrecy::SecretString::from(pw.as_str()));
                if let Err(e) = v.save() {
                    a.last_error = Some(tr!("Cannot save the password: {error}", error = e.text()));
                    return;
                }
                tracing::info!("proxy password saved to the vault");
            }),
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_proxy_editor_checks_what_it_saves() {
        let mut e = ProxyEdit { mode: Mode::Own, host: " proxy.example.net ".into(), port: "1080".into(), ..Default::default() };
        let c = e.to_config().unwrap().unwrap();
        assert_eq!((c.host.as_str(), c.port, c.user, c.save_password), ("proxy.example.net", 1080, None, false));
        e.port = "0".into();
        assert!(e.to_config().is_err());
        e.port = "3128".into();
        e.host = String::new();
        assert!(e.to_config().is_err());
        e.host = "proxy.example.net".into();
        // HTTP with a password: only after the warning.
        e.kind = ProxyKind::Http;
        e.user = "alex".into();
        *e.password = "pw".into();
        assert!(e.plain_http_warning());
        assert!(e.to_config().is_err());
        e.plain_http_ok = true;
        let c = e.to_config().unwrap().unwrap();
        assert!(c.save_password && c.plain_http_ok);
        assert_eq!(e.new_password().as_deref().map(String::as_str), Some("pw"));
        // SOCKS5 needs no confirmation; the flag is not kept.
        e.kind = ProxyKind::Socks5;
        assert!(!e.to_config().unwrap().unwrap().plain_http_ok);
        // The round trip.
        let back = ProxyEdit::from_choice(&e.to_choice().unwrap());
        assert_eq!((back.mode, back.host.as_str(), back.user.as_str(), back.password_saved), (Mode::Own, "proxy.example.net", "alex", true));
        assert!(back.password.is_empty(), "the password is never shown again");
        assert_eq!(ProxyEdit::from_choice(&ProxyChoice::None).to_choice().unwrap(), ProxyChoice::None);
        assert_eq!(ProxyEdit::default().to_choice().unwrap(), ProxyChoice::Default);
        assert_eq!(ProxyEdit::from_default(None).to_config().unwrap(), None);
    }
}

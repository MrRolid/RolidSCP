//! Persistent configuration: saved server profiles, workspace (tabs) and secrets.
//!
//! Files live in the platform config dir (`~/.config/rolidscp/` on Linux):
//! - `profiles.toml`  – saved servers (never contains passwords)
//! - `workspace.toml` – open tabs, colors and locations, restored on start
//!
//! - `vault.bin`      – server passwords, encrypted with the master password ([`vault`])
//!
//! Versions 0.3/0.4 kept passwords in the system keyring; [`secrets`] is only used
//! to read (and, after migration, delete) those old entries.

pub mod shared;
pub mod strength;
pub mod vault;

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
    /// Tab color `#RRGGBB` used whenever this server is opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_path: Option<String>,
    /// Production server: extra warnings before destructive operations.
    #[serde(default)]
    pub production: bool,
    /// The password is saved (see `password_store` for where).
    #[serde(default)]
    pub save_password: bool,
    /// Where the saved password lives. Profiles written by 0.3/0.4 have no such
    /// key and mean the system keyring.
    #[serde(default = "PasswordStore::legacy")]
    pub password_store: PasswordStore,
    /// Connect through this saved server (its id), a jump host (0.9.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<String>,
    /// Reach the server through this command, as OpenSSH's `ProxyCommand`
    /// (0.9.2, ADR 0012); typed by the user, `%h %p %r %%` not yet replaced.
    /// Excludes `jump`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_command: Option<String>,
    /// The proxy of the first connection (0.9.2, ADR 0013).
    #[serde(default, skip_serializing_if = "ProxyChoice::is_default")]
    pub proxy: ProxyChoice,
    /// The ways after the first (0.9.3, ADR 0014, 0025); the first way is
    /// `host`, `port`, `jump`, `proxy_command` and `proxy` above, so a saved
    /// server of 0.9.2 is one way and is written back as it was.
    #[serde(default, rename = "way", skip_serializing_if = "Vec::is_empty")]
    pub ways: Vec<Way>,
}

/// One way to a saved server (ADR 0025): its own address and port, and at
/// most one of a jump host, a proxy and a proxy command. The user, key and
/// password belong to the saved server.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Way {
    pub host: String,
    pub port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_command: Option<String>,
    #[serde(default, skip_serializing_if = "ProxyChoice::is_default")]
    pub proxy: ProxyChoice,
}

/// What is wrong with a way (see [`Way::problem`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WayProblem {
    /// No address or no port.
    NoAddress,
    /// More than one of a jump host, an own proxy and a proxy command.
    TwoRoutes,
    /// A saved server needs at least one way.
    NoWay,
}

/// The kind of a proxy (ADR 0013).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProxyKind {
    /// SOCKS5, the name resolved by the proxy.
    #[default]
    Socks5,
    /// HTTP CONNECT.
    Http,
}

/// A SOCKS5 or HTTP CONNECT proxy; its password is in the vault (ADR 0013).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ProxyConfig {
    pub kind: ProxyKind,
    pub host: String,
    pub port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// A password is saved in the vault.
    #[serde(default)]
    pub save_password: bool,
    /// HTTP with a password: the warning that it goes unencrypted to the
    /// proxy was seen and accepted.
    #[serde(default)]
    pub plain_http_ok: bool,
}

/// Which proxy a saved server uses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProxyChoice {
    /// The default proxy of Settings, if there is one.
    #[default]
    Default,
    /// None, even when Settings have a default.
    None,
    /// Its own.
    Own(Box<ProxyConfig>),
}

impl ProxyChoice {
    pub fn is_default(&self) -> bool {
        *self == ProxyChoice::Default
    }
}

/// The vault entry of the default proxy's password.
pub const DEFAULT_PROXY_VAULT_ID: &str = "proxy:default";

/// The vault entry of the password of saved server `id`'s own proxy.
pub fn proxy_vault_id(id: &str) -> String {
    format!("proxy:{id}")
}

/// The most jump hosts one after another (OpenSSH has no limit; more than a
/// few is a mistake, most often a loop).
pub const MAX_JUMPS: usize = 4;

impl Way {
    /// What is wrong with this way, if anything.
    pub fn problem(&self) -> Option<WayProblem> {
        if self.host.trim().is_empty() || self.port == 0 {
            return Some(WayProblem::NoAddress);
        }
        let routes = [
            self.jump.as_deref().is_some_and(|j| !j.is_empty()),
            matches!(self.proxy, ProxyChoice::Own(_)),
            self.proxy_command.as_deref().is_some_and(|c| !c.trim().is_empty()),
        ];
        (routes.iter().filter(|r| **r).count() > 1).then_some(WayProblem::TwoRoutes)
    }
}

impl Profile {
    /// Every way, the first one first.
    pub fn all_ways(&self) -> Vec<Way> {
        let mut v = vec![Way {
            host: self.host.clone(),
            port: self.port,
            jump: self.jump.clone(),
            proxy_command: self.proxy_command.clone(),
            proxy: self.proxy.clone(),
        }];
        v.extend(self.ways.iter().cloned());
        v
    }

    /// Set the ways, the first one first; nothing changes when one of them
    /// is wrong.
    pub fn set_ways(&mut self, ways: Vec<Way>) -> Result<(), WayProblem> {
        if let Some(p) = ways.iter().find_map(Way::problem) {
            return Err(p);
        }
        let mut it = ways.into_iter();
        let first = it.next().ok_or(WayProblem::NoWay)?;
        self.host = first.host;
        self.port = first.port;
        self.jump = first.jump;
        self.proxy_command = first.proxy_command;
        self.proxy = first.proxy;
        self.ways = it.collect();
        Ok(())
    }

    /// Password saved in the system keyring by an older version (to be migrated).
    pub fn password_in_keyring(&self) -> bool {
        self.save_password && self.password_store == PasswordStore::Keyring
    }

    /// Password saved in the vault (protected by the master password).
    pub fn password_in_vault(&self) -> bool {
        self.save_password && self.password_store == PasswordStore::Vault
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PasswordStore {
    /// Encrypted vault (0.4.2+).
    #[default]
    Vault,
    /// System keyring (0.3, 0.4.0, 0.4.1).
    Keyring,
}

impl PasswordStore {
    fn legacy() -> Self {
        PasswordStore::Keyring
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Profiles {
    #[serde(default, rename = "profile")]
    pub list: Vec<Profile>,
}

impl Profiles {
    pub fn get(&self, id: &str) -> Option<&Profile> {
        self.list.iter().find(|p| p.id == id)
    }

    /// Insert or replace (by id), keeping the list sorted by name.
    pub fn upsert(&mut self, p: Profile) {
        match self.list.iter_mut().find(|x| x.id == p.id) {
            Some(x) => *x = p,
            None => self.list.push(p),
        }
        self.list.sort_by_key(|p| p.name.to_lowercase());
    }

    pub fn remove(&mut self, id: &str) {
        self.list.retain(|p| p.id != id);
    }

    /// What is wrong with giving saved server `id` the ways `ways`: a jump
    /// host is missing, the chain through the ways of the jump hosts is a
    /// loop or longer than [`MAX_JUMPS`].
    pub fn ways_problem(&self, id: &str, ways: &[Way]) -> Option<RouteProblem> {
        // Every chain through any way of every jump host: depth first.
        fn walk(ps: &Profiles, jump: &str, seen: &mut Vec<String>) -> Option<RouteProblem> {
            if seen.iter().any(|s| s == jump) {
                return Some(RouteProblem::Loop);
            }
            let Some(p) = ps.get(jump) else { return Some(RouteProblem::Missing) };
            seen.push(jump.to_string());
            if seen.len() > MAX_JUMPS + 1 {
                seen.pop();
                return Some(RouteProblem::TooLong);
            }
            let r = p.all_ways().iter().filter_map(|w| w.jump.as_deref()).find_map(|j| walk(ps, j, seen));
            seen.pop();
            r
        }
        let mut seen = vec![id.to_string()];
        ways.iter().filter_map(|w| w.jump.as_deref()).find_map(|j| walk(self, j, &mut seen))
    }

    /// Where a panel connects for saved server `p`, with its jump hosts.
    /// A missing jump host, a loop or more than [`MAX_JUMPS`] end the route
    /// there; [`Profiles::route_problem`] says why.
    pub fn target(&self, p: &Profile) -> RemoteTarget {
        let mut seen = vec![p.id.clone()];
        self.target_inner(p, &mut seen)
    }

    fn target_inner(&self, p: &Profile, seen: &mut Vec<String>) -> RemoteTarget {
        let mut ways: Vec<RemoteTarget> = p.all_ways().into_iter().map(|w| self.way_target(p, w, seen)).collect();
        let mut first = ways.remove(0);
        first.ways = ways;
        first
    }

    /// Saved server `p` reached by way `w` (its other ways not filled in).
    fn way_target(&self, p: &Profile, w: Way, seen: &mut Vec<String>) -> RemoteTarget {
        let jump = w
            .jump
            .as_deref()
            .filter(|id| !seen.iter().any(|s| s == id) && seen.len() <= MAX_JUMPS)
            .and_then(|id| self.get(id))
            .map(|j| {
                seen.push(j.id.clone());
                let t = Box::new(self.target_inner(j, seen));
                seen.pop();
                t
            });
        RemoteTarget {
            profile: Some(p.id.clone()),
            host: w.host,
            port: w.port,
            user: p.user.clone(),
            key_path: p.key_path.clone(),
            jump,
            ssh_config: None,
            proxy_command: w.proxy_command.filter(|c| !c.trim().is_empty()),
            proxy: w.proxy,
            ways: Vec::new(),
        }
    }

    /// What is wrong with connecting server `id` through `jump`: the jump host
    /// is missing, it is the server itself, it goes through the server (a
    /// loop), or the chain is longer than [`MAX_JUMPS`].
    pub fn route_problem(&self, id: &str, jump: &str) -> Option<RouteProblem> {
        let mut seen = vec![id.to_string()];
        let mut next = Some(jump.to_string());
        while let Some(j) = next {
            if seen.contains(&j) {
                return Some(RouteProblem::Loop);
            }
            let Some(p) = self.get(&j) else { return Some(RouteProblem::Missing) };
            seen.push(j);
            if seen.len() > MAX_JUMPS + 1 {
                return Some(RouteProblem::TooLong);
            }
            next = p.jump.clone();
        }
        None
    }

    /// The servers whose route goes through `id` (to warn before it is deleted).
    pub fn used_as_jump(&self, id: &str) -> Vec<&Profile> {
        self.list
            .iter()
            .filter(|p| p.id != id && {
                let t = self.target(p);
                let mut j = t.jump.as_deref();
                let mut hit = false;
                while let Some(x) = j {
                    hit |= x.profile.as_deref() == Some(id);
                    j = x.jump.as_deref();
                }
                hit
            })
            .collect()
    }
}

/// Why a jump host cannot be used (see [`Profiles::route_problem`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteProblem {
    Missing,
    Loop,
    TooLong,
}

/// Remote endpoint of a panel (no secrets).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RemoteTarget {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    pub host: String,
    pub port: u16,
    pub user: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
    /// The jump host this server is reached through (0.9.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<Box<RemoteTarget>>,
    /// The `Host` of `~/.ssh/config` this target comes from (0.9.2, ADR
    /// 0010): its other settings are read from the file on every connection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh_config: Option<String>,
    /// The `ProxyCommand` of the saved server, as typed (ADR 0012).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_command: Option<String>,
    /// The proxy choice of the saved server (ADR 0013), resolved with the
    /// default of Settings for every connection.
    #[serde(default, skip_serializing_if = "ProxyChoice::is_default")]
    pub proxy: ProxyChoice,
    /// The ways after this one (0.9.3, ADR 0025), tried in order when this
    /// one cannot be connected; each with its own jump hosts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ways: Vec<RemoteTarget>,
}

impl RemoteTarget {
    /// Names the connection: `user@host:port`, with ` via …` for each jump
    /// host (the same server reached another way is another connection: an
    /// address behind a jump host may mean another machine than here).
    pub fn key(&self) -> String {
        let mut k = format!("{}@{}:{}", self.user, self.host, self.port);
        if let Some(j) = &self.jump {
            k.push_str(" via ");
            k.push_str(&j.key());
        }
        k
    }

    /// The jump hosts, the nearest to the server first.
    pub fn jumps(&self) -> Vec<&RemoteTarget> {
        let mut v = Vec::new();
        let mut j = self.jump.as_deref();
        while let Some(x) = j {
            v.push(x);
            j = x.jump.as_deref();
        }
        v
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Location {
    Local { path: String },
    Remote { target: RemoteTarget, path: String },
}

/// Legacy (0.1–0.3) tab: a pair of panels sharing one color. Only read, for migration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TabState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub color: String,
    #[serde(default)]
    pub active: usize,
    pub panes: Vec<Location>,
}

/// One tab of a panel: a location with its own color and optional name.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PanelTab {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub color: String,
    pub location: Location,
    /// Listing style of this tab (`None` = detailed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<ViewStyle>,
}

/// How a panel lists its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ViewStyle {
    /// Today's columns: name, size, date, permissions.
    #[default]
    Full,
    /// Icon and name only, in several columns (filled column by column).
    Brief,
    /// A grid of image previews.
    Thumbs,
}

/// Size of thumbnails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThumbSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ThumbSize {
    pub const ALL: [ThumbSize; 3] = [ThumbSize::Small, ThumbSize::Medium, ThumbSize::Large];

    /// Edge of the preview square in points.
    pub fn px(self) -> u32 {
        match self {
            ThumbSize::Small => 64,
            ThumbSize::Medium => 112,
            ThumbSize::Large => 176,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThumbSize::Small => rolid_text::nc!("thumbnail", "small"),
            ThumbSize::Medium => rolid_text::nc!("thumbnail", "medium"),
            ThumbSize::Large => rolid_text::nc!("thumbnail", "large"),
        }
    }
}

/// Tabs of the left or the right panel.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SideState {
    #[serde(default)]
    pub active: usize,
    #[serde(default, rename = "tab")]
    pub tabs: Vec<PanelTab>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Workspace {
    /// 0 = left panel, 1 = right panel.
    #[serde(default)]
    pub active_side: usize,
    #[serde(default)]
    pub left: SideState,
    #[serde(default)]
    pub right: SideState,
    /// Favorite folders (Ctrl+D), in the user's order.
    #[serde(default, rename = "favorite", skip_serializing_if = "Vec::is_empty")]
    pub favorites: Vec<Favorite>,
    /// Recently shown places, newest first (at most [`RECENT_MAX`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<Location>,
    /// Recent targets of copying and moving, newest first (at most [`RECENT_MAX`]).
    #[serde(default, rename = "target", skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<Location>,
    /// Old format (shared tabs with two panels each), converted by [`Workspace::migrate`].
    #[serde(default, rename = "tab", skip_serializing)]
    pub legacy_tabs: Vec<TabState>,
}

/// The vault locks this many seconds after its last use by default.
pub const VAULT_LOCK_DEFAULT_SECS: u32 = 60;

/// How many recent places are kept.
pub const RECENT_MAX: usize = 15;

/// A favorite folder: local, or on a server (bound to its profile).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Favorite {
    /// Own name (`None` = shown by its path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub location: Location,
}

impl Location {
    pub fn path(&self) -> &str {
        match self {
            Location::Local { path } | Location::Remote { path, .. } => path,
        }
    }

    /// The same folder: the same path on the same disk or server (a server is
    /// the same profile, or the same user@host:port when there is none).
    pub fn same_place(&self, other: &Location) -> bool {
        fn norm(p: &str) -> &str {
            let t = p.trim_end_matches('/');
            if t.is_empty() { p } else { t }
        }
        self.same_disk(other) && norm(self.path()) == norm(other.path())
    }

    /// Both on the local disk, or both on the same server.
    pub fn same_disk(&self, other: &Location) -> bool {
        match (self, other) {
            (Location::Local { .. }, Location::Local { .. }) => true,
            (Location::Remote { target: ta, .. }, Location::Remote { target: tb, .. }) => match (&ta.profile, &tb.profile) {
                (Some(x), Some(y)) => x == y,
                _ => ta.key() == tb.key(),
            },
            _ => false,
        }
    }
}

/// Favorite folders and recent places (kept in the workspace file).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Places {
    pub favorites: Vec<Favorite>,
    pub recent: Vec<Location>,
    pub targets: Vec<Location>,
}

impl Places {
    /// Ctrl+D: add the folder to the favorites, or remove it when it is there.
    /// Returns true when it was added.
    pub fn toggle_favorite(&mut self, location: Location) -> bool {
        match self.favorites.iter().position(|f| f.location.same_place(&location)) {
            Some(i) => {
                self.favorites.remove(i);
                false
            }
            None => {
                self.favorites.push(Favorite { name: None, location });
                true
            }
        }
    }

    pub fn is_favorite(&self, location: &Location) -> bool {
        self.favorites.iter().any(|f| f.location.same_place(location))
    }

    /// Move favorite `i` up (`-1`) or down (`1`); returns its new index.
    /// Add the folder to the favorites (not a toggle). False when it is already there.
    pub fn add_favorite(&mut self, location: Location) -> bool {
        if self.favorites.iter().any(|f| f.location.same_place(&location)) {
            return false;
        }
        self.favorites.push(Favorite { name: None, location });
        true
    }

    /// Remove favorite `i` (if there is one).
    pub fn remove_favorite(&mut self, i: usize) -> Option<Favorite> {
        (i < self.favorites.len()).then(|| self.favorites.remove(i))
    }

    /// Name favorite `i`; an empty name shows the path again.
    pub fn rename_favorite(&mut self, i: usize, name: &str) {
        if let Some(f) = self.favorites.get_mut(i) {
            let n = name.trim();
            f.name = (!n.is_empty()).then(|| n.to_string());
        }
    }

    pub fn move_favorite(&mut self, i: usize, delta: isize) -> usize {
        let j = i as isize + delta;
        if i >= self.favorites.len() || j < 0 || j as usize >= self.favorites.len() {
            return i;
        }
        self.favorites.swap(i, j as usize);
        j as usize
    }

    /// A place was shown: it goes first in the recent places.
    pub fn remember(&mut self, location: Location) {
        self.recent.retain(|l| !l.same_place(&location));
        self.recent.insert(0, location);
        self.recent.truncate(RECENT_MAX);
    }

    /// A copy or move went to this folder: it goes first in the targets.
    pub fn remember_target(&mut self, location: Location) {
        self.targets.retain(|l| !l.same_place(&location));
        self.targets.insert(0, location);
        self.targets.truncate(RECENT_MAX);
    }

    /// Recent targets on the disk or server of `like`, newest first.
    pub fn targets_on(&self, like: &Location) -> Vec<String> {
        self.targets.iter().filter(|l| l.same_disk(like)).map(|l| l.path().to_string()).collect()
    }
}

impl Workspace {
    /// Convert the old shared-tab format: the left panels become the left tabs,
    /// the right panels the right tabs (each keeps the old tab's color and name).
    pub fn migrate(&mut self) {
        if self.legacy_tabs.is_empty() || !self.left.tabs.is_empty() || !self.right.tabs.is_empty() {
            self.legacy_tabs.clear();
            return;
        }
        for t in std::mem::take(&mut self.legacy_tabs) {
            for (i, loc) in t.panes.into_iter().take(2).enumerate() {
                let side = if i == 0 { &mut self.left } else { &mut self.right };
                side.tabs.push(PanelTab { name: t.name.clone(), color: t.color.clone(), location: loc, view: None });
            }
        }
    }
}

/// Application settings (`settings.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Settings {
    /// The proxy of saved servers that have no choice of their own (ADR 0013).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_proxy: Option<ProxyConfig>,
    /// Donation address shown in the About dialog (must be one of the built-in ones).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub donate_address: Option<String>,
    /// Transfer speed limit in KiB/s for new transfers; `None` = unlimited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_limit_kib: Option<u64>,
    /// Up to 0.8.7: lock the vault after this many minutes (read only, see
    /// [`Settings::vault_lock_after`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_lock_minutes: Option<u32>,
    /// Lock the vault this many seconds after it was last used; `Some(0)` =
    /// only when the application closes, `None` = the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_lock_secs: Option<u32>,
    /// Day (days since 1970) the keyring migration was last offered and declined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migration_declined_day: Option<u64>,
    /// External editor command for F4 (`{file}` = path); `None` = detected default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor_command: Option<String>,
    /// Preselected answer when files dragged in from the system already exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop_conflict: Option<ConflictPreset>,
    /// Preselected answer in the F5 copy dialog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_conflict: Option<ConflictPreset>,
    /// Remembered "Open with" per file extension (lowercase, without the dot).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub open_with: std::collections::BTreeMap<String, OpenWith>,
    /// The toolbar under the menu is hidden.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hide_toolbar: bool,
    /// The bar above the panels (path tree, navigation buttons) is hidden.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hide_nav_bar: bool,
    /// Size of thumbnails (`None` = medium).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb_size: Option<ThumbSize>,
    /// Thumbnails on servers (`None` = on).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbs_remote: Option<bool>,
    /// Thumbnails also on production servers (off by default).
    #[serde(default, skip_serializing_if = "is_false")]
    pub thumbs_production: bool,
    /// Largest remote file downloaded for a thumbnail, in KiB (`None` = 2048).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbs_remote_max_kib: Option<u64>,
    /// Last masks used to mark / unmark a group (newest first).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mark_masks: Vec<String>,
    /// Text colors by file type are turned off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub type_colors_off: bool,
    /// Own text colors by file type ("image" = "#8a2b9a"), light theme.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub type_colors: std::collections::BTreeMap<String, String>,
    /// Folder names without the [brackets] in the full and brief listings.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dir_brackets_off: bool,
    /// Marking by a mask (and inverting) includes folders by default.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mask_dirs: bool,
    /// "Include folders" as last left in the Select group dialog (`None` =
    /// the default above).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark_group_dirs: Option<bool>,
    /// The same for the Unselect group dialog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmark_group_dirs: Option<bool>,
    /// The Ext column in the detailed listing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub ext_column: bool,
    /// Dates with seconds.
    #[serde(default, skip_serializing_if = "is_false")]
    pub seconds: bool,
    /// Packing: last format ("zip", "7z", "tar.gz", "tar.zst").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack_format: Option<String>,
    /// Packing: last compression level ("store", "fast", "normal", "max").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack_level: Option<String>,
    /// Checksums: last algorithm ("md5", "sha1", "sha256", "sha512", "blake3", "crc32").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum_algo: Option<String>,
    /// Packing: compression threads (default: cores − 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack_threads: Option<u64>,
    /// Packing zip: compress also files that are compressed already (jpg, mp4, zip…).
    #[serde(default, skip_serializing_if = "is_false")]
    pub pack_compress_all: bool,
    /// Extraction: most bytes written in all, in GB (default 20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpack_max_gb: Option<u64>,
    /// Extraction: most items (default 1 000 000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpack_max_items: Option<u64>,
    /// Extraction: compression ratio above which to ask (default 1000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpack_max_ratio: Option<u64>,
    /// Largest remote archive downloaded to be opened as a folder, in MB (default 500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_archive_max_mb: Option<u64>,
    /// Text font from the system (fontconfig) instead of the built-in Noto Sans.
    #[serde(default, skip_serializing_if = "is_false")]
    pub font_system: bool,
    /// System font family for fontconfig (`None` = the default sans-serif).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    /// Size of the file list text in whole points (default 14); the rest scales with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f32>,
    /// How hard the text is fitted to the pixel grid (`None` = the default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_hinting: Option<FontHinting>,
    /// How dark the edges of the letters are drawn (`None` = the default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_contrast: Option<FontContrast>,
    /// Language code ("cs", "de"…); `None` = from the system (LC_ALL, LC_MESSAGES, LANG).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Dates as 2026-11-08 21:08 in every language (otherwise as the language writes them).
    #[serde(default, skip_serializing_if = "is_false")]
    pub date_iso: bool,
    /// Viewer (F3): long lines are not wrapped.
    #[serde(default, skip_serializing_if = "is_false")]
    pub viewer_nowrap: bool,
    /// Viewer: no line numbers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub viewer_numbers_off: bool,
    /// Viewer: text size in points (`None` = 13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewer_font: Option<f32>,
    /// Viewer: no syntax highlighting.
    #[serde(default, skip_serializing_if = "is_false")]
    pub viewer_highlight_off: bool,
    /// Viewer: largest file highlighted, in MB (`None` = 20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewer_highlight_max_mb: Option<u64>,
    /// Viewer: largest image downloaded from a server, in MB (`None` = 50).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewer_image_max_mb: Option<u64>,
    /// Automatic refresh of server folders every N seconds while the window is
    /// active (0 = off; `None` = 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_refresh_secs: Option<u32>,
    /// Column widths of the listing, by panel and view style ("left/full").
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub columns: std::collections::BTreeMap<String, ColumnWidths>,
    /// No warning when a server's clock is off by more than a minute (0.9.0).
    #[serde(default, skip_serializing_if = "is_false")]
    pub clock_warning_off: bool,
    /// In a Wayland session, show the window through XWayland (X11), where
    /// dragging files to and from other programs works (0.9.1). Read at the
    /// start of the program.
    #[serde(default, skip_serializing_if = "is_false")]
    pub x11_on_wayland: bool,
    /// F8 deletes local files permanently instead of moving them to the
    /// trash (0.9.1; the trash is the default).
    #[serde(default, skip_serializing_if = "is_false")]
    pub delete_permanently: bool,
    /// Color scheme (ADR 0028); `None` = light: settings written before
    /// 0.9.4 keep the look they had. A new installation writes `system`
    /// (see [`load_settings`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_scheme: Option<ColorScheme>,
    /// The holiday look is turned off (ADR 0029: on by default, a star of
    /// Bethlehem on the icon from 20 December to 6 January).
    #[serde(default, skip_serializing_if = "is_false")]
    pub holiday_look_off: bool,
}

/// Widths of the listing columns set by dragging, in points at text size 1:1
/// (`None` = the default). The Name column takes the rest of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ColumnWidths {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ext: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<f32>,
}

impl ColumnWidths {
    pub fn is_default(&self) -> bool {
        *self == ColumnWidths::default()
    }
}

/// The key of a panel's column widths: `left/full`, `right/full`…
pub fn columns_key(right: bool, style: &str) -> String {
    format!("{}/{style}", if right { "right" } else { "left" })
}

/// Fitting the letters to the pixel grid (hinting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontHinting {
    /// The sharpest stems: the auto-hinter puts them and their widths on
    /// whole pixels (the font's own instructions are not used).
    #[default]
    Strong,
    /// The font's own hinting instructions (vertical fitting only).
    Normal,
    /// No hinting: the shapes as drawn, the softest letters.
    Off,
}

impl FontHinting {
    pub const ALL: [FontHinting; 3] = [FontHinting::Strong, FontHinting::Normal, FontHinting::Off];

    pub fn label(self) -> &'static str {
        match self {
            FontHinting::Strong => rolid_text::nc!("hinting", "Strong"),
            FontHinting::Normal => rolid_text::nc!("hinting", "Medium"),
            FontHinting::Off => rolid_text::nc!("hinting", "Off"),
        }
    }
}

/// How the edge pixels of the letters are blended (darker = bolder look).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontContrast {
    /// As the font rasterizer gives them (in the dark theme slightly
    /// brightened, like egui does).
    Normal,
    /// Edges a bit darker: the default, it makes up for the thinner stems of
    /// the strong hinting.
    #[default]
    Higher,
    /// Edges much darker: the letters look bolder.
    Highest,
}

impl FontContrast {
    pub const ALL: [FontContrast; 3] = [FontContrast::Normal, FontContrast::Higher, FontContrast::Highest];

    pub fn label(self) -> &'static str {
        match self {
            FontContrast::Normal => rolid_text::nc!("contrast", "Normal"),
            FontContrast::Higher => rolid_text::nc!("contrast", "Higher"),
            FontContrast::Highest => rolid_text::nc!("contrast", "Highest"),
        }
    }
}

/// The color scheme chosen in the settings (ADR 0028).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorScheme {
    /// Light or dark as the desktop says (the portal's `color-scheme`).
    System,
    Light,
    Dark,
    /// The look of the classic dual-panel managers of DOS.
    Far,
}

impl ColorScheme {
    pub const ALL: [ColorScheme; 4] = [ColorScheme::System, ColorScheme::Light, ColorScheme::Dark, ColorScheme::Far];

    pub fn label(self) -> &'static str {
        match self {
            ColorScheme::System => rolid_text::nc!("scheme", "By the system"),
            ColorScheme::Light => rolid_text::nc!("scheme", "Light"),
            ColorScheme::Dark => rolid_text::nc!("scheme", "Dark"),
            ColorScheme::Far => rolid_text::nc!("scheme", "FAR"),
        }
    }
}

impl Settings {
    /// The color scheme; settings without the choice keep the light one.
    pub fn color_scheme(&self) -> ColorScheme {
        self.color_scheme.unwrap_or(ColorScheme::Light)
    }
}

/// Read the settings file at `path`. When there is none yet (a new
/// installation), the settings start with the scheme of the system and say
/// so explicitly, so that the first save keeps it (ADR 0028).
pub fn load_settings(path: &Path) -> Loaded<Settings> {
    if !path.exists() {
        return Ok(Settings { color_scheme: Some(ColorScheme::System), ..Default::default() });
    }
    load(path)
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Which answer a conflict dialog has preselected (Enter confirms it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConflictPreset {
    /// Skip files that already exist (Enter never overwrites).
    Skip,
    /// Overwrite only older files.
    Newer,
    Overwrite,
    /// Nothing preselected: the user has to choose (Enter does nothing until then).
    Ask,
}

impl ConflictPreset {
    pub const ALL: [ConflictPreset; 4] =
        [ConflictPreset::Skip, ConflictPreset::Newer, ConflictPreset::Overwrite, ConflictPreset::Ask];

    pub fn label(self) -> &'static str {
        match self {
            ConflictPreset::Skip => rolid_text::n!("Skip existing"),
            ConflictPreset::Newer => rolid_text::n!("Overwrite only older"),
            ConflictPreset::Overwrite => rolid_text::n!("Overwrite"),
            ConflictPreset::Ask => rolid_text::n!("No preset (choose manually)"),
        }
    }
}

impl Settings {
    /// Drag and drop: skip existing files unless set otherwise.
    /// Seconds after the last use when the vault locks (`None` = only when
    /// the application closes). A setting from before 0.8.8 (minutes) stays.
    pub fn vault_lock_after(&self) -> Option<u32> {
        match (self.vault_lock_secs, self.vault_lock_minutes) {
            (Some(0), _) => None,
            (Some(s), _) => Some(s),
            (None, Some(m)) => Some(m.saturating_mul(60)),
            (None, None) => Some(VAULT_LOCK_DEFAULT_SECS),
        }
    }

    pub fn set_vault_lock_after(&mut self, secs: Option<u32>) {
        self.vault_lock_secs = Some(secs.unwrap_or(0));
        self.vault_lock_minutes = None;
    }

    pub fn drop_preset(&self) -> ConflictPreset {
        self.drop_conflict.unwrap_or(ConflictPreset::Skip)
    }

    /// Extraction limit on bytes written (before the free-space cap).
    pub fn unpack_max_bytes(&self) -> u64 {
        self.unpack_max_gb.unwrap_or(20).max(1).saturating_mul(1_000_000_000)
    }

    pub fn unpack_items(&self) -> u64 {
        self.unpack_max_items.unwrap_or(1_000_000).max(1)
    }

    pub fn unpack_ratio(&self) -> u64 {
        self.unpack_max_ratio.unwrap_or(1000).max(2)
    }

    /// Compression threads by default: all cores but one.
    pub fn default_pack_threads() -> u64 {
        std::thread::available_parallelism().map_or(1, |n| n.get() as u64 - 1).max(1)
    }

    /// Compression threads (setting or the default).
    pub fn pack_threads(&self) -> u64 {
        self.pack_threads.filter(|&n| n > 0).unwrap_or_else(Settings::default_pack_threads)
    }

    pub fn remote_archive_max(&self) -> u64 {
        self.remote_archive_max_mb.unwrap_or(500).saturating_mul(1_000_000)
    }

    /// Viewer: largest file highlighted, in bytes.
    pub fn viewer_highlight_max(&self) -> u64 {
        self.viewer_highlight_max_mb.unwrap_or(20).saturating_mul(1 << 20)
    }

    /// Viewer: largest image downloaded from a server, in bytes.
    pub fn viewer_image_max(&self) -> u64 {
        self.viewer_image_max_mb.unwrap_or(50).saturating_mul(1 << 20)
    }

    /// Viewer: text size in points.
    pub fn viewer_font_size(&self) -> f32 {
        self.viewer_font.filter(|v| v.is_finite()).unwrap_or(13.0).clamp(8.0, 32.0)
    }

    pub fn thumb_px(&self) -> u32 {
        self.thumb_size.unwrap_or_default().px()
    }

    pub fn thumbs_on_servers(&self) -> bool {
        self.thumbs_remote.unwrap_or(true)
    }

    /// Largest remote file for a thumbnail, in bytes.
    pub fn thumbs_remote_max(&self) -> u64 {
        self.thumbs_remote_max_kib.unwrap_or(2048) * 1024
    }

    /// Remember a mask (newest first, no duplicates, at most 10).
    pub fn remember_mask(&mut self, mask: &str) {
        let m = mask.trim().to_string();
        if m.is_empty() {
            return;
        }
        self.mark_masks.retain(|x| *x != m);
        self.mark_masks.insert(0, m);
        self.mark_masks.truncate(10);
    }

    /// "Include folders" when the Select (`mark`) or Unselect group dialog
    /// opens: as last left there, otherwise the default. On a production
    /// server always off.
    pub fn mark_group_dirs(&self, mark: bool, production: bool) -> bool {
        if production {
            return false;
        }
        let last = if mark { self.mark_group_dirs } else { self.unmark_group_dirs };
        last.unwrap_or(self.mask_dirs)
    }

    /// Remember "Include folders" as the dialog was confirmed; a dialog on
    /// a production server (where it always opens off) changes nothing.
    pub fn remember_mark_group_dirs(&mut self, mark: bool, dirs: bool, production: bool) {
        if production {
            return;
        }
        *(if mark { &mut self.mark_group_dirs } else { &mut self.unmark_group_dirs }) = Some(dirs);
    }

    /// F5: overwrite, as before, unless set otherwise.
    pub fn copy_preset(&self) -> ConflictPreset {
        self.copy_conflict.unwrap_or(ConflictPreset::Overwrite)
    }
}

/// A remembered application for "Open with".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OpenWith {
    /// A desktop entry ID, e.g. `org.gnome.gedit.desktop`.
    Desktop(String),
    /// A command with `{file}`.
    Command(String),
}

/// Today as days since 1970 (UTC), for "at most once a day" reminders.
pub fn today() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0)
}

pub fn config_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("ROLIDSCP_CONFIG_DIR") {
        return PathBuf::from(d);
    }
    dirs::config_dir()
        .unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join(".config"))
        .join("rolidscp")
}

/// Program state on disk (`~/.local/state/rolidscp` on Linux): the log, the
/// journal of unfinished replacements on servers. `ROLIDSCP_STATE_DIR` overrides it.
pub fn state_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("ROLIDSCP_STATE_DIR") {
        return PathBuf::from(d);
    }
    dirs::state_dir().or_else(dirs::cache_dir).unwrap_or_else(std::env::temp_dir).join("rolidscp")
}

/// Log file (`~/.local/state/rolidscp/rolidscp.log` on Linux). `ROLIDSCP_LOG_DIR` overrides the directory.
pub fn log_path() -> PathBuf {
    if let Some(d) = std::env::var_os("ROLIDSCP_LOG_DIR") {
        return PathBuf::from(d).join("rolidscp.log");
    }
    dirs::state_dir()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("rolidscp")
        .join("rolidscp.log")
}

/// A configuration file that could not be read as a whole (damaged by hand,
/// cut off, or written by a newer version with values this one does not know).
#[derive(Debug, Clone, PartialEq)]
pub struct Damaged {
    pub file: PathBuf,
    /// The reader's message.
    pub error: String,
    /// The untouched copy of the file, kept before anything is written over it.
    pub backup: Option<PathBuf>,
    /// The values left out (`key`, `key[2]` = the second item); empty when
    /// nothing of the file could be read.
    pub dropped: Vec<String>,
}

/// A loaded file, or what could be read of a damaged one (else the defaults)
/// with what happened to it.
pub type Loaded<T> = Result<T, Box<(T, Damaged)>>;

fn load<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> Loaded<T> {
    let text = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(e) => {
            let d = Damaged { file: path.to_owned(), error: e.to_string(), backup: None, dropped: Vec::new() };
            return Err(Box::new((T::default(), d)));
        }
    };
    let error = match toml::from_str::<T>(&text) {
        Ok(v) => {
            shared::remember(path, &text);
            return Ok(v);
        }
        Err(e) => e.message().to_string(),
    };
    // Keep the file as it is before it is ever written over.
    let backup = backup_damaged(path);
    let (table, mut lines) = readable_lines(&text);
    let (value, mut dropped) = match table {
        Some(table) => salvage::<T>(table),
        None => (T::default(), Vec::new()),
    };
    lines.append(&mut dropped);
    let dropped = lines;
    let d = Damaged { file: path.to_owned(), error, backup, dropped };
    Err(Box::new((value, d)))
}

/// The TOML of a text with broken lines (a cut-off end, a quote left open):
/// the line the reader stops at is left out, up to 20 times. Returns the
/// table (`None` = nothing readable) and the lines left out (`line 7`).
fn readable_lines(text: &str) -> (Option<toml::Table>, Vec<String>) {
    let mut lines: Vec<(usize, &str)> = text.lines().enumerate().collect();
    let mut left_out = Vec::new();
    for _ in 0..20 {
        let joined = lines.iter().map(|(_, l)| *l).collect::<Vec<_>>().join("\n");
        match toml::from_str::<toml::Table>(&joined) {
            Ok(t) => return (Some(t), left_out),
            Err(e) => {
                let Some(at) = e.span().map(|r| r.start) else { break };
                let i = joined[..at.min(joined.len())].matches('\n').count();
                if i >= lines.len() {
                    break;
                }
                let (n, _) = lines.remove(i);
                left_out.push(format!("line {}", n + 1)); // i18n-ok: a place in the file, like the key names
            }
        }
    }
    (None, Vec::new())
}

/// Copy a damaged file to `<name>.damaged` (`.damaged-2`… if taken).
fn backup_damaged(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    let free = (1..100).map(|n| path.with_file_name(if n == 1 { format!("{name}.damaged") } else { format!("{name}.damaged-{n}") })).find(|p| !p.exists())?;
    std::fs::copy(path, &free).ok().map(|_| free)
}

/// What of a table that does not make a `T` can be read: keys one by one,
/// items of lists one by one (a damaged server costs that server, not the
/// list), tables key by key. Returns the value and the paths left out.
fn salvage<T: for<'de> Deserialize<'de> + Default>(table: toml::Table) -> (T, Vec<String>) {
    fn fits<T: for<'de> Deserialize<'de>>(root: &toml::Table) -> bool {
        toml::Value::Table(root.clone()).try_into::<T>().is_ok()
    }
    /// The table at `path` inside `root`.
    fn at<'a>(root: &'a mut toml::Table, path: &[String]) -> &'a mut toml::Table {
        path.iter().fold(root, |t, k| t.get_mut(k).and_then(toml::Value::as_table_mut).expect("built on the way down"))
    }
    /// Insert `v` as `key` at `path` if the whole still makes a `T`.
    fn try_put<T: for<'de> Deserialize<'de>>(root: &mut toml::Table, path: &[String], key: &str, v: toml::Value) -> bool {
        let mut trial = root.clone();
        at(&mut trial, path).insert(key.to_owned(), v);
        let ok = fits::<T>(&trial);
        if ok {
            *root = trial;
        }
        ok
    }
    fn add<T: for<'de> Deserialize<'de>>(root: &mut toml::Table, path: &mut Vec<String>, key: String, v: toml::Value, dropped: &mut Vec<String>) {
        let name = path.iter().chain(std::iter::once(&key)).cloned().collect::<Vec<_>>().join(".");
        if try_put::<T>(root, path, &key, v.clone()) {
            return;
        }
        match v {
            toml::Value::Table(t) if try_put::<T>(root, path, &key, toml::Value::Table(toml::Table::new())) => {
                path.push(key);
                for (k, v) in t {
                    add::<T>(root, path, k, v, dropped);
                }
                path.pop();
            }
            toml::Value::Array(items) if try_put::<T>(root, path, &key, toml::Value::Array(Vec::new())) => {
                let mut good = Vec::new();
                for (i, it) in items.into_iter().enumerate() {
                    let mut with = good.clone();
                    with.push(it);
                    if try_put::<T>(root, path, &key, toml::Value::Array(with.clone())) {
                        good = with;
                    } else {
                        dropped.push(format!("{name}[{}]", i + 1));
                    }
                }
            }
            _ => dropped.push(name),
        }
    }
    let mut root = toml::Table::new();
    let mut dropped = Vec::new();
    if !fits::<T>(&root) {
        return (T::default(), table.keys().cloned().collect());
    }
    for (k, v) in table {
        add::<T>(&mut root, &mut Vec::new(), k, v, &mut dropped);
    }
    let value = toml::Value::Table(root).try_into::<T>().unwrap_or_default();
    (value, dropped)
}

/// Put back into `out` (what this version writes) the values of the file on
/// the disk that this version does not know (`known` = the disk file read
/// and written again by this version): a newer version's settings survive
/// a trip to an older one and back. Tables key by key, lists of items with
/// an `id` (the servers) item by item.
fn carry_unknown(out: &mut toml::Value, disk: &toml::Value, known: &toml::Value) {
    match (out, disk, known) {
        (toml::Value::Table(o), toml::Value::Table(d), toml::Value::Table(k)) => {
            for (key, dv) in d {
                match (o.get_mut(key), k.get(key)) {
                    (None, None) => {
                        o.insert(key.clone(), dv.clone());
                    }
                    (Some(ov), Some(kv)) => carry_unknown(ov, dv, kv),
                    _ => {}
                }
            }
        }
        (toml::Value::Array(o), toml::Value::Array(d), toml::Value::Array(k)) => {
            let id = |v: &toml::Value| v.get("id").and_then(toml::Value::as_str).map(str::to_owned);
            for ov in o.iter_mut() {
                let Some(i) = id(ov) else { continue };
                if let (Some(dv), Some(kv)) = (d.iter().find(|v| id(v).as_ref() == Some(&i)), k.iter().find(|v| id(v).as_ref() == Some(&i))) {
                    carry_unknown(ov, dv, kv);
                }
            }
        }
        _ => {}
    }
}

/// The text to write for `value`, with what this version does not know of
/// the file on the disk (see [`carry_unknown`]).
fn text_keeping_unknown<T: Serialize + for<'de> Deserialize<'de>>(path: &Path, value: &T) -> Result<String, String> {
    let mut out = toml::Value::try_from(value).map_err(|e| e.to_string())?;
    let disk = std::fs::read_to_string(path).ok().and_then(|s| toml::from_str::<toml::Table>(&s).ok()).map(toml::Value::Table);
    if let Some(disk) = disk {
        // A file this version cannot read (damaged): nothing is carried over.
        if let Ok(known) = disk.clone().try_into::<T>().and_then(|t| toml::Value::try_from(&t).map_err(serde::de::Error::custom)) {
            carry_unknown(&mut out, &disk, &known);
        }
    }
    toml::to_string_pretty(&out).map_err(|e| e.to_string())
}

/// The `ProxyCommand`s of `~/.ssh/config` the user confirmed, each in its
/// exact expanded text (ADR 0012).
pub fn approved_commands_path() -> PathBuf {
    state_dir().join("approved_commands.toml")
}

#[derive(Deserialize, Default)]
struct ApprovedCommands {
    #[serde(default)]
    approved: Vec<ApprovedCommand>,
}

#[derive(Deserialize)]
struct ApprovedCommand {
    text: String,
}

/// Has the user confirmed exactly this command?
pub fn command_approved(path: &Path, command: &str) -> bool {
    let Ok(f) = std::fs::File::open(path) else { return false };
    // Another running copy may be adding an entry right now.
    if f.lock_shared().is_err() {
        return false;
    }
    let mut text = String::new();
    if std::io::Read::read_to_string(&mut &f, &mut text).is_err() {
        return false;
    }
    toml::from_str::<ApprovedCommands>(&text).is_ok_and(|a| a.approved.iter().any(|c| c.text == command))
}

/// Remember that the user confirmed exactly this command (another running
/// copy may add its own at the same time: nothing is lost).
pub fn approve_command(path: &Path, command: &str) -> Result<(), String> {
    if command_approved(path, command) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(path).map_err(|e| e.to_string())?;
    f.lock().map_err(|e| e.to_string())?;
    let entry = format!("[[approved]]\ntext = {}\n\n", toml::Value::String(command.to_owned()));
    f.write_all(entry.as_bytes()).and_then(|()| f.sync_all()).map_err(|e| e.to_string())
}

/// Write atomically (temp file in the same directory + rename), readable only by the owner.
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or("bad path")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // A temp name of this process and call: two running copies saving the
    // same file must not write into (or rename) each other's temp file.
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let mut tmp_name = std::ffi::OsString::from(".");
    tmp_name.push(path.file_name().ok_or("bad path")?);
    tmp_name.push(format!(".{}.{}.tmp", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let tmp = path.with_file_name(tmp_name);
    // A leftover temp file could have other permissions: start fresh.
    let _ = std::fs::remove_file(&tmp);
    let r = (|| {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(data).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);
        std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
        // Make the rename durable.
        #[cfg(unix)]
        if let Ok(d) = std::fs::File::open(dir) {
            let _ = d.sync_all();
        }
        Ok(())
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

fn save<T: Serialize + for<'de> Deserialize<'de>>(path: &Path, value: &T) -> Result<(), String> {
    let text = text_keeping_unknown(path, value)?;
    write_atomic(path, text.as_bytes())?;
    shared::remember(path, &text);
    Ok(())
}

/// Bring `value` and the file at `path` together when another running copy
/// of the program may have saved it (see [`shared`]): their changes are
/// merged into `value`, ours into the file. `always` writes even if the file
/// did not change (a save); otherwise the file is written only when it lacks
/// something of ours (a check for the other copy's changes).
/// Returns whether `value` took changes from the file.
fn sync<T: Serialize + for<'de> Deserialize<'de>>(path: &Path, value: &mut T, always: bool) -> Result<bool, String> {
    let _lock = shared::lock(path)?;
    let theirs = match std::fs::read_to_string(path) {
        Ok(s) => Some(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let base = shared::synced(path);
    if !always && (theirs.is_none() || theirs == base) {
        // Nobody else saved: nothing to take (and unsaved changes stay unsaved).
        return Ok(false);
    }
    let mut took = false;
    if let Some(t) = theirs.as_deref().filter(|t| Some(*t) != base.as_deref()) {
        // A file that does not parse (damaged by hand) is replaced by ours.
        if let Ok(tv) = toml::from_str::<toml::Table>(t) {
            let ours = toml::Value::try_from(&*value).map_err(|e| e.to_string())?;
            let bv = base.as_deref().and_then(|b| toml::from_str::<toml::Table>(b).ok()).map(toml::Value::Table);
            let merged = shared::merge3(bv.as_ref(), &ours, &toml::Value::Table(tv));
            if merged != ours {
                if let Ok(m) = merged.try_into::<T>() {
                    *value = m;
                    took = true;
                }
            }
        }
    }
    let text = text_keeping_unknown(path, value)?;
    if always || theirs.as_deref() != Some(text.as_str()) {
        write_atomic(path, text.as_bytes())?;
    }
    shared::remember(path, &text);
    Ok(took)
}

/// Load any TOML file from the config dir (missing file = default).
pub fn load_file<T: for<'de> Deserialize<'de> + Default>(name: &str) -> Loaded<T> {
    load(&config_dir().join(name))
}

/// Save any TOML file into the config dir (atomic, 0600).
pub fn save_file<T: Serialize + for<'de> Deserialize<'de>>(name: &str, value: &T) -> Result<(), String> {
    save(&config_dir().join(name), value)
}

/// Save a file another running copy may also save (settings): its changes
/// since we read the file are merged into `value` first. Returns whether
/// `value` took changes from the file.
pub fn save_file_shared<T: Serialize + for<'de> Deserialize<'de>>(name: &str, value: &mut T) -> Result<bool, String> {
    sync(&config_dir().join(name), value, true)
}

/// Take what another running copy saved into the file since we last read or
/// wrote it. Returns whether `value` changed.
pub fn reload_file_shared<T: Serialize + for<'de> Deserialize<'de>>(name: &str, value: &mut T) -> Result<bool, String> {
    sync(&config_dir().join(name), value, false)
}

pub fn load_profiles() -> Loaded<Profiles> {
    load(&config_dir().join("profiles.toml"))
}

/// Save the servers, with the changes another running copy saved meanwhile
/// (`p` takes them).
pub fn save_profiles(p: &mut Profiles) -> Result<(), String> {
    if sync(&config_dir().join("profiles.toml"), p, true)? {
        p.list.sort_by_key(|p| p.name.to_lowercase());
    }
    Ok(())
}

/// Take the servers another running copy saved. Returns whether `p` changed.
pub fn reload_profiles(p: &mut Profiles) -> Result<bool, String> {
    let changed = sync(&config_dir().join("profiles.toml"), p, false)?;
    if changed {
        p.list.sort_by_key(|p| p.name.to_lowercase());
    }
    Ok(changed)
}

pub fn load_workspace() -> Loaded<Workspace> {
    match load::<Workspace>(&config_dir().join("workspace.toml")) {
        Ok(mut w) => {
            w.migrate();
            Ok(w)
        }
        Err(mut e) => {
            e.0.migrate();
            Err(e)
        }
    }
}

/// Save the workspace. The favorite folders are merged with what another
/// running copy saved meanwhile (ADR 0018); the tabs and recent places are
/// this copy's. Returns whether `w` took favorites from the file.
pub fn save_workspace(w: &mut Workspace) -> Result<bool, String> {
    let path = config_dir().join("workspace.toml");
    let _lock = shared::lock(&path)?;
    let mut took = false;
    let theirs = std::fs::read_to_string(&path).ok();
    let base = shared::synced(&path);
    if let Some(t) = theirs.as_deref().filter(|t| Some(*t) != base.as_deref()) {
        // A file that does not parse (damaged by hand) is replaced by ours.
        if let Ok(tw) = toml::from_str::<Workspace>(t) {
            let bf = base.as_deref().and_then(|b| toml::from_str::<Workspace>(b).ok()).map(|b| b.favorites).unwrap_or_default();
            let merged = merge_favorites(&bf, &w.favorites, &tw.favorites);
            if merged != w.favorites {
                w.favorites = merged;
                took = true;
            }
        }
    }
    save(&path, w)?;
    Ok(took)
}

/// Three-way merge of favorite folders, one item per place (ADR 0018): what
/// one copy added or removed stays added or removed; a name changed on both
/// sides takes `ours`.
pub fn merge_favorites(base: &[Favorite], ours: &[Favorite], theirs: &[Favorite]) -> Vec<Favorite> {
    // Each favorite as a table keyed by its place, merged like the servers.
    fn keyed(list: &[Favorite]) -> toml::Value {
        let mut seen = std::collections::HashSet::new();
        toml::Value::Array(
            list.iter()
                .filter(|f| seen.insert(place_key(&f.location)))
                .filter_map(|f| {
                    let mut t = toml::Value::try_from(f).ok()?.as_table()?.clone();
                    t.insert("id".into(), toml::Value::String(place_key(&f.location)));
                    Some(toml::Value::Table(t))
                })
                .collect(),
        )
    }
    let merged = shared::merge3(Some(&keyed(base)), &keyed(ours), &keyed(theirs));
    let toml::Value::Array(items) = merged else { return ours.to_vec() };
    items
        .into_iter()
        .filter_map(|mut v| {
            v.as_table_mut()?.remove("id");
            v.try_into::<Favorite>().ok()
        })
        .collect()
}

/// One place for [`Location::same_place`]: the disk or server and the path
/// without its last slash.
fn place_key(l: &Location) -> String {
    let p = l.path().trim_end_matches('/');
    let p = if p.is_empty() { "/" } else { p };
    match l {
        Location::Local { .. } => format!("local:{p}"),
        Location::Remote { target, .. } => match &target.profile {
            Some(id) => format!("profile:{id}:{p}"),
            None => format!("server:{}:{p}", target.key()),
        },
    }
}

/// Serialized form, used to detect changes cheaply.
pub fn workspace_fingerprint(w: &Workspace) -> String {
    toml::to_string(w).unwrap_or_default()
}

/// Three-way merge of two edits of the same value (see [`shared::merge3`]):
/// `ours` and `theirs` both started from `base`; what only one side changed
/// is kept, and where both changed the same value, `ours` wins. Used by the
/// settings window, so that saving it does not undo what was changed
/// meanwhile elsewhere (a menu, another copy of the program).
pub fn merge_edits<T: Serialize + for<'de> Deserialize<'de> + Clone>(base: &T, ours: &T, theirs: &T) -> T {
    let v = |t: &T| toml::Value::try_from(t).ok();
    match (v(base), v(ours), v(theirs)) {
        (Some(b), Some(o), Some(t)) => shared::merge3(Some(&b), &o, &t).try_into::<T>().unwrap_or_else(|_| ours.clone()),
        _ => ours.clone(),
    }
}

/// A new id of a saved server: the time in microseconds, a counter and 32
/// random bits. The random part keeps two running copies of the program
/// apart: both counting from 0, they once gave two servers duplicated at
/// the same moment the same id, and the merge of the shared file then took
/// them for one server.
pub fn new_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_micros())
        .unwrap_or(0);
    let mut r = [0u8; 4];
    let r = match getrandom::fill(&mut r) {
        Ok(()) => u32::from_le_bytes(r),
        // No random numbers: the process id still tells the copies apart.
        Err(_) => std::process::id(),
    };
    format!("{t:x}{:02x}{r:08x}", N.fetch_add(1, Ordering::Relaxed) & 0xff)
}

/// System keyring access. All calls block (D-Bus etc.): call them off the UI thread.
pub mod secrets {
    const SERVICE: &str = "rolidscp";

    fn entry(profile_id: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICE, &format!("profile:{profile_id}")).map_err(|e| e.to_string())
    }

    pub fn get(profile_id: &str) -> Result<Option<String>, String> {
        match entry(profile_id)?.get_password() {
            Ok(p) => Ok(Some(p)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn set(profile_id: &str, password: &str) -> Result<(), String> {
        entry(profile_id)?
            .set_password(password)
            .map_err(|e| e.to_string())
    }

    pub fn delete(profile_id: &str) -> Result<(), String> {
        match entry(profile_id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_proxy_choice_is_saved_and_old_profiles_take_the_default() {
        use super::*;
        let old: Profiles = toml::from_str("[[profile]]\nid = \"a\"\nname = \"a\"\nhost = \"a.example.com\"\nport = 22\nuser = \"alex\"\n").unwrap();
        assert_eq!(old.list[0].proxy, ProxyChoice::Default);
        let own = ProxyConfig { kind: ProxyKind::Http, host: "proxy.example.net".into(), port: 3128, user: Some("alex".into()), save_password: true, plain_http_ok: true };
        for choice in [ProxyChoice::Default, ProxyChoice::None, ProxyChoice::Own(Box::new(own.clone()))] {
            let ps = Profiles { list: vec![Profile { id: "a".into(), proxy: choice.clone(), ..Default::default() }] };
            let text = toml::to_string(&ps).unwrap();
            assert_eq!(text.contains("proxy"), choice != ProxyChoice::Default, "{text}");
            let back: Profiles = toml::from_str(&text).unwrap();
            assert_eq!(back.list[0].proxy, choice);
            assert_eq!(ps.target(&back.list[0]).proxy, choice, "the target carries the choice");
        }
        let st = Settings { default_proxy: Some(own.clone()), ..Default::default() };
        let back: Settings = toml::from_str(&toml::to_string(&st).unwrap()).unwrap();
        assert_eq!(back.default_proxy, Some(own));
    }

    #[test]
    fn a_command_is_approved_only_in_its_exact_text() {
        use super::*;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("state/approved_commands.toml");
        let cmd = "ssh -W 'web.example.com:22' \"gw\" # 100% \\ x";
        assert!(!command_approved(&p, cmd));
        approve_command(&p, cmd).unwrap();
        assert!(command_approved(&p, cmd));
        assert!(!command_approved(&p, "ssh -W 'web.example.com:22' \"gw\""));
        assert!(!command_approved(&p, &format!("{cmd} ")));
        approve_command(&p, "nc %h %p").unwrap();
        assert!(command_approved(&p, cmd) && command_approved(&p, "nc %h %p"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn two_copies_approving_at_once_lose_nothing() {
        use super::*;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("approved_commands.toml");
        std::thread::scope(|s| {
            for t in 0..4 {
                let p = &p;
                s.spawn(move || {
                    for i in 0..25 {
                        approve_command(p, &format!("cmd {t} {i}")).unwrap();
                    }
                });
            }
        });
        for t in 0..4 {
            for i in 0..25 {
                assert!(command_approved(&p, &format!("cmd {t} {i}")), "{t} {i}");
            }
        }
    }

    #[test]
    fn the_command_of_a_saved_server_reaches_its_target() {
        use super::*;
        let mut ps = Profiles::default();
        ps.list.push(Profile { id: "a".into(), name: "a".into(), host: "a.example.com".into(), port: 22, user: "alex".into(), proxy_command: Some("nc %h %p".into()), ..Default::default() });
        let t = ps.target(&ps.list[0]);
        assert_eq!(t.proxy_command.as_deref(), Some("nc %h %p"));
    }

    fn s0(d: &tempfile::TempDir) -> std::path::PathBuf {
        d.path().join("cut.toml")
    }

    /// A damaged file costs only what is damaged in it, and the original is
    /// kept before anything is written over it.
    #[test]
    fn damaged_files_are_kept_and_read_as_far_as_possible() {
        use super::*;
        let d = tempfile::tempdir().unwrap();
        // One server with a port that is not a number, between two good ones.
        let p = d.path().join("profiles.toml");
        let text = "[[profile]]\nid = \"a\"\nname = \"A\"\nhost = \"a.example.com\"\nport = 22\nuser = \"alex\"\n\n\
                    [[profile]]\nid = \"b\"\nname = \"B\"\nhost = \"b.example.com\"\nport = \"x\"\nuser = \"alex\"\n\n\
                    [[profile]]\nid = \"c\"\nname = \"C\"\nhost = \"c.example.com\"\nport = 2222\nuser = \"alex\"\n";
        std::fs::write(&p, text).unwrap();
        let (got, dmg) = *load::<Profiles>(&p).unwrap_err();
        assert_eq!(got.list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
        assert_eq!(dmg.dropped, ["profile[2]"]);
        assert_eq!(std::fs::read_to_string(dmg.backup.unwrap()).unwrap(), text);
        // Cut off in the middle of a string: the broken line goes, and with it the
        // server it leaves incomplete; a second copy of the file is kept.
        std::fs::write(&p, "[[profile]]\nid = \"a").unwrap();
        let (got, dmg) = *load::<Profiles>(&p).unwrap_err();
        assert!(got.list.is_empty());
        assert_eq!(dmg.dropped, ["line 2", "profile[1]"]);
        assert_eq!(dmg.backup.unwrap().file_name().unwrap(), "profiles.toml.damaged-2");
        // A quote left open: only that line is lost.
        std::fs::write(s0(&d), "language = \"cs\"\neditor_command = \"mousepad\ndate_iso = true\n").unwrap();
        let (got, dmg) = *load::<Settings>(&s0(&d)).unwrap_err();
        assert_eq!((got.language.as_deref(), got.date_iso, got.editor_command), (Some("cs"), true, None));
        assert_eq!(dmg.dropped, ["line 2"]);
        // A setting of the wrong type: only that one is left out.
        let s = d.path().join("settings.toml");
        std::fs::write(&s, "speed_limit_kib = \"fast\"\nlanguage = \"cs\"\n[columns.full]\nsize = 90.0\ndate = \"wide\"\n").unwrap();
        let (got, dmg) = *load::<Settings>(&s).unwrap_err();
        assert_eq!(got.language.as_deref(), Some("cs"));
        assert_eq!(got.columns.get("full").and_then(|c| c.size), Some(90.0));
        assert_eq!(dmg.dropped, ["columns.full.date", "speed_limit_kib"]);
        // A tab of a kind a newer version made: the other tabs stay.
        let w = d.path().join("workspace.toml");
        std::fs::write(&w, "[[left.tab]]\ncolor = \"#FFFFFF\"\n[left.tab.location]\nkind = \"local\"\npath = \"/tmp\"\n\
                            [[left.tab]]\ncolor = \"#FFFFFF\"\n[left.tab.location]\nkind = \"cloud\"\npath = \"/x\"\n").unwrap();
        let (got, dmg) = *load::<Workspace>(&w).unwrap_err();
        assert_eq!(got.left.tabs.len(), 1);
        assert_eq!(dmg.dropped, ["left.tab[2]"]);
    }

    /// What a newer version wrote and this one does not know stays in the
    /// file when this version saves it (a trip to an older version and back).
    #[test]
    fn values_of_newer_versions_survive_a_save() {
        use super::*;
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("settings.toml");
        std::fs::write(&s, "language = \"cs\"\nspeed_limit_kib = 100\nfuture_option = 5\n[future_table]\nx = 1\n[columns.full]\nsize = 90.0\nfuture_width = 3.0\n").unwrap();
        let mut v: Settings = load(&s).unwrap();
        v.language = Some("de".into());
        v.speed_limit_kib = None; // removed here: must not come back
        save(&s, &v).unwrap();
        let back: toml::Table = toml::from_str(&std::fs::read_to_string(&s).unwrap()).unwrap();
        assert_eq!(back.get("language").and_then(|v| v.as_str()), Some("de"));
        assert!(!back.contains_key("speed_limit_kib"));
        assert_eq!(back.get("future_option").and_then(|v| v.as_integer()), Some(5));
        assert!(back.get("future_table").is_some());
        assert_eq!(back["columns"]["full"].get("future_width").and_then(|v| v.as_float()), Some(3.0));
        // A server's field of a newer version, kept by id; a removed server stays removed.
        let p = d.path().join("profiles.toml");
        std::fs::write(&p, "[[profile]]\nid = \"a\"\nname = \"A\"\nhost = \"h\"\nport = 22\nuser = \"u\"\njump = \"bastion\"\n\
                            [[profile]]\nid = \"b\"\nname = \"B\"\nhost = \"h\"\nport = 22\nuser = \"u\"\njump = \"x\"\n").unwrap();
        let mut pr: Profiles = load(&p).unwrap();
        pr.remove("b");
        sync(&p, &mut pr, true).unwrap();
        let back: toml::Table = toml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let list = back["profile"].as_array().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].get("jump").and_then(|v| v.as_str()), Some("bastion"));
    }

    /// Two running copies of the program (two processes: this test binary
    /// started twice) add servers to one `profiles.toml` at the same time and
    /// change the same settings file. No server is lost and the file is never
    /// damaged.
    #[test]
    fn two_copies_saving_at_once_lose_nothing() {
        use super::*;
        const EACH: usize = 40;
        if let Some(who) = std::env::var_os("ROLIDSCP_TEST_COPY") {
            let who = who.to_string_lossy().into_owned();
            let path = config_dir().join("profiles.toml");
            let mut p: Profiles = load(&path).unwrap();
            for i in 0..EACH {
                p.upsert(Profile { id: format!("{who}-{i}"), name: format!("{who} {i}"), host: "example.com".into(), port: 22, ..Default::default() });
                save_profiles(&mut p).unwrap();
                // A settings value of this copy, next to the other copy's.
                let mut s: toml::Table = load_file("settings.toml").unwrap();
                s.insert(format!("last_{who}"), toml::Value::Integer(i as i64));
                save_file_shared("settings.toml", &mut s).unwrap();
            }
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let start = |who: &str| {
            std::process::Command::new(&exe)
                .args(["--exact", "tests::two_copies_saving_at_once_lose_nothing", "--test-threads=1"])
                .env("ROLIDSCP_TEST_COPY", who)
                .env("ROLIDSCP_CONFIG_DIR", d.path())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let (mut a, mut b) = (start("a"), start("b"));
        assert!(a.wait().unwrap().success() && b.wait().unwrap().success());
        let p: Profiles = load(&d.path().join("profiles.toml")).unwrap();
        assert_eq!(p.list.len(), 2 * EACH, "servers lost: {:?}", p.list.iter().map(|p| &p.id).collect::<Vec<_>>());
        let s: toml::Table = load(&d.path().join("settings.toml")).unwrap();
        assert_eq!((s.get("last_a"), s.get("last_b")), (Some(&toml::Value::Integer(EACH as i64 - 1)), Some(&toml::Value::Integer(EACH as i64 - 1))));
        // Only the two files: no temp file left behind.
        let mut names: Vec<_> = std::fs::read_dir(d.path()).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names, ["profiles.toml", "settings.toml"]);
    }

    /// Two running copies change proxies at the same time: one the default
    /// proxy of Settings and the own proxy of its server, the other another
    /// setting and another server (no proxy). Each keeps what it changed.
    #[test]
    fn two_copies_setting_proxies_lose_nothing() {
        use super::*;
        const EACH: u16 = 25;
        let proxy = |port: u16| ProxyConfig { kind: ProxyKind::Socks5, host: "proxy.example.net".into(), port, user: Some("alex".into()), save_password: true, plain_http_ok: false };
        if let Some(who) = std::env::var_os("ROLIDSCP_TEST_PROXY_COPY") {
            let a = who == "a";
            let mut p: Profiles = load(&config_dir().join("profiles.toml")).unwrap();
            let mut st: Settings = load(&config_dir().join("settings.toml")).unwrap();
            for i in 0..EACH {
                let (id, choice, port) = if a { ("sa", ProxyChoice::Own(Box::new(proxy(1000 + i))), 22) } else { ("sb", ProxyChoice::None, 22 + i) };
                p.upsert(Profile { id: id.into(), name: id.into(), host: "example.com".into(), port, proxy: choice, ..Default::default() });
                save_profiles(&mut p).unwrap();
                if a {
                    st.default_proxy = Some(proxy(2000 + i));
                } else {
                    st.speed_limit_kib = Some(u64::from(i));
                }
                save_file_shared("settings.toml", &mut st).unwrap();
            }
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let start = |who: &str| {
            std::process::Command::new(&exe)
                .args(["--exact", "tests::two_copies_setting_proxies_lose_nothing", "--test-threads=1"])
                .env("ROLIDSCP_TEST_PROXY_COPY", who)
                .env("ROLIDSCP_CONFIG_DIR", d.path())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let (mut a, mut b) = (start("a"), start("b"));
        assert!(a.wait().unwrap().success() && b.wait().unwrap().success());
        let p: Profiles = load(&d.path().join("profiles.toml")).unwrap();
        let get = |id: &str| p.list.iter().find(|x| x.id == id).unwrap_or_else(|| panic!("server {id} lost"));
        assert_eq!(get("sa").proxy, ProxyChoice::Own(Box::new(proxy(1000 + EACH - 1))));
        assert_eq!((get("sb").proxy.clone(), get("sb").port), (ProxyChoice::None, 22 + EACH - 1));
        let st: Settings = load(&d.path().join("settings.toml")).unwrap();
        assert_eq!(st.default_proxy, Some(proxy(2000 + EACH - 1)));
        assert_eq!(st.speed_limit_kib, Some(u64::from(EACH - 1)));
    }

    fn fav(path: &str, name: Option<&str>) -> Favorite {
        Favorite { name: name.map(str::to_owned), location: Location::Local { path: path.into() } }
    }

    #[test]
    fn favorites_of_two_copies_are_merged() {
        let base = [fav("/a", None), fav("/b", None), fav("/c", None)];
        // Ours: added /d, renamed /a. Theirs: added /e, removed /b.
        let ours = [fav("/a", Some("A")), fav("/b", None), fav("/c", None), fav("/d", None)];
        let theirs = [fav("/a", None), fav("/c", None), fav("/e", None)];
        assert_eq!(
            merge_favorites(&base, &ours, &theirs),
            [fav("/a", Some("A")), fav("/c", None), fav("/e", None), fav("/d", None)]
        );
        // The same folder with or without the last slash is one favorite
        // (written as the copy saving now has it).
        assert_eq!(merge_favorites(&[], &[fav("/x/", None)], &[fav("/x", None)]), [fav("/x/", None)]);
        // Both renamed it: ours (saved now) wins.
        assert_eq!(merge_favorites(&[fav("/a", None)], &[fav("/a", Some("ours"))], &[fav("/a", Some("theirs"))]), [fav("/a", Some("ours"))]);
        // A server folder is not the same as the local folder of the same path.
        let remote = Favorite {
            name: None,
            location: Location::Remote {
                target: RemoteTarget { profile: Some("p1".into()), host: "example.com".into(), port: 22, user: "alex".into(), key_path: None, jump: None, ssh_config: None, proxy_command: None, proxy: Default::default(), ways: Vec::new() },
                path: "/a".into(),
            },
        };
        assert_eq!(merge_favorites(&[], &[fav("/a", None)], std::slice::from_ref(&remote)), [remote, fav("/a", None)]);
    }

    /// Two running copies add favorite folders at the same time, each with
    /// its own tabs: no favorite is lost (ADR 0018), the tabs are the ones
    /// saved last.
    #[test]
    fn two_copies_adding_favorites_lose_none() {
        use super::*;
        const EACH: usize = 30;
        if let Some(who) = std::env::var_os("ROLIDSCP_TEST_FAV_COPY") {
            let who = who.to_string_lossy().into_owned();
            let mut w: Workspace = load(&config_dir().join("workspace.toml")).unwrap();
            for i in 0..EACH {
                w.favorites.push(Favorite { name: None, location: Location::Local { path: format!("/{who}/{i}") } });
                w.left.active = i;
                save_workspace(&mut w).unwrap();
            }
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let start = |who: &str| {
            std::process::Command::new(&exe)
                .args(["--exact", "tests::two_copies_adding_favorites_lose_none", "--test-threads=1"])
                .env("ROLIDSCP_TEST_FAV_COPY", who)
                .env("ROLIDSCP_CONFIG_DIR", d.path())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let (mut a, mut b) = (start("a"), start("b"));
        assert!(a.wait().unwrap().success() && b.wait().unwrap().success());
        let w: Workspace = load(&d.path().join("workspace.toml")).unwrap();
        let mut got: Vec<&str> = w.favorites.iter().map(|f| f.location.path()).collect();
        got.sort_unstable();
        assert_eq!(got.len(), 2 * EACH, "favorites lost: {got:?}");
        assert_eq!(w.left.active, EACH - 1);
    }

    #[test]
    fn conflict_presets_default_and_round_trip() {
        let s = Settings::default();
        assert_eq!(s.drop_preset(), ConflictPreset::Skip, "dragging never overwrites by default");
        assert_eq!(s.copy_preset(), ConflictPreset::Overwrite, "F5 stays as it was");
        let mut s = Settings {
            drop_conflict: Some(ConflictPreset::Ask),
            copy_conflict: Some(ConflictPreset::Newer),
            ..Default::default()
        };
        s.open_with.insert("log".into(), OpenWith::Desktop("org.gnome.TextEditor.desktop".into()));
        let text = toml::to_string_pretty(&s).unwrap();
        assert!(text.contains("drop_conflict = \"ask\""), "{text}");
        assert!(text.contains("copy_conflict = \"newer\""), "{text}");
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.drop_preset(), ConflictPreset::Ask);
        assert_eq!(back.copy_preset(), ConflictPreset::Newer);
        assert_eq!(back.open_with.get("log"), Some(&OpenWith::Desktop("org.gnome.TextEditor.desktop".into())));
        // An old settings.toml without the keys still loads.
        let old: Settings = toml::from_str("speed_limit_kib = 4096\n").unwrap();
        assert_eq!(old.drop_preset(), ConflictPreset::Skip);
    }

    #[test]
    fn include_folders_of_mask_marking_is_remembered() {
        let mut s = super::Settings::default();
        // Nothing remembered yet: the default from Settings, both dialogs.
        assert!(!s.mark_group_dirs(true, false) && !s.mark_group_dirs(false, false));
        s.mask_dirs = true;
        assert!(s.mark_group_dirs(true, false) && s.mark_group_dirs(false, false));
        // Select group: turned off and confirmed; Unselect keeps its own.
        s.remember_mark_group_dirs(true, false, false);
        assert!(!s.mark_group_dirs(true, false));
        assert!(s.mark_group_dirs(false, false));
        s.remember_mark_group_dirs(false, true, false);
        // Survives a restart (written and read back), the last mask too.
        s.remember_mask("*.log");
        let text = toml::to_string_pretty(&s).unwrap();
        let mut back: super::Settings = toml::from_str(&text).unwrap();
        assert!(!back.mark_group_dirs(true, false) && back.mark_group_dirs(false, false));
        assert_eq!(back.mark_masks.first().map(String::as_str), Some("*.log"));
        // Production: always opens off, and confirming there changes nothing.
        back.remember_mark_group_dirs(true, true, false);
        assert!(!back.mark_group_dirs(true, true) && !back.mark_group_dirs(false, true));
        back.remember_mark_group_dirs(true, false, true);
        back.remember_mark_group_dirs(false, false, true);
        assert!(back.mark_group_dirs(true, false) && back.mark_group_dirs(false, false));
        // Old settings without the keys.
        let old: super::Settings = toml::from_str("mask_dirs = true\n").unwrap();
        assert!(old.mark_group_dirs(true, false));
    }

    #[test]
    fn hidden_nav_bar_is_remembered() {
        let s = Settings::default();
        assert!(!s.hide_nav_bar, "the bar is shown by default");
        assert!(!toml::to_string_pretty(&s).unwrap().contains("hide_nav_bar"), "nothing written while shown");
        let s = Settings { hide_nav_bar: true, ..Default::default() };
        let text = toml::to_string_pretty(&s).unwrap();
        assert!(text.contains("hide_nav_bar = true"), "{text}");
        let back: Settings = toml::from_str(&text).unwrap();
        assert!(back.hide_nav_bar);
        // Settings from before 0.8.12: the bar is shown.
        let old: Settings = toml::from_str("hide_toolbar = true\n").unwrap();
        assert!(!old.hide_nav_bar && old.hide_toolbar);
    }

    #[test]
    fn workspace_migration_from_shared_tabs() {
        let old = r##"
active_tab = 0
[[tab]]
name = "web"
color = "#FFD1DC"
active = 1
[[tab.panes]]
kind = "local"
path = "/home/a"
[[tab.panes]]
kind = "local"
path = "/srv"
"##;
        let mut w: super::Workspace = toml::from_str(old).unwrap();
        w.migrate();
        assert_eq!(w.left.tabs.len(), 1);
        assert_eq!(w.right.tabs.len(), 1);
        assert_eq!(w.right.tabs[0].location, super::Location::Local { path: "/srv".into() });
        assert_eq!(w.left.tabs[0].color, "#FFD1DC");
        // The new format round-trips and does not write the legacy key.
        let text = toml::to_string(&w).unwrap();
        assert!(!text.contains("panes"), "{text}");
        let back: super::Workspace = toml::from_str(&text).unwrap();
        assert_eq!(back.left, w.left);
    }

    use super::*;

    #[test]
    fn old_profiles_mean_keyring_new_ones_the_vault() {
        let old = "[[profile]]\nid = \"a\"\nname = \"A\"\nhost = \"h\"\nport = 22\nuser = \"u\"\nsave_password = true\n";
        let p: Profiles = toml::from_str(old).unwrap();
        assert!(p.list[0].password_in_keyring());
        assert!(!p.list[0].password_in_vault());
        let new = Profile { save_password: true, ..Default::default() };
        assert!(new.password_in_vault());
        let text = toml::to_string(&Profiles { list: vec![new] }).unwrap();
        assert!(text.contains("password_store = \"vault\""), "{text}");
        let back: Profiles = toml::from_str(&text).unwrap();
        assert!(back.list[0].password_in_vault());
    }

    fn remote(profile: Option<&str>, host: &str, path: &str) -> Location {
        Location::Remote {
            target: RemoteTarget { profile: profile.map(Into::into), host: host.into(), port: 22, user: "u".into(), key_path: None, jump: None, ssh_config: None, proxy_command: None, proxy: Default::default(), ways: Vec::new() },
            path: path.into(),
        }
    }

    #[test]
    fn favorites_add_remove_order_and_save() {
        let mut ws = Places::default();
        let a = Location::Local { path: "/home/u/a".into() };
        assert!(ws.toggle_favorite(a.clone()));
        assert!(ws.is_favorite(&Location::Local { path: "/home/u/a/".into() }), "a trailing slash is the same folder");
        // A remote folder is bound to its profile, not to the host name.
        assert!(ws.toggle_favorite(remote(Some("p1"), "old.example", "/srv")));
        assert!(ws.is_favorite(&remote(Some("p1"), "new.example", "/srv")));
        assert!(!ws.is_favorite(&remote(Some("p2"), "old.example", "/srv")));
        assert!(!ws.is_favorite(&Location::Local { path: "/srv".into() }));
        assert!(ws.toggle_favorite(Location::Local { path: "/c".into() }));
        assert_eq!(ws.move_favorite(2, -1), 1);
        assert_eq!(ws.move_favorite(0, -1), 0, "the first one stays");
        assert_eq!(ws.move_favorite(2, 1), 2, "the last one stays");
        let paths: Vec<&str> = ws.favorites.iter().map(|f| f.location.path()).collect();
        assert_eq!(paths, ["/home/u/a", "/c", "/srv"]);
        ws.favorites[1].name = Some("Drive C".into());
        let w = Workspace { favorites: ws.favorites.clone(), ..Default::default() };
        let text = toml::to_string(&w).unwrap();
        let back: Workspace = toml::from_str(&text).unwrap();
        assert_eq!(back.favorites, ws.favorites);
        assert!(!ws.toggle_favorite(a.clone()), "Ctrl+D again removes it");
        assert_eq!(ws.favorites.len(), 2);
        assert!(!ws.is_favorite(&a));
        // "Add the current folder" never removes it.
        assert!(ws.add_favorite(a.clone()));
        assert!(!ws.add_favorite(Location::Local { path: "/home/u/a/".into() }), "already there");
        assert_eq!(ws.favorites.len(), 3);
        ws.rename_favorite(2, "  Projects  ");
        assert_eq!(ws.favorites[2].name.as_deref(), Some("Projects"));
        ws.rename_favorite(2, " ");
        assert_eq!(ws.favorites[2].name, None, "an empty name shows the path");
        assert!(ws.remove_favorite(2).is_some_and(|f| f.location == a));
        assert!(ws.remove_favorite(9).is_none());
        assert!(!ws.is_favorite(&a));
    }

    #[test]
    fn vault_lock_keeps_the_old_setting_and_has_a_new_default() {
        let s = Settings::default();
        assert_eq!(s.vault_lock_after(), Some(60), "the default is 60 s");
        let old: Settings = toml::from_str("vault_lock_minutes = 15").unwrap();
        assert_eq!(old.vault_lock_after(), Some(15 * 60), "a setting from 0.8.7 stays");
        let mut s = old.clone();
        s.set_vault_lock_after(Some(30));
        assert_eq!(s.vault_lock_after(), Some(30));
        s.set_vault_lock_after(None);
        assert_eq!(s.vault_lock_after(), None, "never");
        let text = toml::to_string(&s).unwrap();
        assert!(!text.contains("vault_lock_minutes"), "{text}");
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.vault_lock_after(), None, "never is saved, not mistaken for the default");
    }

    #[test]
    fn copy_targets_are_kept_per_disk() {
        let mut p = Places::default();
        let srv = |path: &str| remote(Some("p"), "h", path);
        p.remember_target(Location::Local { path: "/a".into() });
        p.remember_target(srv("/srv"));
        p.remember_target(Location::Local { path: "/b".into() });
        p.remember_target(Location::Local { path: "/a/".into() });
        assert_eq!(p.targets_on(&Location::Local { path: "/x".into() }), vec!["/a/", "/b"]);
        assert_eq!(p.targets_on(&srv("/")), vec!["/srv"]);
    }

    #[test]
    fn recent_places_newest_first_without_duplicates() {
        let mut ws = Places::default();
        for i in 0..20 {
            ws.remember(Location::Local { path: format!("/d{i}") });
        }
        ws.remember(Location::Local { path: "/d17/".into() });
        ws.remember(remote(Some("p1"), "h", "/srv"));
        assert_eq!(ws.recent.len(), RECENT_MAX);
        assert_eq!(ws.recent[0].path(), "/srv");
        assert_eq!(ws.recent[1].path(), "/d17/");
        assert_eq!(ws.recent.iter().filter(|l| l.path().starts_with("/d17")).count(), 1);
        assert_eq!(ws.recent[2].path(), "/d19");
    }

    #[test]
    fn column_widths_are_saved_per_panel_and_style() {
        let mut s = Settings::default();
        assert!(!toml::to_string(&s).unwrap().contains("columns"), "nothing saved by default");
        s.columns.insert(columns_key(false, "full"), ColumnWidths { ext: Some(80.0), ..Default::default() });
        s.columns.insert(columns_key(true, "full"), ColumnWidths { size: Some(120.5), mode: Some(40.0), ..Default::default() });
        let text = toml::to_string_pretty(&s).unwrap();
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.columns, s.columns);
        assert_eq!(back.columns["left/full"].ext, Some(80.0));
        assert_eq!(back.columns["left/full"].size, None);
        assert_eq!(back.columns["right/full"].size, Some(120.5));
        assert!(ColumnWidths::default().is_default());
        // An older file without the key loads with the defaults.
        let old: Settings = toml::from_str("").unwrap();
        assert!(old.columns.is_empty());
    }

    /// Ids made at the same moment by two copies of the program differ
    /// (the counter of each copy starts at 0).
    #[test]
    fn new_ids_of_two_copies_differ() {
        if std::env::var_os("ROLIDSCP_TEST_ID").is_some() {
            println!("ID {}", new_id());
            return;
        }
        let ids: std::collections::HashSet<String> = (0..1000).map(|_| new_id()).collect();
        assert_eq!(ids.len(), 1000);
        // Two processes, each with its first id: the time may be the same, the rest not.
        let exe = std::env::current_exe().unwrap();
        let run = || {
            std::process::Command::new(&exe)
                .args(["--exact", "tests::new_ids_of_two_copies_differ", "--test-threads=1", "--nocapture"])
                .env("ROLIDSCP_TEST_ID", "1")
                .output()
                .unwrap()
        };
        let id = |o: std::process::Output| {
            String::from_utf8(o.stdout).unwrap().lines().find_map(|l| l.split_once("ID ").map(|(_, id)| id.trim().to_owned())).unwrap()
        };
        let (a, b) = (id(run()), id(run()));
        assert_ne!(&a[a.len() - 8..], &b[b.len() - 8..], "{a} {b}");
    }

    /// The clock warning of 0.9.0: settings of older versions have no key and
    /// mean "warn"; the key is written only when the warning is turned off.
    #[test]
    fn the_clock_warning_is_on_in_older_settings() {
        let old: Settings = toml::from_str("speed_limit_kib = 4096\nseconds = true\n").unwrap();
        assert!(!old.clock_warning_off);
        assert!(!toml::to_string(&old).unwrap().contains("clock_warning"));
        let off = Settings { clock_warning_off: true, ..Default::default() };
        let text = toml::to_string(&off).unwrap();
        assert!(text.contains("clock_warning_off = true"), "{text}");
        assert!(toml::from_str::<Settings>(&text).unwrap().clock_warning_off);
    }

    /// "On Wayland, use X11" of 0.9.1: off in settings of older versions, and
    /// the key is written only when it is turned on.
    fn route_profiles() -> Profiles {
        let mut ps = Profiles::default();
        for (id, host, jump) in [("a", "a.lan", Some("b")), ("b", "b.example", Some("c")), ("c", "c.example", None), ("d", "d.lan", None)] {
            ps.upsert(Profile { id: id.into(), name: id.into(), host: host.into(), port: 22, user: "u".into(), jump: jump.map(Into::into), ..Default::default() });
        }
        ps
    }

    #[test]
    fn a_route_goes_through_the_jump_hosts_and_names_them_in_its_key() {
        let ps = route_profiles();
        let t = ps.target(ps.get("a").unwrap());
        assert_eq!(t.key(), "u@a.lan:22 via u@b.example:22 via u@c.example:22");
        let hops: Vec<&str> = t.jumps().iter().map(|j| j.host.as_str()).collect();
        assert_eq!(hops, ["b.example", "c.example"]);
        assert_eq!(ps.target(ps.get("d").unwrap()).key(), "u@d.lan:22");
        // Who goes through whom.
        let names = |id: &str| ps.used_as_jump(id).iter().map(|p| p.id.clone()).collect::<Vec<_>>();
        assert_eq!(names("c"), ["a", "b"]);
        assert_eq!(names("b"), ["a"]);
        assert!(names("a").is_empty());
    }

    #[test]
    fn loops_and_long_chains_are_refused() {
        let mut ps = route_profiles();
        assert_eq!(ps.route_problem("c", "a"), Some(RouteProblem::Loop));
        assert_eq!(ps.route_problem("a", "a"), Some(RouteProblem::Loop));
        assert_eq!(ps.route_problem("d", "a"), None);
        assert_eq!(ps.route_problem("d", "gone"), Some(RouteProblem::Missing));
        // A loop saved anyway (by an older copy, by hand) ends the route instead of hanging.
        let mut c = ps.get("c").unwrap().clone();
        c.jump = Some("a".into());
        ps.upsert(c);
        let t = ps.target(ps.get("a").unwrap());
        assert_eq!(t.jumps().len(), 2);
        // At most MAX_JUMPS one after another.
        let mut ps = Profiles::default();
        for i in 0..7 {
            let jump = (i < 6).then(|| format!("p{}", i + 1));
            ps.upsert(Profile { id: format!("p{i}"), name: format!("p{i}"), host: format!("h{i}"), port: 22, jump, ..Default::default() });
        }
        // p3 → p4 → p5 → p6: four jump hosts.
        assert_eq!(ps.route_problem("x", "p3"), None);
        assert_eq!(ps.route_problem("x", "p2"), Some(RouteProblem::TooLong));
        assert!(ps.target(ps.get("p0").unwrap()).jumps().len() <= MAX_JUMPS);
    }

    #[test]
    fn profiles_and_tabs_without_a_jump_host_stay_as_they_were() {
        let ps: Profiles = toml::from_str("[[profile]]\nid = \"x\"\nname = \"X\"\nhost = \"h\"\nport = 22\nuser = \"u\"\n").unwrap();
        assert_eq!(ps.list[0].jump, None);
        let out = toml::to_string(&ps).unwrap();
        assert!(!out.contains("jump"), "{out}");
        let t: RemoteTarget = toml::from_str("host = \"h\"\nport = 22\nuser = \"u\"\n").unwrap();
        assert!(t.jump.is_none());
        assert_eq!(t.key(), "u@h:22");
    }

    #[test]
    fn older_settings_delete_to_the_trash() {
        let old: Settings = toml::from_str("show_toolbar = true\n").unwrap();
        assert!(!old.delete_permanently);
        assert!(!toml::to_string(&old).unwrap().contains("delete_permanently"));
        let off = Settings { delete_permanently: true, ..Default::default() };
        assert!(toml::from_str::<Settings>(&toml::to_string(&off).unwrap()).unwrap().delete_permanently);
    }

    #[test]
    fn x11_on_wayland_is_off_in_older_settings() {
        let old: Settings = toml::from_str("speed_limit_kib = 4096\nclock_warning_off = true\n").unwrap();
        assert!(!old.x11_on_wayland);
        assert!(!toml::to_string(&old).unwrap().contains("x11_on_wayland"));
        let on = Settings { x11_on_wayland: true, ..Default::default() };
        let text = toml::to_string(&on).unwrap();
        assert!(text.contains("x11_on_wayland = true"), "{text}");
        assert!(toml::from_str::<Settings>(&text).unwrap().x11_on_wayland);
    }

    #[test]
    fn roundtrip_files() {
        let dir = std::env::temp_dir().join(format!("rolid-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut profiles = Profiles::default();
        profiles.upsert(Profile {
            id: new_id(),
            name: "Production".into(),
            host: "example.org".into(),
            port: 22,
            user: "deploy".into(),
            color: Some("#FFD1DC".into()),
            production: true,
            ..Default::default()
        });
        let ws = Workspace {
            active_side: 1,
            left: SideState {
                active: 0,
                tabs: vec![PanelTab {
                    name: None,
                    color: "#C1F0D6".into(),
                    location: Location::Local {
                        path: "/home/u".into(),
                    },
                    view: Some(ViewStyle::Brief),
                }],
            },
            right: SideState {
                active: 0,
                tabs: vec![PanelTab {
                    name: Some("Web".into()),
                    color: "#FFD1DC".into(),
                    location: Location::Remote {
                        target: RemoteTarget {
                            profile: Some(profiles.list[0].id.clone()),
                            host: "example.org".into(),
                            port: 22,
                            user: "deploy".into(),
                            key_path: None,
                            jump: None,
                            ssh_config: None,
                            proxy_command: None,
                            proxy: Default::default(),
                            ways: Vec::new(),
                        },
                        path: "/var/www".into(),
                    },
                    view: None,
                }],
            },
            favorites: vec![Favorite { name: Some("Projects".into()), location: Location::Local { path: "/home/u/p".into() } }],
            recent: vec![Location::Local { path: "/tmp".into() }],
            targets: vec![Location::Local { path: "/srv/www".into() }],
            legacy_tabs: vec![],
        };
        let pp = dir.join("profiles.toml");
        let wp = dir.join("workspace.toml");
        save(&pp, &profiles).unwrap();
        save(&wp, &ws).unwrap();
        assert_eq!(load::<Profiles>(&pp).unwrap(), profiles);
        assert_eq!(load::<Workspace>(&wp).unwrap(), ws);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&pp).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        // Missing file -> defaults
        assert_eq!(
            load::<Workspace>(&dir.join("nope.toml")).unwrap(),
            Workspace::default()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// Several ways to one saved server (0.9.3, ADR 0014 and 0025).
#[cfg(test)]
mod way_tests {
    use super::*;

    fn way(host: &str, port: u16) -> Way {
        Way { host: host.into(), port, ..Default::default() }
    }

    fn server(id: &str, host: &str, jump: Option<&str>) -> Profile {
        Profile { id: id.into(), name: id.into(), host: host.into(), port: 22, user: "alex".into(), jump: jump.map(Into::into), ..Default::default() }
    }

    #[test]
    fn a_saved_server_of_0_9_2_is_one_way_and_is_written_back_as_it_was() {
        let old = "[[profile]]\nid = \"a\"\nname = \"Web\"\nhost = \"web.example.com\"\nport = 2222\nuser = \"alex\"\n\
                   production = false\nsave_password = false\npassword_store = \"vault\"\njump = \"b\"\n\n\
                   [[profile]]\nid = \"b\"\nname = \"Bastion\"\nhost = \"bastion.example.com\"\nport = 22\nuser = \"alex\"\n\
                   production = false\nsave_password = false\npassword_store = \"vault\"\nproxy_command = \"nc %h %p\"\n";
        let p: Profiles = toml::from_str(old).unwrap();
        let a = p.get("a").unwrap();
        assert_eq!(a.all_ways(), [Way { host: "web.example.com".into(), port: 2222, jump: Some("b".into()), ..Default::default() }]);
        let b = p.get("b").unwrap();
        assert_eq!(b.all_ways(), [Way { host: "bastion.example.com".into(), port: 22, proxy_command: Some("nc %h %p".into()), ..Default::default() }]);
        assert_eq!(toml::to_string(&p).unwrap(), old, "written back without a change");
    }

    #[test]
    fn ways_are_kept_in_their_order() {
        let mut p = server("a", "", None);
        let ways = vec![
            way("10.0.0.5", 22),
            Way { host: "10.0.0.5".into(), port: 22, jump: Some("bastion".into()), ..Default::default() },
            Way { host: "web.example.com".into(), port: 443, proxy: ProxyChoice::None, ..Default::default() },
            Way { host: "web.example.com".into(), port: 22, proxy_command: Some("nc -X connect -x proxy.example.net:3128 %h %p".into()), ..Default::default() },
        ];
        p.set_ways(ways.clone()).unwrap();
        assert_eq!(p.all_ways(), ways);
        // The first way is the server's own address.
        assert_eq!((p.host.as_str(), p.port), ("10.0.0.5", 22));
        let ps = Profiles { list: vec![p] };
        let back: Profiles = toml::from_str(&toml::to_string(&ps).unwrap()).unwrap();
        assert_eq!(back, ps);
        assert_eq!(back.list[0].all_ways(), ways);
    }

    #[test]
    fn a_way_has_at_most_one_of_a_jump_host_a_proxy_and_a_proxy_command() {
        let own = ProxyChoice::Own(Box::new(ProxyConfig { kind: ProxyKind::Socks5, host: "proxy.example.net".into(), port: 1080, ..Default::default() }));
        let bad = [
            Way { jump: Some("b".into()), proxy: own.clone(), ..way("x", 22) },
            Way { jump: Some("b".into()), proxy_command: Some("nc %h %p".into()), ..way("x", 22) },
            Way { proxy: own.clone(), proxy_command: Some("nc %h %p".into()), ..way("x", 22) },
        ];
        for w in bad {
            assert!(w.problem().is_some(), "{w:?}");
            let mut p = server("a", "x", None);
            assert!(p.set_ways(vec![way("y", 22), w.clone()]).is_err(), "{w:?}");
            assert_eq!(p.all_ways(), [way("x", 22)], "nothing changed");
        }
        // A way without an address is no way.
        assert!(way("  ", 22).problem().is_some());
        assert!(way("x", 0).problem().is_some());
        let mut p = server("a", "x", None);
        assert!(p.set_ways(vec![]).is_err(), "a saved server keeps at least one way");
        // Each one alone is fine; "no proxy" and "the default" go with a jump host.
        for w in [
            Way { jump: Some("b".into()), ..way("x", 22) },
            Way { jump: Some("b".into()), proxy: ProxyChoice::None, ..way("x", 22) },
            Way { proxy: own.clone(), ..way("x", 22) },
            Way { proxy_command: Some("nc %h %p".into()), ..way("x", 22) },
        ] {
            assert_eq!(w.problem(), None, "{w:?}");
        }
    }

    #[test]
    fn a_chain_through_the_ways_of_jump_hosts_has_at_most_four_and_no_loop() {
        let mut ps = Profiles::default();
        // j1 → j2 → j3 → j4 on their first ways; j4's second way goes through j5.
        for (id, jump) in [("j1", Some("j2")), ("j2", Some("j3")), ("j3", Some("j4")), ("j4", None), ("j5", None)] {
            ps.upsert(server(id, &format!("{id}.example.com"), jump));
        }
        let mut j4 = ps.get("j4").unwrap().clone();
        j4.set_ways(vec![way("j4.example.com", 22), Way { jump: Some("j5".into()), ..way("10.0.0.4", 22) }]).unwrap();
        ps.upsert(j4);
        // Through j1: a chain of five on j4's second way.
        assert_eq!(ps.ways_problem("s", &[Way { jump: Some("j1".into()), ..way("s.example.com", 22) }]), Some(RouteProblem::TooLong));
        // Through j2: four at most.
        assert_eq!(ps.ways_problem("s", &[Way { jump: Some("j2".into()), ..way("s.example.com", 22) }]), None);
        // A loop through another way of a jump host.
        let mut j5 = ps.get("j5").unwrap().clone();
        j5.set_ways(vec![way("j5.example.com", 22), Way { jump: Some("s".into()), ..way("10.0.0.5", 22) }]).unwrap();
        ps.upsert(j5);
        assert_eq!(ps.ways_problem("s", &[way("s.example.com", 22), Way { jump: Some("j4".into()), ..way("s", 22) }]), Some(RouteProblem::Loop));
        assert_eq!(ps.ways_problem("s", &[Way { jump: Some("missing".into()), ..way("s", 22) }]), Some(RouteProblem::Missing));
        assert_eq!(ps.ways_problem("s", &[way("s.example.com", 22)]), None);
    }

    #[test]
    fn the_target_of_a_saved_server_has_its_other_ways() {
        let mut ps = Profiles::default();
        ps.upsert(server("b", "bastion.example.com", None));
        let mut a = server("a", "", None);
        a.set_ways(vec![way("10.0.0.5", 22), Way { jump: Some("b".into()), ..way("10.0.0.5", 22) }]).unwrap();
        ps.upsert(a.clone());
        let t = ps.target(&a);
        assert_eq!((t.host.as_str(), t.jump.is_none()), ("10.0.0.5", true));
        assert_eq!(t.ways.len(), 1);
        assert_eq!(t.ways[0].jump.as_ref().map(|j| j.host.as_str()), Some("bastion.example.com"));
        assert_eq!(t.ways[0].profile.as_deref(), Some("a"));
        // The connection is named by the first way, whichever way it takes.
        assert_eq!(t.key(), "alex@10.0.0.5:22");
        // The ways go with the target into the saved tabs and back.
        let back: RemoteTarget = toml::from_str(&toml::to_string(&t).unwrap()).unwrap();
        assert_eq!(back, t);
        // A target of 0.9.2 (no ways) reads as before.
        let old: RemoteTarget = toml::from_str("host = \"h\"\nport = 22\nuser = \"u\"\n").unwrap();
        assert!(old.ways.is_empty());
    }

    /// Two running copies change the ways of two servers at the same time:
    /// each keeps what it changed (as the servers of 0.9.2).
    #[test]
    fn two_copies_changing_ways_lose_nothing() {
        const EACH: u16 = 25;
        if let Some(who) = std::env::var_os("ROLIDSCP_TEST_WAYS_COPY") {
            let id = if who == "a" { "wa" } else { "wb" };
            let mut p: Profiles = load(&config_dir().join("profiles.toml")).unwrap();
            for i in 0..EACH {
                let mut s = p.get(id).cloned().unwrap_or_else(|| server(id, "x", None));
                s.set_ways(vec![way(&format!("{id}.lan"), 22), way(&format!("{id}.example.com"), 1000 + i)]).unwrap();
                p.upsert(s);
                save_profiles(&mut p).unwrap();
            }
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let start = |who: &str| {
            std::process::Command::new(&exe)
                .args(["--exact", "way_tests::two_copies_changing_ways_lose_nothing", "--test-threads=1"])
                .env("ROLIDSCP_TEST_WAYS_COPY", who)
                .env("ROLIDSCP_CONFIG_DIR", d.path())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let (mut a, mut b) = (start("a"), start("b"));
        assert!(a.wait().unwrap().success() && b.wait().unwrap().success());
        let p: Profiles = load(&d.path().join("profiles.toml")).unwrap();
        for id in ["wa", "wb"] {
            let s = p.get(id).unwrap_or_else(|| panic!("server {id} lost"));
            assert_eq!(s.all_ways(), [way(&format!("{id}.lan"), 22), way(&format!("{id}.example.com"), 1000 + EACH - 1)]);
        }
    }
}

#[cfg(test)]
mod scheme_tests {
    /// ADR 0028: a new installation starts with the scheme of the system and
    /// keeps it after its first save; settings of an older version without
    /// the choice stay light; every choice survives a save.
    #[test]
        fn a_new_installation_follows_the_system_and_old_settings_stay_light() {
        use super::*;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("settings.toml");
        let mut s = load_settings(&p).unwrap();
        assert_eq!(s.color_scheme(), ColorScheme::System, "a new installation");
        // The first start saves the settings at once (the donation address):
        // the next start must still follow the system.
        s.donate_address = Some("x".into());
        save(&p, &s).unwrap();
        assert!(std::fs::read_to_string(&p).unwrap().contains("color_scheme = \"system\""));
        assert_eq!(load_settings(&p).unwrap().color_scheme(), ColorScheme::System, "the second start");
        // Settings of 0.9.3 (a file without the key) keep the light scheme.
        std::fs::write(&p, "language = \"cs\"\n").unwrap();
        let old = load_settings(&p).unwrap();
        assert_eq!(old.color_scheme, None);
        assert_eq!(old.color_scheme(), ColorScheme::Light);
        assert_eq!(Settings::default().color_scheme(), ColorScheme::Light);
        // Every choice is written and read back.
        for c in ColorScheme::ALL {
            let s = Settings { color_scheme: Some(c), ..Default::default() };
            save(&p, &s).unwrap();
            assert_eq!(load_settings(&p).unwrap().color_scheme(), c);
        }
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("color_scheme = \"far\""), "{text}");
        // An unknown scheme of a newer version: light, the rest of the file stays.
        std::fs::write(&p, "color_scheme = \"solarized\"\nlanguage = \"cs\"\n").unwrap();
        let (got, _) = *load_settings(&p).unwrap_err();
        assert_eq!((got.color_scheme(), got.language.as_deref()), (ColorScheme::Light, Some("cs")));
    }
}

//! ADR 0028 for everything that opens over the window: every drop-down list,
//! menu, submenu, context menu, tooltip and dialog is opened in every scheme,
//! the pointer goes over each of its items, and every text painted there is
//! checked against what is painted under it. Up to 0.9.4 the check of
//! `scheme_tests` opened no list, had no pointer and left out inactive items:
//! the tree of the path in FAR was cyan on grey (owner's finding).

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::{self, Color32, Event, LayerId, Order, PointerButton, Pos2, Rect};
use rolid_config::{ColorScheme, Location, Profile};
use rolid_core::copy::{Conflict, Failure};
use rolid_core::vfs::{Space, Vfs};
use rolid_local::LocalFs;

use super::scheme_tests::{audit_in, env, flatten, texts, Env};
use super::settings_ui::Sec;
use super::ways_ui::{Route, WayEdit};
use super::{Dialog, PaneRef};
use crate::pane::navbar::MountRow;
use crate::pane::PaneCmd;

/// Every list with a name of its own in the code ([`no_list_is_left_out`]):
/// a new one has to be opened here too.
const LISTS: [&str; 12] = [
    "cf-jump",
    "mark-history",
    "proxy-mode",
    "search-history",
    "settings-font-size",
    "settings-language",
    "settings-preset",
    "settings-vault-lock",
    "way-jump",
    "way-proxy-kind",
    "way-route",
    // `speed_limit_combo`: "settings-speed" and the like.
    "id",
];

/// Opens a dialog.
type Open = fn(&mut super::App);

struct Sweep {
    e: Env,
    choice: ColorScheme,
    /// What could not be read, each kind once.
    found: BTreeSet<String>,
    seen: std::collections::HashSet<(String, Color32, Color32)>,
    /// Layers and texts the pointer was on: the sections of the settings show the same list beside them.
    been: std::collections::HashSet<(LayerId, String)>,
    /// Items the pointer went over.
    items: usize,
}

impl Sweep {
    fn new(choice: ColorScheme) -> Sweep {
        let mut e = env(choice);
        // No fading in, no waiting for tooltips.
        e.ctx.all_styles_mut(|s| {
            s.animation_time = 0.0;
            s.interaction.tooltip_delay = 0.0;
            s.interaction.tooltip_grace_time = 0.0;
            s.interaction.show_tooltips_only_when_still = false;
        });
        let here = |p: &str| Location::Local { path: p.into() };
        e.app.places.favorites = vec![
            rolid_config::Favorite { name: Some("Work".into()), location: here("/srv/work") },
            rolid_config::Favorite { name: None, location: here("/srv/music") },
        ];
        e.app.places.recent = vec![here("/srv/recent")];
        for (id, name, jump) in [("a", "Alpha", None), ("b", "Beta", Some("a")), ("c", "Gamma", None)] {
            e.app.profiles.list.push(Profile {
                id: id.into(),
                name: name.into(),
                host: format!("{id}.example.com"),
                port: 22,
                user: "alex".into(),
                jump: jump.map(str::to_string),
                ..Default::default()
            });
        }
        Sweep { e, choice, found: BTreeSet::new(), seen: Default::default(), been: Default::default(), items: 0 }
    }

    fn still(&mut self) -> Vec<egui::epaint::ClippedShape> {
        self.e.run(Vec::new());
        self.e.run(Vec::new())
    }

    /// Everything over the main window, the lowest first.
    fn layers(&self) -> Vec<(LayerId, Rect)> {
        self.e.ctx.memory(|m| {
            let mut v: Vec<_> =
                m.areas().visible_layer_ids().into_iter().filter(|l| l.order > Order::Background).filter_map(|l| Some((l, m.area_rect(l.id)?))).collect();
            v.sort_by_key(|(l, _)| l.order);
            v
        })
    }

    fn check(&mut self, view: &str, shapes: &[egui::epaint::ClippedShape]) {
        let window = self.e.ctx.global_style().visuals.panel_fill;
        for (_, r) in self.layers() {
            for f in audit_in(shapes, window, r) {
                if self.seen.insert((f.text.clone(), f.fg, f.bg)) {
                    self.found.insert(format!("{:?} / {view}: {f}", self.choice));
                }
            }
        }
    }

    /// What is open now: checked as it is and with the pointer on every
    /// text in it, also in the submenus that opens.
    fn sweep(&mut self, view: &str) {
        let shapes = self.still();
        let open = self.layers();
        assert!(!open.is_empty(), "{:?} / {view}: nothing opened", self.choice);
        self.check(view, &shapes);
        for (l, _) in open {
            self.hover(view, l, 0);
        }
        self.e.run(vec![Event::PointerGone]);
    }

    fn hover(&mut self, view: &str, layer: LayerId, depth: usize) {
        let shapes = self.still();
        let names = texts(&shapes);
        let Some(rect) = self.layers().iter().find(|(l, _)| *l == layer).map(|(_, r)| *r) else { return };
        // Everything the pointer can do something with; a plain text does nothing.
        let at: Vec<(String, Pos2)> = self.e.ctx.viewport(|v| {
            let w = &v.prev_pass.widgets;
            let mut at: Vec<(String, Pos2)> = Vec::new();
            for x in w.get_layer(layer) {
                let info = w.info(x.id);
                let name = info.and_then(|i| i.label.clone()).unwrap_or_default();
                let plain = info.is_some_and(|i| i.role == egui::Role::Label) && name.chars().count() > 2;
                let c = x.interact_rect.center();
                if !plain && x.interact_rect.height() < 60.0 && rect.contains(c) && !at.iter().any(|(_, p)| p.distance(c) < 4.0) {
                    let seen = names.iter().rev().find(|(_, r)| x.interact_rect.contains(r.center()));
                    at.push((seen.map(|(t, _)| t.clone()).unwrap_or(name), c));
                }
            }
            at
        });
        for (text, p) in at {
            if self.e.ctx.layer_id_at(p) != Some(layer) {
                continue;
            }
            if text.chars().count() > 2 && !self.been.insert((layer, text.clone())) {
                continue;
            }
            let before: Vec<LayerId> = self.layers().iter().map(|(l, _)| *l).collect();
            self.items += 1;
            self.e.run(vec![Event::PointerMoved(p)]);
            let shapes = self.e.run(Vec::new());
            let what = format!("{view}, on “{}”", text.trim().chars().take(30).collect::<String>());
            self.check(&what, &shapes);
            let new: Vec<LayerId> = self.layers().iter().map(|(l, _)| *l).filter(|l| l.order == Order::Foreground && !before.contains(l)).collect();
            for l in new {
                assert!(depth < 4);
                self.hover(&what, l, depth + 1);
            }
        }
    }

    fn close(&mut self) {
        self.been.clear();
        egui::Popup::close_all(&self.e.ctx);
        self.e.app.dialog = Dialog::None;
        for r in self.e.refs {
            if let Some(p) = self.e.app.pane_mut(r) {
                p.tree_open = None;
            }
        }
        self.e.run(vec![Event::PointerGone]);
        self.still();
        assert!(self.layers().is_empty(), "{:?}: something stays open: {:?}", self.choice, self.layers());
    }

    fn press(&mut self, at: Pos2, button: PointerButton) {
        self.e.run(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.e.run(vec![Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() }]);
        }
        self.still();
    }

    /// The place of a text painted now (the last one painted with it).
    fn place(&mut self, label: &str) -> Pos2 {
        let shapes = self.still();
        let all = texts(&shapes);
        let r = all.iter().rev().find(|(t, _)| t.trim() == label);
        r.unwrap_or_else(|| panic!("{:?}: no “{label}”: {:?}", self.choice, all.iter().map(|t| &t.0).collect::<Vec<_>>())).1.center()
    }

    /// Open the list or the menu with the text `label`, check it and close it.
    fn list(&mut self, view: &str, label: &str) {
        let at = self.place(label);
        let before = self.layers().len();
        self.press(at, PointerButton::Primary);
        assert!(self.layers().len() > before, "{:?} / {view}: the list “{label}” did not open", self.choice);
        self.sweep(view);
        egui::Popup::close_all(&self.e.ctx);
        self.still();
    }

    fn context(&mut self, view: &str, at: Pos2) {
        self.press(at, PointerButton::Secondary);
        self.sweep(view);
        self.close();
    }

    fn dialog(&mut self, view: &str) {
        self.e.wait(|a| !matches!(a.dialog, Dialog::None));
        assert!(!matches!(self.e.app.dialog, Dialog::None), "{:?}: no dialog “{view}”: {:?}", self.choice, self.e.app.last_error);
        self.sweep(view);
    }

    fn done(self) {
        println!("{:?}: the pointer went over {} items", self.choice, self.items);
        let all: Vec<String> = self.found.into_iter().collect();
        if let Some(dir) = std::env::var_os("ROLIDSCP_POPUP_REPORT") {
            let name = std::thread::current().name().unwrap_or("x").replace("::", "-");
            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.txt")), all.join("\n")).unwrap();
        }
        assert!(all.is_empty(), "text that cannot be read ({}):\n{}", all.len(), all.join("\n"));
    }
}

fn mounts() -> Option<Vec<MountRow>> {
    Some(vec![
        MountRow { point: "/".into(), fstype: "ext4".into(), total: Some(500 << 30) },
        MountRow { point: "/media/usb".into(), fstype: "vfat".into(), total: None },
    ])
}

/// The menu bar, the context menus, the tree of the path, the favorites.
fn menus(choice: ColorScheme) {
    let mut s = Sweep::new(choice);
    for m in ["File", "Settings", "View", "Tools", "Help"] {
        s.list(&format!("menu {m}"), m);
        s.close();
    }
    let at = s.place("notes.txt");
    s.context("menu of a file", at);
    let at = s.place("backup.tar.gz");
    s.context("menu of an archive", at);
    let at = s.place("[Documents]");
    s.context("menu of a folder", at);
    let at = s.place("Home");
    s.context("menu of a tab", at);
    // The empty space under the files.
    let at = s.place("main.rs") + egui::vec2(0.0, 330.0);
    s.context("menu of the empty space", at);
    for bar in [true, false] {
        s.e.app.settings.hide_nav_bar = !bar;
        for side in 0..2 {
            let r = s.e.refs[side];
            s.e.app.pane_mut(r).unwrap().open_tree(&mut Vec::new());
            s.e.app.pane_mut(r).unwrap().mounts = mounts();
            // The keyboard goes through the rows: each is the chosen one once.
            let rows = r_rows(&s, r);
            for _ in 0..rows {
                s.sweep(&format!("tree of the path, bar {bar}, panel {side}"));
                s.e.run(vec![key(egui::Key::ArrowUp)]);
            }
            s.close();
        }
    }
    s.e.app.settings.hide_nav_bar = false;
    // The ★ of the bar (its button has no text: right of the refresh button).
    let star = star_button(&mut s);
    s.press(star, PointerButton::Primary);
    s.sweep("favorite and recent folders");
    s.close();
    // The red tooltip of a name that cannot be used.
    let r = s.e.refs[0];
    s.e.app.active_side = 0;
    s.e.app.pane_command(r, PaneCmd::Rename);
    s.still();
    s.e.run(vec![Event::Text("a/b".into())]);
    s.e.run(vec![key(egui::Key::Enter)]);
    s.sweep("a new name with an error");
    s.done();
}

fn r_rows(s: &Sweep, r: PaneRef) -> usize {
    s.e.app.pane(r).unwrap().tree().len() + 2
}

fn key(key: egui::Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }
}

/// The ★ button of the bar above the left panel (it has no text), found by its tooltip.
fn star_button(s: &mut Sweep) -> Pos2 {
    let row = s.place("Home").y + 28.0;
    for x in (100..690).step_by(12) {
        let at = egui::pos2(x as f32, row);
        s.e.run(vec![Event::PointerMoved(at)]);
        let shapes = s.still();
        if texts(&shapes).iter().any(|(t, _)| t.starts_with("Favorite and recent folders (")) {
            return at;
        }
    }
    panic!("no ★ button at {row}");
}

/// The settings window: every section, every list in it.
fn settings(choice: ColorScheme) {
    let mut s = Sweep::new(choice);
    for sec in Sec::ALL {
        s.e.app.open_settings_at(sec);
        s.sweep(&format!("settings: {}", sec.label()));
        let lists: &[&str] = match sec {
            Sec::Language => &["Automatic (from the system)"],
            Sec::Font => &["14"],
            Sec::Copying => &["unlimited", "Skip existing", "Overwrite"],
            Sec::Proxy => &["no proxy"],
            Sec::Passwords => &["1 minute after the last use"],
            _ => &[],
        };
        for l in lists {
            s.list(&format!("settings: {}, list “{l}”", sec.label()), l);
        }
        s.e.app.settings_win = None;
        s.close();
    }
    s.done();
}

/// Every dialog and the lists in them.
fn dialogs(choice: ColorScheme) {
    let mut s = Sweep::new(choice);
    let [left, right] = s.e.refs;
    let dir = s.e.dirs[0].path().to_string_lossy().into_owned();
    let to = s.e.dirs[1].path().to_string_lossy().into_owned();
    let local: Arc<dyn Vfs> = Arc::new(LocalFs);

    for (name, d) in [("help", Dialog::Help(false)), ("keys", Dialog::Help(true)), ("about", Dialog::About), ("Wayland", Dialog::WaylandDrag)] {
        s.e.app.dialog = d;
        s.dialog(name);
        s.close();
    }
    let commands = [
        ("new file", PaneCmd::NewFile),
        ("copy", PaneCmd::Copy),
        ("move", PaneCmd::Move),
        ("delete", PaneCmd::Delete),
        ("permissions", PaneCmd::Perms),
        ("open with", PaneCmd::OpenWithDialog),
        ("pack", PaneCmd::Pack),
        ("checksums", PaneCmd::Checksums),
        ("new folder", PaneCmd::NewFolder),
        ("disk", PaneCmd::DiskProps),
    ];
    for side in 0..2 {
        s.e.app.active_side = side;
        for (name, c) in &commands {
            s.e.app.pane_command(s.e.refs[side], c.clone());
            s.dialog(&format!("{name}, panel {side}"));
            s.close();
        }
    }
    s.e.app.active_side = 0;
    s.e.app.open_switcher();
    s.dialog("switcher");
    s.close();
    s.e.app.open_new_tab_menu(0);
    s.dialog("new tab");
    s.close();
    s.e.app.open_favorites();
    s.dialog("favorites");
    s.close();
    s.e.app.on_rename_typed(right, to.clone(), "notes.txt".into(), "b.txt".into());
    s.dialog("rename on a production server");
    s.close();
    s.e.app.on_rename_typed(left, dir.clone(), "notes.txt".into(), "main.rs".into());
    s.dialog("rename to a name that is there");
    s.close();
    let remote = s.e.app.pane(right).unwrap().remote.clone().unwrap();
    s.e.app.terminal_by_way(remote, "/srv".into(), 0);
    s.dialog("terminal on a production server");
    s.close();
    s.e.app.dialog = Dialog::DropWhere { paths: vec!["/srv/a.txt".into()] };
    s.dialog("dropped, where to");
    s.close();
    s.e.app.on_drop_ready(super::drop_ui::DropReady {
        at: right,
        dest: to.clone(),
        dest_label: "alex@prod.example.com:/srv".into(),
        dfs: local.clone(),
        plan: super::drop_ui::DropPlan {
            items: vec![super::drop_ui::DropItem { dir: dir.clone(), name: "notes.txt".into(), size: 2000 }],
            files: 1,
            bytes: 2000,
            problems: vec![Failure { path: "/srv/locked".into(), error: rolid_core::vfs::raw_text("denied") }],
        },
        conflicts: vec!["notes.txt".into()],
        production: true,
        remote: true,
    });
    s.dialog("dropped files");
    s.close();
    s.e.app.ask_dir_password("Open".into(), "backup.zip".into(), true, Box::new(|_, _| {}));
    s.dialog("password of an archive");
    s.close();

    s.e.app.on_perms_planned(super::ctx_ui::PermsPlanned {
        id: 0,
        at: right,
        fs: local.clone(),
        title: "Permissions".into(),
        production: true,
        result: Ok(rolid_core::perms::Plan {
            steps: vec![rolid_core::perms::Step { path: "/srv/a".into(), is_dir: false, old: 0o644, new: 0o600 }],
            files: 1,
            dirs: 0,
            failures: vec![Failure { path: "/srv/b".into(), error: rolid_core::vfs::raw_text("denied") }],
        }),
    });
    s.dialog("change permissions");
    s.close();
    let line = |name: &str, bad: bool| (name.to_string(), bad.then(|| ("x.txt".to_string(), rolid_core::vfs::raw_text("damaged"))).into_iter().collect(), None);
    s.e.app.dialog = Dialog::Archive(Box::new(super::archive_ui::ArchiveDialog::TestResult(super::unpack_ui::TestResult {
        lines: vec![line("good.zip", false), line("bad.zip", true)],
    })));
    s.dialog("result of testing archives");
    s.close();
    s.e.app.space_short.push(super::space_check::Checked {
        pending: super::space_check::Pending {
            spec: Box::new(super::CopySpec {
                sfs: local.clone(),
                dfs: local.clone(),
                dpath: to.clone(),
                items: Vec::new(),
                conflict: Conflict::Skip,
                title: "Copy".into(),
                refresh: Vec::new(),
                links: Vec::new(),
                auto_retry: false,
                state: None,
                keep_going: false,
                pre_failed: Vec::new(),
                then: None,
                temp: None,
                moving: false,
                verify: false,
                target_name: None,
            }),
            clear_marks: None,
        },
        need: 9 << 30,
        complete: false,
        space: Some(Space { avail: 1 << 30, free: 2 << 30, total: 100 << 30 }),
        title: "Copy".into(),
    });
    s.e.app.show_space_short();
    s.dialog("not enough space");
    s.close();
    if let Some(p) = s.e.app.pane_mut(left) {
        p.marked.clear();
        p.select_name("backup.tar.gz");
    }
    s.e.app.pane_command(left, PaneCmd::Unpack);
    s.dialog("extract");
    s.close();
    s.e.app.edits.prompts.push(super::edit_ui::EditPrompt::LocalExec {
        path: "/srv/install.sh".into(),
        name: "install.sh".into(),
        reason: "script",
        executable: true,
    });
    s.sweep("run a local script");
    s.e.app.edits.prompts.clear();
    s.close();
    for (name, p) in [
        ("a binary file", super::edit_ui::EditPrompt::BinaryLocal { path: "/srv/a.bin".into(), name: "a.bin".into() }),
        ("a binary file of a server", super::edit_ui::EditPrompt::BinaryRemote { id: 0 }),
        ("a file that could run something", super::edit_ui::EditPrompt::Risky { id: 0, reason: "script" }),
        ("upload a changed file", super::edit_ui::EditPrompt::OfferUpload { id: 0 }),
        ("upload to a production server", super::edit_ui::EditPrompt::Production { id: 0 }),
    ] {
        s.e.app.edits.prompts.push(p);
        s.sweep(name);
        s.e.app.edits.prompts.clear();
        s.close();
    }
    s.e.app.edits.show_list = true;
    s.sweep("edited files");
    s.e.app.edits.show_list = false;
    s.close();
    let vault: [(&str, Open); 3] = [("create", |a| a.ask_create()), ("change", |a| a.ask_change()), ("reset", |a| a.ask_reset())];
    for (name, open) in vault {
        open(&mut s.e.app);
        s.sweep(&format!("master password: {name}"));
        s.e.app.vault.dialog = None;
        s.close();
    }
    let question = rolid_ssh::auth::KbdRequest {
        label: "alex@example.com".into(),
        name: "Two steps".into(),
        instructions: "Enter the code from your phone.".into(),
        prompts: vec![("Password:".into(), false), ("Code:".into(), true)],
        retry: true,
    };
    s.e.app.auth_prompts.push(super::session::AuthPromptForm::sample(right, question));
    s.sweep("a question of the server at login");
    s.e.app.auth_prompts.clear();
    s.close();
    s.e.app.drop.reports.push(super::drop_ui::Report {
        id: 7,
        title: "Copy".into(),
        failures: vec![Failure { path: "/srv/locked".into(), error: rolid_core::vfs::raw_text("denied") }],
    });
    s.e.app.drop.show_report = Some(7);
    s.sweep("transfer error summary");
    s.e.app.drop.show_report = None;
    s.e.app.drop.reports.clear();
    s.close();
    let archive = |d| Dialog::Archive(Box::new(d));
    for (name, d) in [
        ("large download for a drag out", Dialog::DragOutLarge(Box::new(super::drag_out_ui::LargeAsk::sample()))),
        ("open an archive of a server", archive(super::archive_ui::ArchiveDialog::RemoteOpen(super::archdir_ui::RemoteOpen::sample(right)))),
        ("password for testing an archive", archive(super::archive_ui::ArchiveDialog::TestPassword(super::unpack_ui::TestPassword::sample()))),
        ("checksums under way", Dialog::Checksum(Box::new(super::checksum_ui::SumDialog::sample(left, false)))),
        ("checksums done", Dialog::Checksum(Box::new(super::checksum_ui::SumDialog::sample(left, true)))),
    ] {
        s.e.app.dialog = d;
        s.dialog(name);
        s.close();
    }
    // The note about an unfinished transfer, with Resume and without it.
    for c in [Conflict::Resume, Conflict::Overwrite] {
        s.e.app.pane_command(left, PaneCmd::Copy);
        super::resume_ui::Look::answered(&mut s.e);
        super::resume_ui::Look::find(&mut s.e.app.resume_look, "/srv/film.mkv");
        if let Dialog::Copy { conflict, .. } = &mut s.e.app.dialog {
            *conflict = Some(c);
        }
        s.dialog(&format!("copy with an unfinished transfer, {c:?}"));
        let shapes = s.still();
        assert!(texts(&shapes).iter().any(|(t, _)| t.contains("was not finished last time")), "no note");
        s.close();
    }
    s.e.app.pane_command(left, PaneCmd::Copy);
    s.e.app.open_folder_pick(left, dir.clone());
    s.e.wait(|a| a.folder_pick.as_ref().is_some_and(|f| f.dirs.is_some()));
    s.sweep("choose a folder");
    s.e.app.folder_pick = None;
    s.close();

    s.e.app.settings.mark_masks = vec!["*.jpg".into(), "*.png".into()];
    s.e.app.ask_mark_group(true);
    s.dialog("select group");
    s.list("select group, list", "Recent");
    s.close();
    s.e.app.search_history = vec![rolid_search::Query { name: "*.txt".into(), root: "/srv".into(), ..Default::default() }];
    s.e.app.open_search_dialog();
    s.dialog("search");
    s.list("search, history", "choose an earlier search…");
    s.close();
    s.e.app.places.targets = ["/srv/a", "/srv/b"].map(|p| Location::Local { path: p.into() }).to_vec();
    s.e.app.pane_mut(right).unwrap().remote = None;
    s.e.app.pane_command(left, PaneCmd::Copy);
    s.dialog("copy with earlier targets");
    s.list("copy, earlier targets", "⏷");
    s.close();

    s.e.app.open_connect();
    s.dialog("connect");
    s.list("connect, jump host", "directly");
    if let Dialog::Connect(f) = &mut s.e.app.dialog {
        f.selected = Some("a".into());
        f.error = Some("Connection refused".into());
        f.ways = [Route::Jump(None), Route::Proxy(Default::default()), Route::Command("nc %h %p".into())]
            .into_iter()
            .map(|route| WayEdit { host: "10.0.0.1".into(), port: "22".into(), route, two_routes: false })
            .collect();
    }
    s.sweep("connect with other ways");
    s.list("way, route", "through a jump host");
    s.list("way, jump host", "choose…");
    s.list("way, proxy kind", "SOCKS5");
    s.close();
    no_dialog_is_left_out();
    s.done();
}

/// The viewer: its menus over text and over an image.
fn viewer(choice: ColorScheme) {
    let mut s = Sweep::new(choice);
    let r = s.e.refs[0];
    for (name, menus) in [("notes.txt", &["File", "View", "Encoding", "Highlighting"][..]), ("beach.jpg", &["File", "View"][..])] {
        if let Some(p) = s.e.app.pane_mut(r) {
            p.marked.clear();
            p.select_name(name);
        }
        s.e.app.open_viewer(r);
        s.sweep(&format!("viewer of {name}"));
        for m in menus {
            // The names of the main menu are painted before the viewer.
            s.list(&format!("viewer of {name}, menu {m}"), m);
        }
        s.e.app.viewers.list.clear();
        s.close();
    }
    s.done();
}

macro_rules! in_every_scheme {
    ($($f:ident: $light:ident $dark:ident $far:ident;)*) => { $(
        #[test] fn $light() { $f(ColorScheme::Light) }
        #[test] fn $dark() { $f(ColorScheme::Dark) }
        #[test] fn $far() { $f(ColorScheme::Far) }
    )* };
}
in_every_scheme! {
    menus: menus_light menus_dark menus_far;
    settings: settings_light settings_dark settings_far;
    dialogs: dialogs_light dialogs_dark dialogs_far;
    viewer: viewer_light viewer_dark viewer_far;
}

/// Every dialog window of the code was drawn by [`dialogs`]: a new one has to
/// be opened there too. (Up to 0.9.5 six of them were not.)
fn no_dialog_is_left_out() {
    let code = source();
    let named: BTreeSet<&str> = code
        .iter()
        .flat_map(|text| text.split("dialog::window(").skip(1))
        .map(|part| part.trim_start_matches(|c: char| c == '(' || c == '"' || c.is_whitespace()).split('"').next().unwrap())
        .collect();
    assert!(named.len() > 30, "{named:?}");
    let drawn = crate::dialog::DRAWN.with_borrow(|d| d.clone());
    let left: Vec<_> = named.iter().filter(|n| !drawn.iter().any(|d| d.contains(&format!("\"{n}\"")))).collect();
    assert!(left.is_empty(), "dialogs that no test opens: {left:?}");
}

/// The code of the program without its comments and this file.
fn source() -> Vec<String> {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if !p.ends_with("popup_tests.rs") {
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                out.push(text.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n"));
            }
        }
    }
    let mut out = Vec::new();
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

/// The names of the drop-down lists in the code are those of [`LISTS`].
#[test]
fn no_list_is_left_out() {
    let mut found = BTreeSet::new();
    for text in source() {
        for part in text.split("ComboBox::from_id_salt(").skip(1) {
            let name = part.trim_start_matches(['(', '"']);
            found.insert(name.split(['"', ')', ',']).next().unwrap().to_string());
        }
    }
    assert_eq!(found, LISTS.iter().map(|s| s.to_string()).collect());
}

/// The rows of the tree in FAR: black on grey, the chosen one black on cyan.
#[test]
fn the_tree_of_the_path_in_far() {
    let mut s = Sweep::new(ColorScheme::Far);
    let r = s.e.refs[0];
    s.e.app.pane_mut(r).unwrap().open_tree(&mut Vec::new());
    s.e.app.pane_mut(r).unwrap().mounts = mounts();
    let shapes = s.still();
    let (_, rect) = s.layers()[0];
    let mut flat = Vec::new();
    for c in &shapes {
        flatten(&mut flat, c.clip_rect, &c.shape);
    }
    // From the surface of the list on: the panel is painted under it.
    let grey = Color32::from_rgb(0xC0, 0xC0, 0xC0);
    let from = flat.iter().position(|(_, x)| matches!(x, egui::Shape::Rect(x) if x.fill == grey && x.rect.center().distance(rect.center()) < 3.0));
    let flat = flat.split_off(from.expect("a grey list"));
    let cyan = Color32::from_rgb(0x00, 0xAA, 0xAA);
    let chosen = flat.iter().find_map(|(_, x)| match x {
        egui::Shape::Rect(x) if x.fill == cyan && rect.contains_rect(x.rect) => Some(x.rect),
        _ => None,
    });
    let chosen = chosen.expect("the chosen row is cyan");
    let mut rows = 0;
    for (_, x) in &flat {
        let egui::Shape::Text(t) = x else { continue };
        let at = t.pos + t.galley.rect.center().to_vec2();
        if rect.contains(at) {
            let c = t.override_text_color.unwrap_or(t.galley.job.sections[0].format.color);
            let c = if c == Color32::PLACEHOLDER { t.fallback_color } else { c };
            if chosen.contains(at) {
                assert_eq!(c, Color32::BLACK, "{}", t.galley.text());
            } else {
                assert!(crate::look::contrast(c, grey) >= 4.5, "{}: {c:?}", t.galley.text());
            }
            rows += 1;
        }
    }
    assert!(rows > 6, "{rows}");
}

/// The tooltip of the drop-down (and of everything else under the pointer)
/// waits while a list is open, whatever layer the list belongs to.
#[test]
fn no_tooltip_over_an_open_list() {
    let hint = "Folders on the path and disks (Alt+↓)";
    let shown = |s: &mut Sweep, at: Pos2| {
        s.e.run(vec![Event::PointerMoved(at)]);
        let shapes = s.still();
        s.layers().iter().any(|(l, _)| l.order == Order::Tooltip) && texts(&shapes).iter().any(|(t, _)| t == hint)
    };
    let mut s = Sweep::new(ColorScheme::Light);
    let r = s.e.refs[0];
    let folder = s.e.dirs[0].path().file_name().unwrap().to_string_lossy().into_owned();
    let shapes = s.still();
    // The drop-down is the first place with the folder's name alone.
    let combo = texts(&shapes).iter().find(|(t, _)| *t == folder).expect("the drop-down").1.center();
    assert!(shown(&mut s, combo), "without a list the tooltip shows");
    s.e.app.pane_mut(r).unwrap().open_tree(&mut Vec::new());
    assert!(!shown(&mut s, combo), "over the tree of the path");
    s.close();
    // The tree of the other panel, and a menu.
    let other = s.e.refs[1];
    s.e.app.pane_mut(other).unwrap().open_tree(&mut Vec::new());
    assert!(!shown(&mut s, combo), "the tree of the other panel is open");
    s.close();
    let at = s.place("Help");
    s.press(at, PointerButton::Primary);
    assert!(!shown(&mut s, combo), "a menu is open");
    s.close();
    assert!(shown(&mut s, combo), "and again without a list");
    // A list in a dialog, the pointer on an ⓘ beside it.
    s.e.app.settings.mark_masks = vec!["*.jpg".into()];
    s.e.app.ask_mark_group(true);
    let recent = s.place("Recent");
    let info = s.place(crate::icons::INFO);
    let tooltip = |s: &mut Sweep| {
        s.e.run(vec![Event::PointerMoved(info)]);
        s.still();
        s.layers().iter().any(|(l, _)| l.order == Order::Tooltip)
    };
    assert!(tooltip(&mut s), "tooltip without a list");
    s.press(recent, PointerButton::Primary);
    assert!(!tooltip(&mut s), "a list in the dialog is open");
}

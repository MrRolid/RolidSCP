//! ADR 0017: Enter confirms no dialog that changes a production server. Each
//! dialog is opened the way the program opens it, on two panels marked as a
//! production server, and Enter is pressed in it: the dialog stays open and
//! nothing happens. (Local folders stand in for the server; the production
//! flag is what the dialogs look at.)

use std::sync::Arc;

use eframe::egui;
use rolid_core::{Entry, EntryKind};
use rolid_local::LocalFs;

use super::{App, Dialog, PaneRef};
use crate::pane::{Pane, RemoteInfo, Target};

struct Env {
    app: App,
    ctx: egui::Context,
    dirs: [tempfile::TempDir; 2],
    refs: [PaneRef; 2],
    _rt: tokio::runtime::Runtime,
}

fn entry(name: &str) -> Entry {
    Entry { name: name.into(), kind: EntryKind::File, link_to_dir: false, size: 1, modified: None, mode: Some(0o644) }
}

/// Two panels on a production server, each with one file.
fn env() -> Env {
    let rt = crate::runtime();
    let ctx = egui::Context::default();
    let mut app = App::blank(&ctx, rt.handle().clone());
    // Nothing is started for real if a dialog lets Enter through.
    app.settings.editor_command = Some("true".into());
    let dirs = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let mut refs = Vec::new();
    for (side, d) in dirs.iter().enumerate() {
        let name = format!("file{side}.txt");
        std::fs::write(d.path().join(&name), "x").unwrap();
        let mut p = Pane::new(Arc::new(LocalFs), d.path().to_string_lossy().into_owned());
        p.set_listing(d.path().to_string_lossy().into_owned(), vec![entry(&name)], Some(&name));
        p.remote = Some(RemoteInfo {
            target: rolid_config::RemoteTarget {
                profile: None,
                host: "prod.example.com".into(),
                port: 22,
                user: "alex".into(),
                key_path: None,
                jump: None,
                ssh_config: None,
                proxy_command: None,
                proxy: Default::default(),
                ways: Vec::new(),
            },
            name: Some("production".into()),
            production: true,
        });
        refs.push(app.push_tab(side, p, None, None));
    }
    app.active_side = 0;
    Env { app, ctx, dirs, refs: [refs[0], refs[1]], _rt: rt }
}

impl Env {
    fn target(&self, side: usize) -> Target {
        let name = format!("file{side}.txt");
        Target { dir: self.dirs[side].path().to_string_lossy().into_owned(), name: name.clone(), label: name, size: 1 }
    }

    fn frame(&mut self, enter: bool) {
        let events = if enter {
            vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]
        } else {
            Vec::new()
        };
        let app = &mut self.app;
        let mut o = self.ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| app.dialogs(ui.ctx()));
        o.textures_delta.clear();
    }

    /// The dialog that is open must still be open after Enter, and the
    /// folders must be as they were.
    fn enter_keeps(&mut self, what: &str, failed: &mut Vec<String>) {
        assert!(!matches!(self.app.dialog, Dialog::None), "{what}: no dialog opened ({:?})", self.app.last_error);
        let before = std::mem::discriminant(&self.app.dialog);
        let files = self.listing();
        self.frame(false);
        for _ in 0..3 {
            self.frame(true);
        }
        if matches!(self.app.dialog, Dialog::None) || std::mem::discriminant(&self.app.dialog) != before {
            failed.push(format!("{what}: Enter confirmed the dialog"));
        }
        self.app.handle_msgs();
        if self.listing() != files {
            failed.push(format!("{what}: Enter changed the folders"));
        }
        self.app.dialog = Dialog::None;
        // A listing read meanwhile may have moved the cursor: back to the file.
        for (side, r) in self.refs.into_iter().enumerate() {
            let (path, name) = (self.dirs[side].path().to_string_lossy().into_owned(), format!("file{side}.txt"));
            if let Some(p) = self.app.pane_mut(r) {
                p.marked.clear();
                p.set_listing(path, vec![entry(&name)], Some(&name));
            }
        }
    }

    fn listing(&self) -> Vec<Vec<String>> {
        self.dirs
            .iter()
            .map(|d| {
                let mut v: Vec<String> = std::fs::read_dir(d.path()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
                v.sort();
                v
            })
            .collect()
    }
}

#[test]
fn enter_confirms_no_dialog_that_changes_a_production_server() {
    let mut e = env();
    let mut failed = Vec::new();
    let [a, b] = e.refs;
    let dest = e.dirs[1].path().to_string_lossy().into_owned();

    e.app.open_copy(a, b, dest.clone(), vec![e.target(0)]);
    e.enter_keeps("copy", &mut failed);

    e.app.open_move(a, b, dest.clone(), vec![e.target(0)]);
    e.enter_keeps("move", &mut failed);

    e.app.ask_mkdir();
    if let Dialog::Mkdir { name, .. } = &mut e.app.dialog {
        *name = "new folder".into();
    }
    e.enter_keeps("new folder", &mut failed);

    e.app.ask_new_file();
    if let Dialog::NewFile(f) = &mut e.app.dialog {
        f.set_name("new.txt");
    }
    e.enter_keeps("new file", &mut failed);

    let dir = e.dirs[0].path().to_string_lossy().into_owned();
    e.app.on_rename_typed(a, dir, "file0.txt".into(), "renamed.txt".into());
    e.enter_keeps("rename", &mut failed);

    e.app.ask_delete_permanently();
    e.enter_keeps("delete", &mut failed);

    e.app.ask_perms(a);
    // The plan of the change is made in the background.
    let t = std::time::Instant::now();
    while !matches!(e.app.dialog, Dialog::PermsConfirm(_)) && t.elapsed() < std::time::Duration::from_secs(10) {
        if matches!(e.app.dialog, Dialog::Perms(_)) {
            e.app.plan_perms_for_test(0o600);
        }
        e.app.handle_msgs();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    e.enter_keeps("permissions", &mut failed);

    e.app.open_terminal();
    e.enter_keeps("terminal", &mut failed);

    e.app.ask_pack();
    e.enter_keeps("pack", &mut failed);
    assert!(failed.is_empty(), "on a production server:\n{}", failed.join("\n"));
}

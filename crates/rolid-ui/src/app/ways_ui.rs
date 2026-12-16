//! The other ways of a saved server in the server manager (0.9.3, ADR 0014,
//! 0025): each way has its own address and port and at most one of a jump
//! host, a proxy and a proxy command; the user, key and password are the
//! server's. The first way is the address and route above in the form.

use eframe::egui;
use rolid_config::{Profiles, ProxyChoice, ProxyConfig, ProxyKind, RouteProblem, Way};

use crate::dialog;
use crate::icons;

/// How a way goes.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Route {
    /// Directly, through the default proxy of Settings when there is one.
    #[default]
    Default,
    /// Directly, never through a proxy.
    NoProxy,
    /// Through a saved server (`None`: not chosen yet).
    Jump(Option<String>),
    /// Through its own SOCKS5 or HTTP proxy (without a login of its own).
    Proxy(ProxyConfig),
    /// Through a proxy command.
    Command(String),
}

/// One way as edited.
#[derive(Clone, Debug, PartialEq)]
pub struct WayEdit {
    pub host: String,
    pub port: String,
    pub route: Route,
    /// Loaded with more than one route (written by hand): shown, not saved
    /// until one is chosen.
    pub two_routes: bool,
}

impl Default for WayEdit {
    fn default() -> Self {
        WayEdit { host: String::new(), port: "22".into(), route: Route::Default, two_routes: false }
    }
}

impl WayEdit {
    pub fn from_way(w: &Way) -> WayEdit {
        let route = if let Some(j) = w.jump.clone().filter(|j| !j.is_empty()) {
            Route::Jump(Some(j))
        } else if let Some(c) = w.proxy_command.clone().filter(|c| !c.trim().is_empty()) {
            Route::Command(c)
        } else {
            match &w.proxy {
                ProxyChoice::Default => Route::Default,
                ProxyChoice::None => Route::NoProxy,
                ProxyChoice::Own(c) => Route::Proxy((**c).clone()),
            }
        };
        WayEdit {
            host: w.host.clone(),
            port: w.port.to_string(),
            route,
            two_routes: w.problem() == Some(rolid_config::WayProblem::TwoRoutes),
        }
    }

    /// The way to save; the error names way `n` (2 for the first of these).
    pub fn to_way(&self, n: usize) -> Result<Way, String> {
        if self.two_routes {
            return Err(tr!("Way {n} has more than one of a jump host, a proxy and a proxy command: choose one.", n = n));
        }
        let host = self.host.trim();
        if host.is_empty() {
            return Err(tr!("Way {n}: enter the address.", n = n));
        }
        let port = match self.port.trim().parse::<u16>() {
            Ok(p) if p > 0 => p,
            _ => return Err(tr!("Way {n}: the port must be a number from 1 to 65535.", n = n)),
        };
        let mut w = Way { host: host.to_owned(), port, ..Default::default() };
        match &self.route {
            Route::Default => {}
            Route::NoProxy => w.proxy = ProxyChoice::None,
            Route::Jump(Some(j)) => w.jump = Some(j.clone()),
            Route::Jump(None) => return Err(tr!("Way {n}: choose the jump host.", n = n)),
            Route::Command(c) if c.trim().is_empty() => return Err(tr!("Way {n}: enter the proxy command.", n = n)),
            Route::Command(c) => w.proxy_command = Some(c.trim().to_owned()),
            Route::Proxy(c) if c.host.trim().is_empty() || c.port == 0 => {
                return Err(tr!("Way {n}: enter the address and port of the proxy.", n = n))
            }
            Route::Proxy(c) => w.proxy = ProxyChoice::Own(Box::new(ProxyConfig { host: c.host.trim().to_owned(), ..c.clone() })),
        }
        Ok(w)
    }
}

/// The ways to save, in order.
pub fn to_ways(list: &[WayEdit]) -> Result<Vec<Way>, String> {
    list.iter().enumerate().map(|(i, w)| w.to_way(i + 2)).collect()
}

/// Why the ways of saved server `id` cannot be saved: a jump host is gone,
/// or the chain through the ways of the jump hosts loops or is too long.
pub fn chain_error(profiles: &Profiles, id: &str, ways: &[Way]) -> Option<String> {
    Some(match profiles.ways_problem(id, ways)? {
        RouteProblem::Missing => tr!("A jump host of the ways is no longer among the saved servers: choose another."),
        RouteProblem::Loop => tr!("A way goes through this server itself (through the ways of its jump hosts): choose another jump host."),
        RouteProblem::TooLong => tr!("A way goes through too many jump hosts one after another (at most {n}).", n = rolid_config::MAX_JUMPS),
    })
}

/// The way a connection to `target` goes (`way`: 0 the first), for the bar
/// above the panel and the tab's tooltip; `None` for a server with one way.
pub fn way_text(target: &rolid_config::RemoteTarget, way: usize) -> Option<String> {
    if target.ways.is_empty() {
        return None;
    }
    let t = if way == 0 { target } else { target.ways.get(way - 1)? };
    let address = if t.port == 22 { t.host.clone() } else { format!("{}:{}", t.host, t.port) };
    let route = if let Some(j) = &t.jump {
        tr!("{address} through {jump}", address = address, jump = j.host.as_str())
    } else if t.proxy_command.is_some() {
        tr!("{address} through a proxy command", address = address)
    } else if let ProxyChoice::Own(c) = &t.proxy {
        tr!("{address} through the proxy {proxy}", address = address, proxy = format!("{}:{}", c.host, c.port))
    } else {
        address
    };
    Some(tr!("way {n}/{count}: {route}", n = way + 1, count = target.ways.len() + 1, route = route))
}

pub fn move_up(list: &mut [WayEdit], i: usize) {
    if i > 0 && i < list.len() {
        list.swap(i - 1, i);
    }
}

pub fn move_down(list: &mut [WayEdit], i: usize) {
    if i + 1 < list.len() {
        list.swap(i, i + 1);
    }
}

/// The rows of the other ways (a cell of the form's grid).
pub fn rows(ui: &mut egui::Ui, list: &mut Vec<WayEdit>, own: &str, profiles: &Profiles) {
    ui.vertical(|ui| {
        let mut up = None;
        let mut down = None;
        let mut delete = None;
        let count = list.len();
        for (i, w) in list.iter_mut().enumerate() {
            ui.push_id(("way", i), |ui| {
                // First line: the number, the address, the port and how the way goes.
                ui.horizontal(|ui| {
                    ui.add_sized([18.0, 18.0], egui::Label::new(format!("{}.", i + 2)));
                    ui.add(egui::TextEdit::singleline(&mut w.host).hint_text(tr!("address")).desired_width(150.0));
                    ui.label(":");
                    ui.add(egui::TextEdit::singleline(&mut w.port).desired_width(40.0));
                    let names = [
                        (Route::Default, tr!("directly")),
                        (Route::NoProxy, tr!("directly, no proxy")),
                        (Route::Jump(None), tr!("through a jump host")),
                        (Route::Proxy(ProxyConfig { kind: ProxyKind::Socks5, port: 1080, ..Default::default() }), tr!("through a proxy")),
                        (Route::Command(String::new()), tr!("through a proxy command")),
                    ];
                    let kind = |r: &Route| std::mem::discriminant(r);
                    let current = names.iter().find(|(r, _)| kind(r) == kind(&w.route)).map(|(_, n)| n.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("way-route").width(170.0).selected_text(current).show_ui(ui, |ui| {
                        for (r, name) in &names {
                            if ui.selectable_label(kind(r) == kind(&w.route), name).clicked() && kind(r) != kind(&w.route) {
                                w.route = r.clone();
                                w.two_routes = false;
                            }
                        }
                    });
                    let color = ui.visuals().text_color();
                    let small = |g: &str| egui::Button::new(icons::icon(g, color, 14.0)).min_size(egui::vec2(24.0, 20.0));
                    if ui.add_enabled(i > 0, small(icons::CARET_UP)).on_hover_text(tr!("Try this way earlier")).clicked() {
                        up = Some(i);
                    }
                    if ui.add_enabled(i + 1 < count, small(icons::CARET_DOWN)).on_hover_text(tr!("Try this way later")).clicked() {
                        down = Some(i);
                    }
                    if ui.add(small(icons::X)).on_hover_text(tr!("Delete this way")).clicked() {
                        delete = Some(i);
                    }
                });
                // Second line: what the route needs.
                let needs_line = matches!(w.route, Route::Jump(_) | Route::Command(_) | Route::Proxy(_)) || w.two_routes;
                if !needs_line {
                    return;
                }
                ui.horizontal(|ui| {
                    ui.add_space(26.0);
                    match &mut w.route {
                        Route::Jump(j) => {
                            let label = |p: &rolid_config::Profile| format!("{}  ({}@{}:{})", p.name, p.user, p.host, p.port);
                            let shown = match j.as_deref() {
                                None => tr!("choose…"),
                                Some(id) => profiles.get(id).map(label).unwrap_or_else(|| tr!("(deleted server)")),
                            };
                            egui::ComboBox::from_id_salt("way-jump").width(300.0).selected_text(shown).show_ui(ui, |ui| {
                                for p in profiles.list.iter().filter(|p| p.id != own) {
                                    let ok = profiles.route_problem(own, &p.id).is_none();
                                    let r = ui.add_enabled(ok, egui::Button::selectable(j.as_deref() == Some(p.id.as_str()), label(p)));
                                    if r.clicked() {
                                        *j = Some(p.id.clone());
                                    }
                                }
                            });
                        }
                        Route::Command(c) => {
                            ui.add(egui::TextEdit::singleline(c).hint_text(tr!("e.g. nc -X connect -x proxy:3128 %h %p")).desired_width(300.0));
                        }
                        Route::Proxy(c) => {
                            egui::ComboBox::from_id_salt("way-proxy-kind")
                                .width(80.0)
                                .selected_text(match c.kind {
                                    ProxyKind::Socks5 => "SOCKS5",
                                    ProxyKind::Http => "HTTP",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut c.kind, ProxyKind::Socks5, "SOCKS5");
                                    ui.selectable_value(&mut c.kind, ProxyKind::Http, "HTTP");
                                });
                            ui.add(egui::TextEdit::singleline(&mut c.host).hint_text(tr!("proxy address")).desired_width(150.0));
                            ui.label(":");
                            let mut port = if c.port == 0 { String::new() } else { c.port.to_string() };
                            if ui.add(egui::TextEdit::singleline(&mut port).desired_width(40.0)).changed() {
                                c.port = port.trim().parse().unwrap_or(0);
                            }
                        }
                        Route::Default | Route::NoProxy => {}
                    }
                    if w.two_routes {
                        dialog::warn(ui, tr!("This way has more than one of a jump host, a proxy and a proxy command: choose one."), false);
                    }
                });
                ui.add_space(2.0);
            });
        }
        if let Some(i) = up {
            move_up(list, i);
        }
        if let Some(i) = down {
            move_down(list, i);
        }
        if let Some(i) = delete {
            list.remove(i);
        }
        ui.horizontal(|ui| {
            if ui.button(tr!("Add a way")).clicked() {
                list.push(WayEdit::default());
            }
            dialog::help(
                ui,
                tr!(
                    "Other ways to the same server, for example its address in the local network first and a way through a jump host or a proxy from outside. The ways are tried in order: the address above first, then these; every way but the last gets 3 seconds, and only a way that cannot be connected moves to the next one. The user, key and password are the same on every way, and the server key is checked under the name of the first way on all of them: a different key on any way refuses the connection."
                ),
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rolid_config::Profile;

    fn proxy() -> ProxyConfig {
        ProxyConfig { kind: ProxyKind::Http, host: "proxy.example.net".into(), port: 3128, ..Default::default() }
    }

    #[test]
    fn every_kind_of_way_goes_there_and_back() {
        for w in [
            Way { host: "10.0.0.5".into(), port: 22, ..Default::default() },
            Way { host: "10.0.0.5".into(), port: 22, proxy: ProxyChoice::None, ..Default::default() },
            Way { host: "10.0.0.5".into(), port: 2222, jump: Some("b".into()), ..Default::default() },
            Way { host: "srv.example.com".into(), port: 443, proxy: ProxyChoice::Own(Box::new(proxy())), ..Default::default() },
            Way { host: "srv.example.com".into(), port: 22, proxy_command: Some("nc %h %p".into()), ..Default::default() },
        ] {
            let e = WayEdit::from_way(&w);
            assert!(!e.two_routes);
            assert_eq!(e.to_way(2), Ok(w.clone()), "{e:?}");
        }
    }

    #[test]
    fn a_way_with_a_jump_host_and_a_proxy_cannot_be_saved() {
        // Written so by hand (the window offers one route per way).
        let w = Way { host: "x".into(), port: 22, jump: Some("b".into()), proxy_command: Some("nc %h %p".into()), ..Default::default() };
        let e = WayEdit::from_way(&w);
        assert!(e.two_routes);
        assert!(e.to_way(3).unwrap_err().contains('3'));
        // Choosing one route again makes it a way.
        let fixed = WayEdit { route: Route::Jump(Some("b".into())), two_routes: false, ..e };
        assert_eq!(fixed.to_way(3).unwrap().jump.as_deref(), Some("b"));
    }

    #[test]
    fn a_way_without_what_it_needs_is_refused_with_its_number() {
        let bad = [
            WayEdit { host: " ".into(), ..Default::default() },
            WayEdit { host: "x".into(), port: "0".into(), ..Default::default() },
            WayEdit { host: "x".into(), port: "port".into(), ..Default::default() },
            WayEdit { host: "x".into(), route: Route::Jump(None), ..Default::default() },
            WayEdit { host: "x".into(), route: Route::Command("  ".into()), ..Default::default() },
            WayEdit { host: "x".into(), route: Route::Proxy(ProxyConfig { host: "".into(), ..proxy() }), ..Default::default() },
        ];
        for b in bad {
            let list = [WayEdit { host: "ok".into(), ..Default::default() }, b.clone()];
            let e = to_ways(&list).unwrap_err();
            assert!(e.contains('3'), "{b:?}: {e}");
        }
        // Spaces around the address are not part of it.
        assert_eq!(WayEdit { host: " 10.0.0.5 ".into(), ..Default::default() }.to_way(2).unwrap().host, "10.0.0.5");
    }

    #[test]
    fn ways_are_added_ordered_and_deleted() {
        let w = |h: &str| WayEdit { host: h.into(), ..Default::default() };
        let mut list = vec![w("a"), w("b"), w("c")];
        move_up(&mut list, 2);
        assert_eq!(list.iter().map(|x| x.host.as_str()).collect::<Vec<_>>(), ["a", "c", "b"]);
        move_up(&mut list, 0);
        move_down(&mut list, 2);
        assert_eq!(list.iter().map(|x| x.host.as_str()).collect::<Vec<_>>(), ["a", "c", "b"]);
        move_down(&mut list, 0);
        assert_eq!(list.iter().map(|x| x.host.as_str()).collect::<Vec<_>>(), ["c", "a", "b"]);
        list.remove(1);
        list.push(w("d"));
        assert_eq!(to_ways(&list).unwrap().iter().map(|x| x.host.as_str()).collect::<Vec<_>>(), ["c", "b", "d"]);
    }

    #[test]
    fn the_way_in_use_is_said() {
        use rolid_config::RemoteTarget;
        let base = RemoteTarget { profile: Some("s".into()), host: "10.0.0.5".into(), port: 22, user: "alex".into(), key_path: None, jump: None, ssh_config: None, proxy_command: None, proxy: Default::default(), ways: Vec::new() };
        assert_eq!(way_text(&base, 0), None, "one way: nothing to say");
        let jump = RemoteTarget { host: "jump.example.com".into(), ..base.clone() };
        let t = RemoteTarget {
            ways: vec![
                RemoteTarget { jump: Some(Box::new(jump)), ..base.clone() },
                RemoteTarget { host: "srv.example.com".into(), port: 443, proxy_command: Some("nc %h %p".into()), ..base.clone() },
            ],
            ..base.clone()
        };
        let first = way_text(&t, 0).unwrap();
        assert!(first.contains("1/3") && first.contains("10.0.0.5"), "{first}");
        let second = way_text(&t, 1).unwrap();
        assert!(second.contains("2/3") && second.contains("jump.example.com"), "{second}");
        let third = way_text(&t, 2).unwrap();
        assert!(third.contains("3/3") && third.contains("srv.example.com:443"), "{third}");
    }

    #[test]
    fn a_chain_through_jump_hosts_that_loops_is_said() {
        let mut ps = Profiles::default();
        ps.upsert(Profile { id: "s".into(), name: "s".into(), host: "s".into(), port: 22, ..Default::default() });
        ps.upsert(Profile { id: "b".into(), name: "b".into(), host: "b".into(), port: 22, jump: Some("s".into()), ..Default::default() });
        let through_b = [Way { host: "x".into(), port: 22, jump: Some("b".into()), ..Default::default() }];
        assert!(chain_error(&ps, "s", &through_b).is_some());
        let gone = [Way { host: "x".into(), port: 22, jump: Some("gone".into()), ..Default::default() }];
        assert!(chain_error(&ps, "s", &gone).is_some());
        assert_eq!(chain_error(&ps, "s", &[Way { host: "x".into(), port: 22, ..Default::default() }]), None);
    }
}

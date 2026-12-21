//! The F1 help: `help/<lang>.md` built into the program (English when the
//! language has none), drawn by a small Markdown subset: `#`/`##` headings,
//! paragraphs, `- ` lists, `**bold**` and `` `code` ``. A heading can end
//! with a name in a comment (`## Title <!-- name -->`, hidden on GitHub too):
//! [`section`] takes that part out for a window of its own.

use eframe::egui::{self, text::LayoutJob, TextFormat, TextStyle};

/// The help pages built in, by language code.
const PAGES: &[(&str, &str)] = &[
    ("en", include_str!("../../../help/en.md")),
    ("cs", include_str!("../../../help/cs.md")),
    ("de", include_str!("../../../help/de.md")),
    ("fr", include_str!("../../../help/fr.md")),
    ("pl", include_str!("../../../help/pl.md")),
    ("es", include_str!("../../../help/es.md")),
    ("nb", include_str!("../../../help/nb.md")),
    ("da", include_str!("../../../help/da.md")),
];

/// The name of the help section about dragging on Wayland.
pub const WAYLAND: &str = "wayland";

/// The help text for `lang` (English when there is none).
pub fn text(lang: &str) -> &'static str {
    PAGES.iter().find(|(l, _)| *l == lang).or_else(|| PAGES.iter().find(|(l, _)| *l == "en")).map(|(_, t)| *t).unwrap_or("")
}

/// A piece of the page.
#[derive(Debug, PartialEq)]
pub enum Block {
    Title(String),
    Heading(String),
    Para(String),
    Item(String),
}

/// Split Markdown into blocks; lines continuing a paragraph or a list item
/// are joined with a space.
pub fn parse(md: &str) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mut open = false; // the last block takes continuation lines
    for line in md.lines() {
        let l = line.trim();
        if l.is_empty() {
            open = false;
        } else if let Some(h) = l.strip_prefix("## ") {
            out.push(Block::Heading(without_name(h).to_string()));
            open = false;
        } else if let Some(h) = l.strip_prefix("# ") {
            out.push(Block::Title(h.trim().to_string()));
            open = false;
        } else if let Some(i) = l.strip_prefix("- ") {
            out.push(Block::Item(i.trim().to_string()));
            open = true;
        } else if open {
            if let Some(Block::Para(s) | Block::Item(s)) = out.last_mut() {
                s.push(' ');
                s.push_str(l);
            }
        } else {
            out.push(Block::Para(l.to_string()));
            open = true;
        }
    }
    out
}

/// A heading without its name comment.
fn without_name(h: &str) -> &str {
    h.split_once("<!--").map_or(h, |(t, _)| t).trim()
}

/// The part of the page under the heading named `name` (`<!-- name -->`),
/// with that heading, up to the next one.
pub fn section(md: &str, name: &str) -> Option<String> {
    let mark = format!("<!-- {name} -->");
    let mut lines = md.lines().skip_while(|l| !(l.trim_start().starts_with("## ") && l.contains(&mark)));
    let head = lines.next()?;
    let mut out = vec![head];
    out.extend(lines.take_while(|l| !l.trim_start().starts_with("## ") && !l.trim_start().starts_with("# ")));
    Some(out.join("\n"))
}

/// Inline spans: (text, bold, code).
pub fn spans(s: &str) -> Vec<(String, bool, bool)> {
    let mut out = Vec::new();
    let (mut bold, mut code) = (false, false);
    let mut buf = String::new();
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if !code && rest.starts_with("**") {
            if !buf.is_empty() {
                out.push((std::mem::take(&mut buf), bold, code));
            }
            bold = !bold;
            rest = &rest[2..];
        } else if c == '`' {
            if !buf.is_empty() {
                out.push((std::mem::take(&mut buf), bold, code));
            }
            code = !code;
            rest = &rest[1..];
        } else {
            buf.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    if !buf.is_empty() {
        out.push((buf, bold, code));
    }
    out
}

fn job(ui: &egui::Ui, s: &str) -> LayoutJob {
    let body = TextStyle::Body.resolve(ui.style());
    let mono = TextStyle::Monospace.resolve(ui.style());
    let (normal, strong) = (ui.visuals().text_color(), ui.visuals().strong_text_color());
    let mut job = LayoutJob::default();
    for (t, bold, code) in spans(s) {
        let font_id = if code { mono.clone() } else { body.clone() };
        let color = if bold { strong } else { normal };
        let background = if code { ui.visuals().code_bg_color } else { egui::Color32::TRANSPARENT };
        job.append(&t, 0.0, TextFormat { font_id, color, background, ..Default::default() });
    }
    job
}

/// Draw the page (without its `#` title, which the window shows).
pub fn show(ui: &mut egui::Ui, md: &str) {
    for b in parse(md) {
        match b {
            Block::Title(_) => {}
            Block::Heading(h) => {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(h).strong().size(TextStyle::Body.resolve(ui.style()).size * 1.15));
                ui.add_space(2.0);
            }
            Block::Para(p) => {
                ui.add(egui::Label::new(job(ui, &p)).wrap());
                ui.add_space(4.0);
            }
            Block::Item(i) => {
                ui.horizontal_top(|ui| {
                    ui.label("•");
                    ui.add(egui::Label::new(job(ui, &i)).wrap());
                });
            }
        }
    }
}

/// The title of the page (its `#` line).
pub fn title(md: &str) -> Option<String> {
    parse(md).into_iter().find_map(|b| match b {
        Block::Title(t) => Some(t),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_subset() {
        let md = "# Title\n\nSome text\ngoes on.\n\n## Part\n\n- one\n  more\n- two\n";
        assert_eq!(
            parse(md),
            vec![
                Block::Title("Title".into()),
                Block::Para("Some text goes on.".into()),
                Block::Heading("Part".into()),
                Block::Item("one more".into()),
                Block::Item("two".into()),
            ]
        );
        assert_eq!(
            spans("a **b** `c*` d"),
            vec![("a ".into(), false, false), ("b".into(), true, false), (" ".into(), false, false), ("c*".into(), false, true), (" d".into(), false, false)]
        );
    }

    #[test]
    fn a_named_section_is_taken_out_and_its_name_is_not_shown() {
        let md = "# T\n\n## One\n\na\n\n## Two <!-- two -->\n\n- b\n- c\n\n## Three\n\nd\n";
        assert_eq!(section(md, "two").as_deref(), Some("## Two <!-- two -->\n\n- b\n- c\n"));
        assert_eq!(parse(&section(md, "two").unwrap())[0], Block::Heading("Two".into()));
        assert!(parse(md).contains(&Block::Heading("Two".into())));
        assert_eq!(section(md, "four"), None);
    }

    /// Help → Drag and drop on Wayland shows this part of the help.
    #[test]
    fn every_language_explains_dragging_on_wayland() {
        for (code, _) in rolid_i18n::LANGUAGES {
            let (_, md) = PAGES.iter().find(|(l, _)| *l == code).unwrap();
            let s = section(md, WAYLAND).unwrap_or_else(|| panic!("help/{code}.md has no <!-- {WAYLAND} --> section"));
            assert!(s.contains("WAYLAND_DISPLAY= rolidscp"), "{code}: the command");
            assert!(s.contains("WAYLAND_DISPLAY= ./RolidSCP"), "{code}: the AppImage command");
            assert!(parse(&s).len() >= 5, "{code}");
        }
    }

    /// Every language explains the color schemes (ADR 0028).
    #[test]
    fn every_language_explains_the_color_schemes() {
        for (code, _) in rolid_i18n::LANGUAGES {
            let (_, md) = PAGES.iter().find(|(l, _)| *l == code).unwrap();
            let s = section(md, "schemes").unwrap_or_else(|| panic!("help/{code}.md has no <!-- schemes --> section"));
            assert!(s.contains("FAR"), "{code}: FAR");
            assert!(s.contains("#000080") || s.contains("MoDDO"), "{code}: what FAR looks like");
            assert!(parse(&s).len() >= 4, "{code}");
        }
    }

    /// Every language explains the holiday look (ADR 0029): the season, the
    /// switch and where the icon cannot change.
    #[test]
        fn every_language_explains_the_holiday_look() {
        for (code, _) in rolid_i18n::LANGUAGES {
            let (_, md) = PAGES.iter().find(|(l, _)| *l == code).unwrap();
            let s = section(md, "holiday").unwrap_or_else(|| panic!("help/{code}.md has no <!-- holiday --> section"));
            assert!(s.contains("20") && s.contains('6'), "{code}: the season");
            assert!(s.contains("Wayland"), "{code}: where the icon does not change");
            assert!(parse(&s).len() >= 3, "{code}");
        }
    }

    /// A label of the program in a menu path: context, English id, quoted short.
    type Label = (&'static str, &'static str, bool);

    /// The menus of the menu bar by their English names (context "menu").
    const MENUS: [&str; 5] = ["File", "Settings", "View", "Tools", "Help"];

    /// Text as it reads: no `**`, no backticks, one space between words.
    fn plain(s: &str) -> String {
        s.replace("**", "").replace('`', "").split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The messages of the program, English (context, id) with their
    /// translation in `lang` (the English text for English).
    fn catalog(lang: &str) -> std::collections::HashMap<(&'static str, &'static str), &'static str> {
        let cs = rolid_i18n::EMBEDDED.iter().find(|e| e.lang == "cs").expect("cs.po is built in");
        let tr = rolid_i18n::EMBEDDED.iter().find(|e| e.lang == lang);
        cs.entries
            .iter()
            .map(|(ctx, id, _)| {
                let t = tr
                    .and_then(|e| e.entries.iter().find(|(c, i, _)| c == ctx && i == id))
                    .and_then(|(_, _, f)| f.first().copied())
                    .filter(|t| !t.is_empty())
                    .unwrap_or(id);
                ((*ctx, *id), t)
            })
            .collect()
    }

    /// A label as a text can quote it: whole, or `short` up to its first
    /// placeholder or explanation in brackets ("Bar above the panels" for
    /// "Bar above the panels (path tree, navigation)").
    fn quotable(s: &str, short: bool) -> Option<&str> {
        let cut = [s.find('{'), s.find(" (")].into_iter().flatten().min();
        match (short, cut) {
            (false, _) if s.contains('{') => None,
            (false, _) => Some(s.trim_end().trim_end_matches(':').trim_end()),
            (true, Some(i)) => Some(s[..i].trim_end().trim_end_matches(':').trim_end()),
            (true, None) => None,
        }
    }

    /// The menu paths of an English text: a menu of the menu bar followed by
    /// ` → ` and labels of the program, each the longest message of the
    /// program the text goes on with. A path whose first label is no message
    /// of the program is an error.
    fn menu_paths(text: &str, ids: &[(&'static str, &'static str)]) -> Result<Vec<Vec<Label>>, String> {
        const ARROW: &str = " → ";
        let mut out = Vec::new();
        for (at, _) in text.match_indices(ARROW) {
            let before = &text[..at];
            let Some(menu) = MENUS.iter().find(|m| {
                before.ends_with(**m) && before[..before.len() - m.len()].chars().next_back().is_none_or(|c| !c.is_alphanumeric())
            }) else {
                continue;
            };
            let mut path = vec![("menu", *menu, false)];
            let mut rest = &text[at + ARROW.len()..];
            loop {
                let best = ids
                    .iter()
                    .flat_map(|&(ctx, id)| [(ctx, id, false), (ctx, id, true)])
                    .filter(|&(_, id, short)| {
                        quotable(id, short).is_some_and(|q| {
                            q.chars().count() >= 3
                                && rest.starts_with(q)
                                && rest[q.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric())
                        })
                    })
                    .max_by_key(|&(ctx, id, short)| {
                        // A section of the settings window after Settings, else a label without context.
                        let rank = match ctx {
                            "settings" if *menu == "Settings" => 3,
                            "" => 2,
                            "menu" => 1,
                            _ => 0,
                        };
                        (quotable(id, short).map_or(0, str::len), rank, !short, std::cmp::Reverse(id.len()), id)
                    });
                let Some(label) = best else {
                    if path.len() == 1 {
                        return Err(format!("{menu} → {}", rest.chars().take(50).collect::<String>()));
                    }
                    break;
                };
                path.push(label);
                rest = &rest[quotable(label.1, label.2).map_or(0, str::len)..];
                if !rest.starts_with(ARROW) {
                    break;
                }
                rest = &rest[ARROW.len()..];
            }
            out.push(path);
        }
        Ok(out)
    }

    /// A path as `lang` writes it, from the translations of the program.
    fn written(path: &[Label], tr: &std::collections::HashMap<(&'static str, &'static str), &'static str>) -> String {
        path.iter()
            .map(|&(ctx, id, short)| {
                let t = tr.get(&(ctx, id)).copied().unwrap_or(id);
                quotable(t, short).unwrap_or(t).to_string()
            })
            .collect::<Vec<_>>()
            .join(" → ")
    }

    /// How many times a menu of the menu bar starts a path in `text`.
    fn menu_count(text: &str, menu: &str) -> usize {
        let pat = format!("{menu} → ");
        text.match_indices(&pat).filter(|(at, _)| text[..*at].chars().next_back().is_none_or(|c| !c.is_alphanumeric())).count()
    }

    /// The help and the texts of the program name the menus and their items
    /// as the menu bar of the program does, in every language: every path
    /// "Menu → Item" of the English help and of an English message is found
    /// in the help and in the translated message of each language with the
    /// translated names, and no language names a menu path more often or
    /// less often than English.
    #[test]
    fn the_help_and_the_messages_name_the_menus_as_the_program_does() {
        let en = catalog("en");
        let ids: Vec<_> = en.keys().copied().collect();
        let en_help = plain(text("en"));
        let help_paths = menu_paths(&en_help, &ids).unwrap_or_else(|e| panic!("help/en.md: “{e}” is no label of the program"));
        assert!(help_paths.len() >= 15, "help/en.md: {} menu paths found", help_paths.len());
        let mut msg_paths = Vec::new();
        for &(ctx, id) in &ids {
            let p = menu_paths(id, &ids).unwrap_or_else(|e| panic!("message “{id}”: “{e}” is no label of the program"));
            if !p.is_empty() {
                msg_paths.push(((ctx, id), p));
            }
        }
        assert!(msg_paths.len() >= 5, "{} messages with a menu path", msg_paths.len());
        let mut wrong = Vec::new();
        for (code, _) in rolid_i18n::LANGUAGES {
            let tr = catalog(code);
            let help = plain(text(code));
            for p in &help_paths {
                let w = written(p, &tr);
                if !help.contains(&w) {
                    wrong.push(format!("help/{code}.md lacks “{w}”"));
                }
            }
            for m in MENUS {
                let (e, t) = (menu_count(&en_help, m), menu_count(&help, tr[&("menu", m)]));
                if e != t {
                    wrong.push(format!("help/{code}.md: “{} → ” {t}×, English “{m} → ” {e}×", tr[&("menu", m)]));
                }
            }
            for (key, paths) in &msg_paths {
                let msg = tr[key];
                for p in paths {
                    let w = written(p, &tr);
                    if !msg.contains(&w) {
                        wrong.push(format!("{code}.po “{}”: lacks “{w}” in “{msg}”", key.1));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} places:\n{}", wrong.len(), wrong.join("\n"));
    }

    #[test]
    fn every_language_has_help_and_english_is_the_fallback() {
        for (code, _) in rolid_i18n::LANGUAGES {
            assert!(PAGES.iter().any(|(l, _)| *l == code), "no help/{code}.md");
            let t = text(code);
            assert!(title(t).is_some(), "{code}");
            assert!(parse(t).len() > 20, "{code}");
        }
        assert_eq!(text("xx"), text("en"));
    }
}

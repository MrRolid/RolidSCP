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
    #[ignore = "ADR 0029: tests first, not implemented yet"]
    fn every_language_explains_the_holiday_look() {
        for (code, _) in rolid_i18n::LANGUAGES {
            let (_, md) = PAGES.iter().find(|(l, _)| *l == code).unwrap();
            let s = section(md, "holiday").unwrap_or_else(|| panic!("help/{code}.md has no <!-- holiday --> section"));
            assert!(s.contains("20") && s.contains('6'), "{code}: the season");
            assert!(s.contains("Wayland"), "{code}: where the icon does not change");
            assert!(parse(&s).len() >= 3, "{code}");
        }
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

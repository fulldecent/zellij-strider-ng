//! The file list, the find field, and the key bar.
//!
//! The pane title carries the breadcrumb. This paint does not draw it again.

use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;
use zellij_tile::graphemes;

use crate::chrome::{Chrome, Ink};
use crate::model::{format_size, Bar, Files};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Bar(Bar),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub act: Act,
}

pub struct Frame {
    pub lines: Vec<String>,
    pub hits: Vec<Hit>,
}

pub fn paint(
    files: &Files,
    chrome: &Chrome,
    rows: usize,
    cols: usize,
    notice: Option<&str>,
    hovered: Option<Bar>,
) -> Frame {
    let mut lines = vec![String::new(); rows];
    let mut hits = Vec::new();
    if rows == 0 || cols == 0 {
        return Frame { lines, hits };
    }
    put(
        &mut lines,
        0,
        field(&fit_end(&visible(&files.find_line()), cols), cols, chrome),
    );
    put(
        &mut lines,
        1,
        field(&fit_end(&visible(&files.path_line()), cols), cols, chrome),
    );
    if rows > 2 {
        let blank = notice.unwrap_or("");
        put(
            &mut lines,
            2,
            field(&fit_end(&visible(blank), cols), cols, chrome),
        );
    }
    let shown = files.rows(rows);
    for (offset, row) in shown.iter().enumerate() {
        let y = 3 + offset;
        if y + 1 >= rows {
            break;
        }
        put(&mut lines, y, paint_row(row, cols, chrome));
    }
    if let Some(y) = rows.checked_sub(1) {
        let (line, bar_hits) = key_bar(&files.bars(), cols, chrome, hovered);
        put(&mut lines, y, line);
        hits.extend(bar_hits.into_iter().map(|(x0, x1, bar)| Hit {
            y,
            x0,
            x1,
            act: Act::Bar(bar),
        }));
    }
    Frame { lines, hits }
}

fn paint_row(row: &crate::model::Row, cols: usize, chrome: &Chrome) -> String {
    let (name, marks) = visible_marks(&row.name, &row.marks);
    let size = row.size.map(format_size).unwrap_or_default();
    let name_width = graphemes::display_width(&name);
    let size_width = graphemes::display_width(&size);
    let (name, size) = if size.is_empty() {
        (fit_end(&name, cols), String::new())
    } else if name_width + size_width + 1 < cols {
        (name.clone(), size)
    } else {
        (fit_end(&name, cols), String::new())
    };
    if row.selected {
        let gap =
            cols.saturating_sub(graphemes::display_width(&name) + graphemes::display_width(&size));
        let text = format!("{name}{}{size}", " ".repeat(gap));
        return paint_plain(&text, chrome.selected_fg, chrome.selected_bg, cols);
    }
    let name_color = if row.folder { chrome.alt } else { chrome.light };
    let mut out = String::new();
    out.push_str(&paint_marked(
        &name,
        &marks,
        name_color,
        chrome.ctrl,
        chrome.bar,
    ));
    let used = graphemes::display_width(&name);
    if !size.is_empty() {
        let gap = cols.saturating_sub(used + graphemes::display_width(&size));
        out.push_str(&paint_plain(
            &" ".repeat(gap),
            chrome.light,
            chrome.bar,
            gap,
        ));
        out.push_str(&paint_plain(
            &size,
            chrome.ctrl,
            chrome.bar,
            graphemes::display_width(&size),
        ));
    } else {
        let gap = cols.saturating_sub(used);
        out.push_str(&paint_plain("", chrome.light, chrome.bar, gap));
    }
    out
}

fn field(text: &str, cols: usize, chrome: &Chrome) -> String {
    paint_plain(text, chrome.light, chrome.bar, cols)
}

struct Piece {
    text: String,
    /// A key name. A label and its pads are not keys.
    key: bool,
    bar: Option<Bar>,
}

fn key_bar(
    bars: &[(Bar, &str, &str)],
    cols: usize,
    chrome: &Chrome,
    hovered: Option<Bar>,
) -> (String, Vec<(usize, usize, Bar)>) {
    let drawn = fit_bar(bars, cols);
    let pieces = pieces_of(&drawn);
    let grouped = hovered.is_some_and(|bar| labeled(&pieces, bar));
    let mut hits = Vec::new();
    let mut out = String::new();
    let mut x = 0usize;
    let mut index = 0usize;
    while index < pieces.len() {
        let start = index;
        if pieces[index].bar.is_none() {
            index += 1;
        }
        let bar = pieces.get(index).and_then(|piece| piece.bar);
        while index < pieces.len() && pieces[index].bar == bar {
            index += 1;
        }
        let run = &pieces[start..index];
        let run_width: usize = run
            .iter()
            .map(|piece| UnicodeWidthStr::width(piece.text.as_str()))
            .sum();
        if x + run_width > cols && x > 0 {
            break;
        }
        for piece in run {
            let width = UnicodeWidthStr::width(piece.text.as_str());
            if let Some(bar) = piece.bar {
                if let Some((_, end, last)) = hits.last_mut() {
                    if *last == bar && *end == x {
                        *end = x + width;
                    } else {
                        hits.push((x, x + width, bar));
                    }
                } else {
                    hits.push((x, x + width, bar));
                }
            }
            let hot = piece.bar.is_some() && piece.bar == hovered;
            let (fg, bg) = button_colors(piece.key, hot, grouped, chrome);
            out.push_str(&paint_plain(&piece.text, fg, bg, width));
            x += width;
        }
    }
    if x < cols {
        out.push_str(&paint_plain("", chrome.ctrl, chrome.bar, cols - x));
    }
    (out, hits)
}

fn pieces_of(drawn: &[(Bar, String, String)]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut previous_key_only = false;
    for (index, (bar, key, label)) in drawn.iter().enumerate() {
        if label.is_empty() {
            if previous_key_only {
                pieces.push(Piece {
                    text: "  ".to_owned(),
                    key: false,
                    bar: None,
                });
            } else if index > 0 {
                pieces.push(Piece {
                    text: " ".to_owned(),
                    key: false,
                    bar: None,
                });
            }
            pieces.push(Piece {
                text: key.clone(),
                key: true,
                bar: Some(*bar),
            });
            previous_key_only = true;
            continue;
        }
        if previous_key_only {
            pieces.push(Piece {
                text: " ".to_owned(),
                key: false,
                bar: None,
            });
            pieces.push(Piece {
                text: " ".to_owned(),
                key: false,
                bar: Some(*bar),
            });
        } else {
            pieces.push(Piece {
                text: " ".to_owned(),
                key: false,
                bar: Some(*bar),
            });
        }
        pieces.push(Piece {
            text: key.clone(),
            key: true,
            bar: Some(*bar),
        });
        pieces.push(Piece {
            text: format!(" {label} "),
            key: false,
            bar: Some(*bar),
        });
        previous_key_only = false;
    }
    pieces
}

fn labeled(pieces: &[Piece], bar: Bar) -> bool {
    pieces
        .iter()
        .any(|piece| piece.bar == Some(bar) && !piece.key && piece.text.chars().any(|ch| ch != ' '))
}

/// A labeled button on hover is one reversed click. A key with no label
/// is reversed while idle, and hover turns that glyph back to the bar.
fn button_colors(key: bool, hot: bool, grouped: bool, chrome: &Chrome) -> (Ink, Ink) {
    if hot && grouped {
        return (chrome.dark, chrome.light);
    }
    if key && hot {
        return (chrome.light, chrome.dark);
    }
    if key {
        (chrome.dark, chrome.light)
    } else {
        (chrome.light, chrome.bar)
    }
}

fn fit_bar(bars: &[(Bar, &str, &str)], cols: usize) -> Vec<(Bar, String, String)> {
    let full: Vec<(Bar, String, String)> = bars
        .iter()
        .map(|(bar, key, label)| (*bar, (*key).to_owned(), (*label).to_owned()))
        .collect();
    if bar_width(&full) <= cols {
        return full;
    }
    let short: Vec<(Bar, String, String)> = full
        .iter()
        .map(|(bar, key, label)| {
            let label = if label.chars().count() > 4 {
                String::new()
            } else {
                label.clone()
            };
            (*bar, key.clone(), label)
        })
        .collect();
    if bar_width(&short) <= cols {
        return short;
    }
    full.into_iter()
        .map(|(bar, key, _)| (bar, key, String::new()))
        .collect()
}

fn bar_width(bars: &[(Bar, String, String)]) -> usize {
    pieces_of(bars)
        .iter()
        .map(|piece| UnicodeWidthStr::width(piece.text.as_str()))
        .sum()
}

fn fit_end(text: &str, cols: usize) -> String {
    if graphemes::display_width(text) <= cols {
        return text.to_owned();
    }
    let budget = cols.saturating_sub(1);
    let clusters: Vec<_> = graphemes::clusters(text).collect();
    let mut kept = Vec::new();
    let mut width = 0usize;
    for (cluster, next) in clusters.into_iter().rev() {
        if width + next > budget {
            break;
        }
        kept.push(cluster);
        width += next;
    }
    let mut out = String::from('…');
    for cluster in kept.into_iter().rev() {
        out.push_str(cluster);
    }
    out
}

fn paint_marked(text: &str, marks: &[usize], fg: Ink, mark: Ink, bg: Ink) -> String {
    if marks.is_empty() {
        return paint_plain(text, fg, bg, graphemes::display_width(text));
    }
    let marked: std::collections::BTreeSet<usize> = marks.iter().copied().collect();
    let mut out = String::new();
    let mut byte = 0usize;
    for ch in text.chars() {
        let color = if marked.contains(&byte) { mark } else { fg };
        let width = UnicodeWidthChar::width(ch).unwrap_or(0);
        out.push_str(&paint_plain(&ch.to_string(), color, bg, width));
        byte += ch.len_utf8();
    }
    out
}

fn visible(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { '\u{fffd}' } else { ch })
        .collect()
}

fn visible_marks(text: &str, marks: &[usize]) -> (String, Vec<usize>) {
    let marked: std::collections::BTreeSet<usize> = marks.iter().copied().collect();
    let mut out = String::new();
    let mut shifted = Vec::new();
    let mut byte = 0usize;
    for ch in text.chars() {
        if marked.contains(&byte) {
            shifted.push(out.len());
        }
        out.push(if ch.is_control() { '\u{fffd}' } else { ch });
        byte += ch.len_utf8();
    }
    (out, shifted)
}

fn paint_plain(text: &str, fg: Ink, bg: Ink, cols: usize) -> String {
    let text = visible(text);
    let pad = cols.saturating_sub(graphemes::display_width(&text));
    format!(
        "\u{1b}[0m\u{1b}[{};{}m{text}{}\u{1b}[0m",
        fg.fg(),
        bg.bg(),
        " ".repeat(pad)
    )
}

fn put(lines: &mut [String], y: usize, text: String) {
    if let Some(line) = lines.get_mut(y) {
        *line = text;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use zellij_tile::prelude::FileMetadata;

    use crate::model::Files;
    use crate::platform::Platform;

    #[test]
    fn a_labeled_button_reverses_while_the_pointer_is_on_it() {
        let files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new());
        let idle = paint(&files, &Chrome::default(), 8, 80, None, None);
        let enter = idle
            .hits
            .iter()
            .find(|hit| hit.act == Act::Bar(Bar::Enter))
            .unwrap();
        let up = idle
            .hits
            .iter()
            .find(|hit| hit.act == Act::Bar(Bar::Up))
            .unwrap();
        let hot = paint(&files, &Chrome::default(), 8, 80, None, Some(Bar::Enter));
        let idle_bar = idle.lines.last().unwrap();
        let hot_bar = hot.lines.last().unwrap();
        assert!(idle_bar.starts_with("\u{1b}[0m\u{1b}[38;5;245;48;5;16m "));
        assert!(idle_bar.contains("\u{1b}[38;5;16;48;5;245m↑"));
        assert!(idle_bar.contains("\u{1b}[38;5;245;48;5;16m Open "));
        assert!(hot_bar.contains("\u{1b}[38;5;16;48;5;245m Open "));
        assert!(hot_bar.contains("\u{1b}[38;5;16;48;5;245mENTER"));
        assert!(hot_bar.contains("\u{1b}[38;5;245;48;5;16m Move "));
        assert_eq!(up.x0, 0);
        assert!(enter.x1 > enter.x0);
        assert!(enter.x1 - enter.x0 > "ENTER".len());
    }

    #[test]
    fn fit_end_keeps_grapheme_clusters_and_the_width_limit() {
        assert_eq!(fit_end("abcd", 4), "abcd");
        assert_eq!(graphemes::display_width(&fit_end("abcd", 4)), 4);

        let combining = "e\u{0301}clair";
        assert_eq!(fit_end(combining, 6), combining);
        assert_eq!(fit_end(combining, 4), "…air");
        assert_eq!(fit_end("xe\u{0301}", 2), "xe\u{0301}");

        let family = "👨‍👩‍👧‍👦ab";
        assert_eq!(fit_end(family, 5), family);
        assert_eq!(fit_end(family, 3), "…ab");

        let wide = fit_end("ab漢", 3);
        assert!(graphemes::display_width(&wide) <= 3);
        assert_ne!(wide, "ab漢");
    }

    #[test]
    fn a_key_without_a_label_inverts_on_hover() {
        let files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new());
        let idle = paint(&files, &Chrome::default(), 8, 24, None, None);
        let enter = idle
            .hits
            .iter()
            .find(|hit| hit.act == Act::Bar(Bar::Enter))
            .unwrap();
        let up = idle
            .hits
            .iter()
            .find(|hit| hit.act == Act::Bar(Bar::Up))
            .unwrap();
        let hot = paint(&files, &Chrome::default(), 8, 24, None, Some(Bar::Enter));
        let idle_bar = idle.lines.last().unwrap();
        let hot_bar = hot.lines.last().unwrap();
        let idle_plain = strip(idle_bar);
        assert!(idle_plain.starts_with('↑'));
        assert!(idle_bar.contains("\u{1b}[38;5;16;48;5;245mENTER"));
        assert!(idle_bar.contains("\u{1b}[38;5;16;48;5;245m↑"));
        assert!(!idle_bar.contains("\u{1b}[38;5;16;48;5;245m ENTER"));
        assert!(!idle_bar.contains("\u{1b}[38;5;16;48;5;245m ↑"));
        assert!(idle_bar.contains("\u{1b}[38;5;245;48;5;16m "));
        assert!(hot_bar.contains("\u{1b}[38;5;245;48;5;16mENTER"));
        assert!(hot_bar.contains("\u{1b}[38;5;16;48;5;245m↑"));
        assert!(!hot_bar.contains("\u{1b}[38;5;245;48;5;16m ENTER"));
        assert_eq!(up.x0, 0);
        assert_eq!(up.x1, 1);
        assert_eq!(enter.x1 - enter.x0, "ENTER".len());
    }

    #[test]
    fn an_unnamed_key_keeps_two_spaces_before_a_labeled_button() {
        let drawn = [
            (Bar::Enter, "ENTER".to_owned(), String::new()),
            (Bar::UpDir, "←".to_owned(), "Up".to_owned()),
        ];
        let pieces = pieces_of(&drawn);
        let text: String = pieces.iter().map(|piece| piece.text.as_str()).collect();
        assert_eq!(text, "ENTER  ← Up ");
        assert_eq!(bar_width(&drawn), UnicodeWidthStr::width(text.as_str()));
        let up = pieces
            .iter()
            .filter(|piece| piece.bar == Some(Bar::UpDir))
            .count();
        assert_eq!(up, 3);
        let pad = pieces
            .iter()
            .position(|piece| piece.bar == Some(Bar::UpDir))
            .unwrap();
        assert_eq!(pieces[pad].text, " ");
        assert_eq!(pieces[pad - 1].bar, None);
    }

    #[test]
    fn a_narrow_bar_keeps_keys_and_drops_long_labels() {
        let files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new());
        let frame = paint(&files, &Chrome::default(), 8, 24, None, None);
        let bar = frame.lines.last().unwrap();
        let plain = strip(bar);
        assert!(plain.contains("ENTER"));
        assert!(!plain.contains("Hidden"));
    }

    #[test]
    fn the_list_shows_the_file_name() {
        let mut files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new());
        files.apply_listing(vec![(
            PathBuf::from("/host/README.md"),
            Some(FileMetadata {
                is_dir: false,
                is_file: true,
                is_symlink: false,
                len: 24,
            }),
        )]);
        let frame = paint(&files, &Chrome::default(), 10, 40, None, None);
        let plain = frame
            .lines
            .iter()
            .map(|line| strip(line))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(plain.contains("Find:"));
        assert!(plain.contains("/tmp"));
        assert!(plain.contains("README.md"));
        assert!(plain.contains("24 B"));
    }

    #[test]
    fn a_control_character_in_a_name_stays_on_its_row() {
        let mut files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new());
        files.apply_listing(vec![(
            PathBuf::from("/host/a\nb\u{1b}[2Jc"),
            Some(FileMetadata {
                is_dir: false,
                is_file: true,
                is_symlink: false,
                len: 1,
            }),
        )]);
        let frame = paint(&files, &Chrome::default(), 10, 40, None, None);
        let line = &frame.lines[3];
        assert!(!line.contains('\n'));
        assert!(sgr_only(line));
        let plain = strip(line);
        assert!(plain.contains('\u{fffd}'));
        assert!(plain.contains("[2J"));
        let down = zellij_tile::prelude::KeyWithModifier {
            bare_key: zellij_tile::prelude::BareKey::Down,
            key_modifiers: Default::default(),
        };
        let enter = zellij_tile::prelude::KeyWithModifier {
            bare_key: zellij_tile::prelude::BareKey::Enter,
            key_modifiers: Default::default(),
        };
        files.on_key(&down);
        assert_eq!(
            files.on_key(&enter),
            crate::model::Effect::OpenFile {
                path: PathBuf::from("/tmp/a\nb\u{1b}[2Jc"),
                cwd: Some(PathBuf::from("/tmp")),
                in_place: false,
            }
        );
    }

    fn sgr_only(line: &str) -> bool {
        let mut chars = line.chars();
        while let Some(ch) = chars.next() {
            if ch != '\u{1b}' {
                continue;
            }
            if chars.next() != Some('[') {
                return false;
            }
            let mut end = ' ';
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    end = next;
                    break;
                }
            }
            if end != 'm' {
                return false;
            }
        }
        true
    }

    fn strip(line: &str) -> String {
        let mut out = String::new();
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\u{1b}' {
                for next in chars.by_ref() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }
}

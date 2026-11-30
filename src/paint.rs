//! The file list, the find field, and the key bar.
//!
//! The pane title carries the breadcrumb. This paint does not draw it again.

use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;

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
        let (line, bar_hits) = key_bar(&files.bars(), cols, chrome);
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
    let name_width = UnicodeWidthStr::width(name.as_str());
    let size_width = UnicodeWidthStr::width(size.as_str());
    let (name, size) = if size.is_empty() {
        (fit_end(&name, cols), String::new())
    } else if name_width + size_width + 1 < cols {
        (name.clone(), size)
    } else {
        (fit_end(&name, cols), String::new())
    };
    if row.selected {
        let gap = cols.saturating_sub(
            UnicodeWidthStr::width(name.as_str()) + UnicodeWidthStr::width(size.as_str()),
        );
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
    let used = UnicodeWidthStr::width(name.as_str());
    if !size.is_empty() {
        let gap = cols.saturating_sub(used + UnicodeWidthStr::width(size.as_str()));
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
            UnicodeWidthStr::width(size.as_str()),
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

fn key_bar(
    bars: &[(Bar, &str, &str)],
    cols: usize,
    chrome: &Chrome,
) -> (String, Vec<(usize, usize, Bar)>) {
    let drawn = fit_bar(bars, cols);
    let mut hits = Vec::new();
    let mut out = String::new();
    let mut x = 0usize;
    for (bar, key, label) in &drawn {
        let piece = if label.is_empty() {
            format!(" {key} ")
        } else {
            format!(" {key} {label} ")
        };
        let width = UnicodeWidthStr::width(piece.as_str());
        if x + width > cols && x > 0 {
            break;
        }
        hits.push((x, x + width, *bar));
        out.push_str(&paint_plain(&piece, chrome.dark, chrome.light, width));
        x += width;
    }
    if x < cols {
        out.push_str(&paint_plain("", chrome.ctrl, chrome.bar, cols - x));
    }
    (out, hits)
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
    bars.iter()
        .map(|(_, key, label)| {
            if label.is_empty() {
                UnicodeWidthStr::width(key.as_str()) + 2
            } else {
                UnicodeWidthStr::width(key.as_str()) + UnicodeWidthStr::width(label.as_str()) + 3
            }
        })
        .sum()
}

fn fit_end(text: &str, cols: usize) -> String {
    if UnicodeWidthStr::width(text) <= cols {
        return text.to_owned();
    }
    let budget = cols.saturating_sub(1);
    let mut kept = String::new();
    let mut width = 0usize;
    for ch in text.chars().rev() {
        let next = UnicodeWidthChar::width(ch).unwrap_or(0);
        if width + next > budget {
            break;
        }
        kept.push(ch);
        width += next;
    }
    let mut out: String = kept.chars().rev().collect();
    out.insert(0, '…');
    out
}

fn paint_marked(text: &str, marks: &[usize], fg: Ink, mark: Ink, bg: Ink) -> String {
    if marks.is_empty() {
        return paint_plain(text, fg, bg, UnicodeWidthStr::width(text));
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
    let pad = cols.saturating_sub(UnicodeWidthStr::width(text.as_str()));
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
    fn a_narrow_bar_keeps_keys_and_drops_long_labels() {
        let files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new());
        let frame = paint(&files, &Chrome::default(), 8, 24, None);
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
        let frame = paint(&files, &Chrome::default(), 10, 40, None);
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
        let frame = paint(&files, &Chrome::default(), 10, 40, None);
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

//! File list, find, and the filepicker reply.
//!
//! Typing filters the current directory. `/` jumps to the directory Zellij
//! opened. `..` and a bare backspace move to the parent. Enter opens a
//! directory, opens a file, or answers a filepicker request.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use zellij_tile::prelude::*;

use crate::platform::Platform;

const LIST_ORIGIN: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickFrom {
    Cli {
        pipe: String,
    },
    Plugin {
        id: u32,
        args: BTreeMap<String, String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    ChangeFolder(PathBuf),
    ListVolumes,
    OpenTerminal {
        path: PathBuf,
        in_place: bool,
    },
    OpenFile {
        path: PathBuf,
        cwd: Option<PathBuf>,
        in_place: bool,
    },
    ReplyPlugin {
        id: u32,
        args: BTreeMap<String, String>,
        path: String,
    },
    ReplyCli {
        pipe: String,
        path: String,
    },
    BlockCli(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    Up,
    Down,
    Enter,
    UpDir,
    Back,
    Root,
    Hidden,
    Clear,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FsEntry {
    Dir(PathBuf),
    File(PathBuf, u64),
}

impl FsEntry {
    pub fn path(&self) -> &Path {
        match self {
            FsEntry::Dir(path) | FsEntry::File(path, _) => path,
        }
    }

    pub fn name(&self) -> String {
        self.path()
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.path().to_string_lossy().into_owned())
    }

    pub fn size(&self) -> Option<u64> {
        match self {
            FsEntry::Dir(_) => None,
            FsEntry::File(_, size) => Some(*size),
        }
    }

    pub fn is_folder(&self) -> bool {
        matches!(self, FsEntry::Dir(_))
    }

    fn hidden(&self) -> bool {
        self.name().starts_with('.')
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub size: Option<u64>,
    pub folder: bool,
    pub marks: Vec<usize>,
    pub selected: bool,
}

pub struct Files {
    pub platform: Platform,
    pub initial_cwd: PathBuf,
    pub path: PathBuf,
    pub path_is_dir: bool,
    pub hide_hidden: bool,
    pub search: String,
    searching: bool,
    files: Vec<FsEntry>,
    selected: Option<usize>,
    hits: Vec<Hit>,
    hit_selected: usize,
    virtual_root: bool,
    volumes: Vec<FsEntry>,
    volume_selected: usize,
    picking: Option<PickFrom>,
    close_on_selection: bool,
}

struct Hit {
    entry: FsEntry,
    marks: Vec<usize>,
}

impl Files {
    pub fn new(
        initial_cwd: PathBuf,
        platform: Platform,
        config: &BTreeMap<String, String>,
    ) -> Self {
        let path = config
            .get("caller_cwd")
            .or_else(|| config.get("cwd"))
            .map(|cwd| Platform::normalize(&PathBuf::from(cwd), platform))
            .unwrap_or_else(|| initial_cwd.clone());
        let show_hidden = config
            .get("show_hidden_files")
            .is_some_and(|value| value == "true");
        Files {
            platform,
            initial_cwd,
            path,
            path_is_dir: true,
            hide_hidden: !show_hidden,
            search: String::new(),
            searching: false,
            files: Vec::new(),
            selected: None,
            hits: Vec::new(),
            hit_selected: 0,
            virtual_root: false,
            volumes: Vec::new(),
            volume_selected: 0,
            picking: None,
            close_on_selection: config
                .get("close_on_selection")
                .is_some_and(|value| value == "true"),
        }
    }

    pub fn title(&self) -> String {
        if self.searching {
            "Files > Find".to_owned()
        } else if self.virtual_root {
            "Files > Computer".to_owned()
        } else if self.picking.is_some() {
            "Files > Pick".to_owned()
        } else {
            "Files".to_owned()
        }
    }

    pub fn path_line(&self) -> String {
        if self.virtual_root {
            "Computer".to_owned()
        } else {
            visible(&Platform::to_host_display(&self.path, self.platform))
        }
    }

    pub fn find_line(&self) -> String {
        format!("Find: {}_", visible(&self.search))
    }

    pub fn bars(&self) -> Vec<(Bar, &'static str, &'static str)> {
        vec![
            (Bar::Up, "↑", "Move"),
            (Bar::Down, "↓", "Move"),
            (Bar::Enter, "ENTER", self.enter_label()),
            (Bar::UpDir, "←", "Up"),
            (Bar::Back, "^C", "Back"),
            (Bar::Root, "/", "Root"),
            (Bar::Hidden, "^E", "Hidden"),
            (Bar::Clear, "ESC", "Clear"),
        ]
    }

    pub fn rows(&self, rows: usize) -> Vec<Row> {
        let height = list_height(rows);
        let (len, selected) = self.list_len_and_selected();
        let (start, _, end) = window(len, height, selected);
        (start..end)
            .filter_map(|index| self.row_at(index))
            .collect()
    }

    pub fn on_key(&mut self, key: &KeyWithModifier) -> Effect {
        if key.has_modifiers(&[KeyModifier::Ctrl])
            && matches!(key.bare_key, BareKey::Char('e') | BareKey::Char('E'))
        {
            return self.toggle_hidden();
        }
        if key.has_modifiers(&[KeyModifier::Ctrl])
            && matches!(key.bare_key, BareKey::Char('c') | BareKey::Char('C'))
        {
            return self.back();
        }
        if !key.has_no_modifiers() {
            return Effect::None;
        }
        match key.bare_key {
            BareKey::Char(character) => self.type_char(character),
            BareKey::Backspace => self.backspace(),
            BareKey::Esc => self.clear(),
            BareKey::Up => {
                self.move_selection(-1);
                Effect::None
            }
            BareKey::Down => {
                self.move_selection(1);
                Effect::None
            }
            BareKey::Enter | BareKey::Tab | BareKey::Right => self.traverse(),
            BareKey::Left => self.parent(),
            _ => Effect::None,
        }
    }

    pub fn on_bar(&mut self, bar: Bar) -> Effect {
        match bar {
            Bar::Up => {
                self.move_selection(-1);
                Effect::None
            }
            Bar::Down => {
                self.move_selection(1);
                Effect::None
            }
            Bar::Enter => self.traverse(),
            Bar::UpDir => self.parent(),
            Bar::Back => self.back(),
            Bar::Root => self.return_to_opened(),
            Bar::Hidden => self.toggle_hidden(),
            Bar::Clear => self.clear(),
        }
    }

    pub fn click(&mut self, line: usize, rows: usize) -> Effect {
        let Some(index) = self.index_at(line, rows) else {
            return Effect::None;
        };
        if self.current_selected() == Some(index) {
            self.traverse()
        } else {
            self.set_selected(index);
            Effect::None
        }
    }

    pub fn hover(&mut self, line: usize, rows: usize) -> bool {
        let Some(index) = self.index_at(line, rows) else {
            return false;
        };
        let changed = self.current_selected() != Some(index);
        self.set_selected(index);
        changed
    }

    pub fn on_pipe(
        &mut self,
        private: bool,
        name: &str,
        source: &PipeSource,
        args: &BTreeMap<String, String>,
    ) -> Effect {
        if !private || name != "filepicker" {
            return Effect::None;
        }
        if args
            .get("open_directly")
            .is_some_and(|value| value == "true")
        {
            self.close_on_selection = true;
            return Effect::None;
        }
        match source {
            PipeSource::Cli(pipe) => {
                self.picking = Some(PickFrom::Cli { pipe: pipe.clone() });
                Effect::BlockCli(pipe.clone())
            }
            PipeSource::Plugin(id) => {
                self.picking = Some(PickFrom::Plugin {
                    id: *id,
                    args: args.clone(),
                });
                Effect::None
            }
            _ => Effect::None,
        }
    }

    pub fn apply_listing(&mut self, paths: Vec<(PathBuf, Option<FileMetadata>)>) {
        if self.virtual_root {
            self.volumes = volume_entries(paths, self.platform);
            if self.volume_selected >= self.volumes.len() {
                self.volume_selected = 0;
            }
            return;
        }
        self.files = directory_entries(&self.path, paths, self.hide_hidden, self.platform);
        if self.selected.is_some_and(|index| index >= self.files.len()) {
            self.selected = None;
        }
        if self.searching {
            self.refresh_search();
        }
    }

    fn enter_label(&self) -> &'static str {
        match self.current_entry() {
            Some(entry) if entry.is_folder() => "Open",
            Some(_) if self.picking.is_some() => "Select",
            None if self.picking.is_some() => "Select",
            _ => "Open",
        }
    }

    fn type_char(&mut self, character: char) -> Effect {
        if self.virtual_root {
            if character == '/' {
                return self.return_to_opened();
            }
            return Effect::None;
        }
        self.search.push(character);
        if self.search == ".." {
            return self.parent();
        }
        if self.search == "/" {
            return self.return_to_opened();
        }
        self.searching = true;
        self.refresh_search();
        Effect::None
    }

    fn backspace(&mut self) -> Effect {
        if self.virtual_root {
            return Effect::None;
        }
        if self.search.is_empty() {
            return self.parent();
        }
        zellij_tile::graphemes::pop_cluster(&mut self.search);
        self.searching = !self.search.is_empty();
        self.refresh_search();
        Effect::None
    }

    fn back(&mut self) -> Effect {
        if self.virtual_root {
            return Effect::None;
        }
        if self.search.is_empty() {
            self.parent()
        } else {
            self.search.clear();
            self.searching = false;
            self.hits.clear();
            self.hit_selected = 0;
            Effect::None
        }
    }

    fn clear(&mut self) -> Effect {
        if self.virtual_root {
            self.virtual_root = false;
            return Effect::ChangeFolder(self.path.clone());
        }
        if self.searching {
            self.search.clear();
            self.searching = false;
            self.hits.clear();
            self.hit_selected = 0;
        } else {
            self.selected = None;
        }
        Effect::None
    }

    fn parent(&mut self) -> Effect {
        if self.virtual_root {
            return Effect::None;
        }
        self.search.clear();
        self.searching = false;
        self.hits.clear();
        if self.platform == Platform::Windows && Platform::is_root(&self.path, self.platform) {
            self.virtual_root = true;
            self.volumes.clear();
            self.volume_selected = 0;
            return Effect::ListVolumes;
        }
        if Platform::is_root(&self.path, self.platform) {
            return Effect::None;
        }
        let parent = self
            .path
            .parent()
            .map(|path| Platform::ensure_drive_root(path.to_path_buf(), self.platform))
            .unwrap_or_default();
        self.enter_path(parent.clone(), true);
        Effect::ChangeFolder(parent)
    }

    fn return_to_opened(&mut self) -> Effect {
        self.virtual_root = false;
        self.search.clear();
        self.searching = false;
        self.hits.clear();
        let path = self.initial_cwd.clone();
        self.enter_path(path.clone(), true);
        Effect::ChangeFolder(path)
    }

    fn toggle_hidden(&mut self) -> Effect {
        self.hide_hidden = !self.hide_hidden;
        if self.virtual_root {
            Effect::ListVolumes
        } else {
            Effect::ChangeFolder(self.path.clone())
        }
    }

    fn traverse(&mut self) -> Effect {
        if self.virtual_root {
            let Some(entry) = self.volumes.get(self.volume_selected).cloned() else {
                return Effect::None;
            };
            let path = entry.path().to_path_buf();
            self.virtual_root = false;
            self.enter_path(path.clone(), true);
            return Effect::ChangeFolder(path);
        }
        let effect = if let Some(entry) = self.current_entry().cloned() {
            let path = entry.path().to_path_buf();
            if entry.is_folder() {
                self.enter_path(path.clone(), true);
                Effect::ChangeFolder(path)
            } else {
                self.enter_path(path.clone(), false);
                if self.picking.is_some() {
                    self.reply(&path)
                } else {
                    Effect::OpenFile {
                        cwd: path.parent().map(Path::to_path_buf),
                        path,
                        in_place: self.close_on_selection,
                    }
                }
            }
        } else if self.picking.is_some() {
            self.reply(&self.path)
        } else if self.path_is_dir {
            Effect::OpenTerminal {
                path: self.path.clone(),
                in_place: self.close_on_selection,
            }
        } else {
            Effect::OpenFile {
                cwd: self.path.parent().map(Path::to_path_buf),
                path: self.path.clone(),
                in_place: self.close_on_selection,
            }
        };
        self.search.clear();
        self.searching = false;
        self.hits.clear();
        effect
    }

    fn reply(&self, path: &Path) -> Effect {
        let shown = Platform::to_host_display(path, self.platform);
        match &self.picking {
            Some(PickFrom::Plugin { id, args }) => Effect::ReplyPlugin {
                id: *id,
                args: args.clone(),
                path: shown,
            },
            Some(PickFrom::Cli { pipe }) => Effect::ReplyCli {
                pipe: pipe.clone(),
                path: shown,
            },
            None => Effect::None,
        }
    }

    fn enter_path(&mut self, path: PathBuf, is_dir: bool) {
        self.path = path;
        self.path_is_dir = is_dir;
        self.files.clear();
        self.selected = None;
        self.hits.clear();
        self.hit_selected = 0;
    }

    fn refresh_search(&mut self) {
        self.hit_selected = 0;
        if self.search.is_empty() {
            self.hits.clear();
            return;
        }
        let matcher = SkimMatcherV2::default().use_cache(true);
        let mut hits = Vec::new();
        for entry in &self.files {
            let name = entry.name();
            if let Some((score, marks)) = matcher.fuzzy_indices(&name, &self.search) {
                hits.push((
                    score,
                    Hit {
                        entry: entry.clone(),
                        marks,
                    },
                ));
            }
        }
        hits.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then_with(|| left.1.entry.cmp(&right.1.entry))
        });
        self.hits = hits.into_iter().map(|(_, hit)| hit).collect();
    }

    fn move_selection(&mut self, delta: isize) {
        let (len, selected) = self.list_len_and_selected();
        if len == 0 {
            return;
        }
        let next = match selected {
            Some(index) if delta < 0 => index.saturating_sub(1),
            Some(index) => (index + 1).min(len - 1),
            None if delta > 0 => 0,
            None => return,
        };
        self.set_selected(next);
    }

    fn list_len_and_selected(&self) -> (usize, Option<usize>) {
        if self.virtual_root {
            (self.volumes.len(), Some(self.volume_selected))
        } else if self.searching {
            (self.hits.len(), Some(self.hit_selected))
        } else {
            (self.files.len(), self.selected)
        }
    }

    fn current_selected(&self) -> Option<usize> {
        self.list_len_and_selected().1
    }

    fn set_selected(&mut self, index: usize) {
        if self.virtual_root {
            if index < self.volumes.len() {
                self.volume_selected = index;
            }
        } else if self.searching {
            if index < self.hits.len() {
                self.hit_selected = index;
            }
        } else if index < self.files.len() {
            self.selected = Some(index);
        }
    }

    fn current_entry(&self) -> Option<&FsEntry> {
        if self.virtual_root {
            self.volumes.get(self.volume_selected)
        } else if self.searching {
            self.hits.get(self.hit_selected).map(|hit| &hit.entry)
        } else {
            self.selected.and_then(|index| self.files.get(index))
        }
    }

    fn index_at(&self, line: usize, rows: usize) -> Option<usize> {
        if line < LIST_ORIGIN || line + 1 >= rows {
            return None;
        }
        let (len, selected) = self.list_len_and_selected();
        let (start, _, end) = window(len, list_height(rows), selected);
        let index = start + line - LIST_ORIGIN;
        (index < end).then_some(index)
    }

    fn row_at(&self, index: usize) -> Option<Row> {
        if self.virtual_root {
            let entry = self.volumes.get(index)?;
            return Some(Row {
                name: visible(&Platform::virtual_root_display_name(
                    entry.path(),
                    self.platform,
                )),
                size: None,
                folder: true,
                marks: Vec::new(),
                selected: index == self.volume_selected,
            });
        }
        if self.searching {
            let hit = self.hits.get(index)?;
            return Some(self.entry_row(&hit.entry, hit.marks.clone(), index == self.hit_selected));
        }
        let entry = self.files.get(index)?;
        Some(self.entry_row(entry, Vec::new(), self.selected == Some(index)))
    }

    fn entry_row(&self, entry: &FsEntry, marks: Vec<usize>, selected: bool) -> Row {
        let mut name = entry.name();
        if entry.is_folder() {
            name.push(self.platform.separator());
        }
        let (name, marks) = visible_marks(&name, &marks);
        Row {
            name,
            size: entry.size(),
            folder: entry.is_folder(),
            marks,
            selected,
        }
    }
}

/// A control character in a file name must not be written to the terminal.
/// The path used to open or reply keeps the original characters.
fn visible(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { '\u{fffd}' } else { ch })
        .collect()
}

fn visible_marks(text: &str, marks: &[usize]) -> (String, Vec<usize>) {
    let marked: BTreeSet<usize> = marks.iter().copied().collect();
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

fn list_height(rows: usize) -> usize {
    rows.saturating_sub(LIST_ORIGIN + 1)
}

/// Selected row stays on screen. The room argument is one less than the
/// visible height because the selected row is counted before the neighbors.
fn window(len: usize, height: usize, selected: Option<usize>) -> (usize, Option<usize>, usize) {
    if height == 0 || len == 0 {
        return (0, None, 0);
    }
    let Some(selected) = selected else {
        return (0, None, len.min(height));
    };
    let selected = selected.min(len - 1);
    let mut room = height.saturating_sub(1);
    let mut start = selected;
    let mut end = selected + 1;
    let mut left = false;
    while room > 0 {
        if !left && start > 0 {
            start -= 1;
        } else if left && end < len {
            end += 1;
        } else if start > 0 {
            start -= 1;
        } else if end < len {
            end += 1;
        } else {
            break;
        }
        room -= 1;
        left = !left;
    }
    (start, Some(selected), end)
}

fn directory_entries(
    directory: &Path,
    paths: Vec<(PathBuf, Option<FileMetadata>)>,
    hide_hidden: bool,
    platform: Platform,
) -> Vec<FsEntry> {
    let mut files = Vec::new();
    for (entry, metadata) in paths {
        let entry = Platform::normalize(&entry, platform);
        let relative = entry.strip_prefix("/host").unwrap_or(&entry);
        let entry = directory.join(relative);
        if metadata.is_some_and(|metadata| metadata.is_symlink) {
            continue;
        }
        let entry = if metadata.is_some_and(|metadata| metadata.is_dir) {
            FsEntry::Dir(entry)
        } else {
            FsEntry::File(entry, metadata.map(|metadata| metadata.len).unwrap_or(0))
        };
        if hide_hidden && entry.hidden() {
            continue;
        }
        files.push(entry);
    }
    files.sort_unstable();
    files
}

fn volume_entries(paths: Vec<(PathBuf, Option<FileMetadata>)>, platform: Platform) -> Vec<FsEntry> {
    let mut entries: Vec<FsEntry> = paths
        .into_iter()
        .map(|(path, _)| FsEntry::Dir(Platform::normalize(&path, platform)))
        .collect();
    entries.sort_unstable_by(|left, right| {
        let left_drive = !left.path().to_string_lossy().starts_with("//");
        let right_drive = !right.path().to_string_lossy().starts_with("//");
        right_drive.cmp(&left_drive).then_with(|| left.cmp(right))
    });
    entries
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "kB", "MB", "GB", "TB", "PB", "EB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    let rounded = (value * 100.0).round() / 100.0;
    format!("{rounded} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files_at(path: &str) -> Files {
        Files::new(PathBuf::from(path), Platform::Unix, &BTreeMap::new())
    }

    fn meta(is_dir: bool, len: u64) -> FileMetadata {
        FileMetadata {
            is_dir,
            is_file: !is_dir,
            is_symlink: false,
            len,
        }
    }

    fn load_sample(files: &mut Files) {
        files.apply_listing(vec![
            (PathBuf::from("/host/src"), Some(meta(true, 0))),
            (PathBuf::from("/host/README.md"), Some(meta(false, 24))),
            (PathBuf::from("/host/.git"), Some(meta(true, 0))),
            (
                PathBuf::from("/host/link"),
                Some(FileMetadata {
                    is_dir: false,
                    is_file: true,
                    is_symlink: true,
                    len: 1,
                }),
            ),
        ]);
    }

    fn plain(ch: char) -> KeyWithModifier {
        KeyWithModifier {
            bare_key: BareKey::Char(ch),
            key_modifiers: Default::default(),
        }
    }

    fn bare(key: BareKey) -> KeyWithModifier {
        KeyWithModifier {
            bare_key: key,
            key_modifiers: Default::default(),
        }
    }

    fn ctrl(ch: char) -> KeyWithModifier {
        KeyWithModifier {
            bare_key: BareKey::Char(ch),
            key_modifiers: [KeyModifier::Ctrl].into(),
        }
    }

    #[test]
    fn hidden_files_and_symlinks_stay_out() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        let names: Vec<_> = files.rows(12).into_iter().map(|row| row.name).collect();
        assert_eq!(names, vec!["src/".to_owned(), "README.md".to_owned()]);
    }

    #[test]
    fn enter_opens_a_directory() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        files.on_key(&bare(BareKey::Down));
        assert_eq!(
            files.on_key(&bare(BareKey::Enter)),
            Effect::ChangeFolder(PathBuf::from("/tmp/src"))
        );
    }

    #[test]
    fn caller_cwd_wins_over_the_alias_cwd() {
        let mut config = BTreeMap::new();
        config.insert("cwd".to_owned(), "/".to_owned());
        config.insert("caller_cwd".to_owned(), "/Users/ada".to_owned());
        let files = Files::new(PathBuf::from("/tmp"), Platform::Unix, &config);
        assert_eq!(files.path, PathBuf::from("/Users/ada"));
        assert_eq!(files.title(), "Files");
    }

    #[test]
    fn a_filepicker_file_replies_and_a_directory_is_the_current_path() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        let mut args = BTreeMap::new();
        args.insert("request_id".to_owned(), "7".to_owned());
        assert_eq!(
            files.on_pipe(true, "filepicker", &PipeSource::Plugin(4), &args),
            Effect::None
        );
        assert_eq!(files.title(), "Files > Pick");
        files.on_key(&bare(BareKey::Down));
        files.on_key(&bare(BareKey::Down));
        assert_eq!(
            files.on_key(&bare(BareKey::Enter)),
            Effect::ReplyPlugin {
                id: 4,
                args: args.clone(),
                path: "/tmp/README.md".to_owned(),
            }
        );

        let mut files = files_at("/tmp");
        load_sample(&mut files);
        files.on_pipe(
            true,
            "filepicker",
            &PipeSource::Cli("pipe-1".to_owned()),
            &args,
        );
        assert_eq!(
            files.on_key(&bare(BareKey::Enter)),
            Effect::ReplyCli {
                pipe: "pipe-1".to_owned(),
                path: "/tmp".to_owned(),
            }
        );
    }

    #[test]
    fn slash_returns_to_the_initial_directory_and_dotdot_goes_up() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        files.on_key(&bare(BareKey::Down));
        files.on_key(&bare(BareKey::Enter));
        assert_eq!(
            files.on_key(&plain('/')),
            Effect::ChangeFolder(PathBuf::from("/tmp"))
        );
        files.apply_listing(vec![(PathBuf::from("/host/src"), Some(meta(true, 0)))]);
        files.on_key(&bare(BareKey::Down));
        files.on_key(&bare(BareKey::Enter));
        assert_eq!(files.on_key(&plain('.')), Effect::None);
        assert_eq!(
            files.on_key(&plain('.')),
            Effect::ChangeFolder(PathBuf::from("/tmp"))
        );
    }

    #[test]
    fn ctrl_e_toggles_hidden_files() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        assert_eq!(
            files.on_key(&ctrl('e')),
            Effect::ChangeFolder(PathBuf::from("/tmp"))
        );
        files.apply_listing(vec![
            (PathBuf::from("/host/.git"), Some(meta(true, 0))),
            (PathBuf::from("/host/src"), Some(meta(true, 0))),
        ]);
        let names: Vec<_> = files.rows(12).into_iter().map(|row| row.name).collect();
        assert_eq!(names, vec![".git/".to_owned(), "src/".to_owned()]);
    }

    #[test]
    fn a_listing_refreshes_the_active_find() {
        let mut files = files_at("/tmp");
        files.on_key(&plain('m'));
        assert!(files.rows(12).is_empty());
        load_sample(&mut files);
        let names: Vec<_> = files.rows(12).into_iter().map(|row| row.name).collect();
        assert_eq!(names, vec!["README.md".to_owned()]);
        files.apply_listing(vec![(PathBuf::from("/host/src"), Some(meta(true, 0)))]);
        assert!(files.rows(12).is_empty());
    }

    #[test]
    fn a_unix_backslash_stays_in_the_file_name() {
        let mut files = files_at("/tmp");
        files.apply_listing(vec![(
            PathBuf::from("/host/report\\draft.txt"),
            Some(meta(false, 3)),
        )]);
        let names: Vec<_> = files.rows(12).into_iter().map(|row| row.name).collect();
        assert_eq!(names, vec!["report\\draft.txt".to_owned()]);
        files.on_key(&bare(BareKey::Down));
        assert_eq!(
            files.on_key(&bare(BareKey::Enter)),
            Effect::OpenFile {
                path: PathBuf::from("/tmp/report\\draft.txt"),
                cwd: Some(PathBuf::from("/tmp")),
                in_place: false,
            }
        );
    }

    #[test]
    fn find_filters_and_escape_clears_it() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        files.on_key(&plain('m'));
        assert_eq!(files.title(), "Files > Find");
        let names: Vec<_> = files.rows(12).into_iter().map(|row| row.name).collect();
        assert_eq!(names, vec!["README.md".to_owned()]);
        assert_eq!(files.on_key(&bare(BareKey::Esc)), Effect::None);
        assert_eq!(files.title(), "Files");
    }

    #[test]
    fn a_second_click_opens_the_row() {
        let mut files = files_at("/tmp");
        load_sample(&mut files);
        assert_eq!(files.click(LIST_ORIGIN, 12), Effect::None);
        assert_eq!(
            files.click(LIST_ORIGIN, 12),
            Effect::ChangeFolder(PathBuf::from("/tmp/src"))
        );
    }

    #[test]
    fn the_selected_row_stays_on_screen() {
        let (start, _, end) = window(10, 3, Some(8));
        assert!(start <= 8 && 8 < end);
        assert!(end - start <= 3);
        assert_eq!(window(4, 3, None), (0, None, 3));
    }

    #[test]
    fn sizes_use_decimal_units() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1500), "1.5 kB");
    }

    #[test]
    fn windows_root_lists_volumes() {
        let mut files = Files::new(
            PathBuf::from("C:/Users"),
            Platform::Windows,
            &BTreeMap::new(),
        );
        files.path = PathBuf::from("C:/");
        assert_eq!(files.on_key(&bare(BareKey::Left)), Effect::ListVolumes);
        assert_eq!(files.title(), "Files > Computer");
    }
}

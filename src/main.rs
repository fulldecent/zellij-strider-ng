//! A file list for the strider alias, and the filepicker pipe.
//!
//! The pane title is the breadcrumb. Changing folders needs Full Hd Access.
//! Opening a file needs Open Files. Opening a terminal needs Open Terminals
//! Or Plugins. A filepicker reply needs Message And Launch Other Plugins, or
//! Read Cli Pipes when the request came from the command line.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;

use zellij_tile::prelude::*;

use crate::chrome::{chrome_from, Chrome};
use crate::model::{Bar, Effect, Files};
use crate::paint::{paint, Act, Hit};
use crate::platform::Platform;

mod chrome;
mod model;
mod paint;
mod platform;

const GRANT: &str = "Grant Read Application State, Change Application State, Full Hd Access, Open Files, Open Terminals Or Plugins, Read Cli Pipes, and Message And Launch Other Plugins.";

fn permissions() -> &'static [PermissionType] {
    &[
        PermissionType::ReadApplicationState,
        PermissionType::ChangeApplicationState,
        PermissionType::FullHdAccess,
        PermissionType::OpenFiles,
        PermissionType::OpenTerminalsOrPlugins,
        PermissionType::ReadCliPipes,
        PermissionType::MessageAndLaunchOtherPlugins,
    ]
}

struct State {
    files: Files,
    chrome: Chrome,
    granted: bool,
    titled: Option<String>,
    plugin_id: Option<u32>,
    hits: Vec<Hit>,
    bar_hover: Option<Bar>,
    notice: Option<&'static str>,
    pending_folder: Option<PathBuf>,
    pending_volumes: bool,
    pending_cli: Option<String>,
    rendered_rows: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            files: Files::new(PathBuf::from("/"), Platform::Unix, &BTreeMap::new()),
            chrome: Chrome::default(),
            granted: false,
            titled: None,
            plugin_id: None,
            hits: Vec::new(),
            bar_hover: None,
            notice: None,
            pending_folder: None,
            pending_volumes: false,
            pending_cli: None,
            rendered_rows: 0,
        }
    }
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        let ids = get_plugin_ids();
        self.plugin_id = Some(ids.plugin_id);
        let initial = ids.initial_cwd.to_string_lossy().into_owned();
        let platform = platform::Platform::detect(&initial);
        let cwd = platform::Platform::normalize(&ids.initial_cwd, platform);
        self.files = Files::new(cwd.clone(), platform, &configuration);
        subscribe(&[
            EventType::Key,
            EventType::Mouse,
            EventType::ModeUpdate,
            EventType::FileSystemUpdate,
            EventType::HostFolderChanged,
            EventType::PermissionRequestResult,
        ]);
        request_permission(permissions());
        set_selectable(true);
        if self.files.path == cwd {
            scan_host_folder(&"/host");
        } else {
            self.pending_folder = Some(self.files.path.clone());
        }
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                self.granted = status == PermissionStatus::Granted;
                if self.granted {
                    self.notice = None;
                    self.flush_pending();
                }
                true
            }
            Event::ModeUpdate(info) => {
                self.chrome = chrome_from(&info.style);
                true
            }
            Event::FileSystemUpdate(paths) => {
                self.files.apply_listing(paths);
                true
            }
            Event::HostFolderChanged(_) => {
                scan_host_folder(&"/host");
                true
            }
            Event::Key(key) => {
                let effect = self.files.on_key(&key);
                self.run(effect)
            }
            Event::Mouse(mouse) => self.on_mouse(mouse),
            _ => false,
        }
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        let effect = self.files.on_pipe(
            pipe_message.is_private,
            &pipe_message.name,
            &pipe_message.source,
            &pipe_message.args,
        );
        self.run(effect)
    }

    fn render(&mut self, rows: usize, cols: usize) {
        if rows == 0 || cols == 0 {
            return;
        }
        self.rendered_rows = rows;
        self.retitle();
        let frame = paint(
            &self.files,
            &self.chrome,
            rows,
            cols,
            self.notice,
            self.bar_hover,
        );
        show_cursor(None);
        self.hits = frame.hits;
        print!("\u{1b}[?7l");
        for (y, line) in frame.lines.iter().enumerate() {
            print!("\u{1b}[{};1H{line}", y + 1);
        }
        let _ = io::stdout().flush();
    }
}

impl State {
    fn on_mouse(&mut self, mouse: Mouse) -> bool {
        match mouse {
            Mouse::ScrollUp(_) => {
                let effect = self.files.on_bar(Bar::Up);
                self.run(effect)
            }
            Mouse::ScrollDown(_) => {
                let effect = self.files.on_bar(Bar::Down);
                self.run(effect)
            }
            Mouse::Hover(line, column) => {
                if line < 0 {
                    return self.bar_hover.take().is_some();
                }
                let line = line as usize;
                if self.bar_at(line).is_some() {
                    let next = self.bar_at_column(line, column);
                    let changed = self.bar_hover != next;
                    self.bar_hover = next;
                    return changed;
                }
                let cleared = self.bar_hover.take().is_some();
                let row_changed = self.files.hover(line, self.rendered_rows);
                cleared || row_changed
            }
            Mouse::LeftClick(line, column) if line >= 0 => {
                let line = line as usize;
                if let Some(bar) = self.bar_at_column(line, column) {
                    let effect = self.files.on_bar(bar);
                    return self.run(effect);
                }
                let effect = self.files.click(line, self.rendered_rows);
                self.run(effect)
            }
            _ => false,
        }
    }

    fn bar_at(&self, line: usize) -> Option<Bar> {
        self.hits.iter().find_map(|hit| match hit.act {
            Act::Bar(bar) if hit.y == line => Some(bar),
            _ => None,
        })
    }

    fn bar_at_column(&self, line: usize, column: usize) -> Option<Bar> {
        self.hits.iter().find_map(|hit| match hit.act {
            Act::Bar(bar) if hit.y == line && column >= hit.x0 && column < hit.x1 => Some(bar),
            _ => None,
        })
    }

    fn run(&mut self, effect: Effect) -> bool {
        if needs_grant(&effect) && !self.granted {
            if let Effect::ChangeFolder(path) = &effect {
                self.pending_folder = Some(path.clone());
            }
            if matches!(effect, Effect::ListVolumes) {
                self.pending_volumes = true;
            }
            if let Effect::BlockCli(pipe) = &effect {
                self.pending_cli = Some(pipe.clone());
            }
            request_permission(permissions());
            self.notice = Some(GRANT);
            return true;
        }
        match effect {
            Effect::None => true,
            Effect::ChangeFolder(path) => {
                change_host_folder(path);
                true
            }
            Effect::ListVolumes => {
                list_windows_volumes();
                true
            }
            Effect::OpenTerminal { path, in_place } => {
                if in_place {
                    open_terminal_in_place_of_plugin(path, true);
                } else {
                    open_terminal(path);
                }
                true
            }
            Effect::OpenFile {
                path,
                cwd,
                in_place,
            } => {
                let mut file = FileToOpen::new(path);
                if let Some(cwd) = cwd {
                    file = file.with_cwd(cwd);
                }
                if in_place {
                    open_file_in_place_of_plugin(file, true, BTreeMap::new());
                } else {
                    open_file(file, BTreeMap::new());
                }
                true
            }
            Effect::ReplyPlugin { id, args, path } => {
                pipe_message_to_plugin(
                    MessageToPlugin::new("filepicker_result")
                        .with_destination_plugin_id(id)
                        .with_args(args)
                        .with_payload(path),
                );
                close_self();
                true
            }
            Effect::ReplyCli { pipe, path } => {
                cli_pipe_output(&pipe, &path);
                unblock_cli_pipe_input(&pipe);
                close_self();
                true
            }
            Effect::BlockCli(pipe) => {
                block_cli_pipe_input(&pipe);
                true
            }
        }
    }

    fn flush_pending(&mut self) {
        if let Some(path) = self.pending_folder.take() {
            change_host_folder(path);
        }
        if self.pending_volumes {
            self.pending_volumes = false;
            list_windows_volumes();
        }
        if let Some(pipe) = self.pending_cli.take() {
            block_cli_pipe_input(&pipe);
        }
    }

    fn retitle(&mut self) {
        // Rename needs Change Application State. Caching a rejected title
        // would skip the rename after the grant.
        if !self.granted {
            return;
        }
        let title = self.files.title();
        if self.titled.as_deref() == Some(title.as_str()) {
            return;
        }
        let id = self.plugin_id.unwrap_or_else(|| get_plugin_ids().plugin_id);
        rename_plugin_pane(id, &title);
        self.titled = Some(title);
    }
}

fn needs_grant(effect: &Effect) -> bool {
    !matches!(effect, Effect::None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(is_dir: bool, len: u64) -> FileMetadata {
        FileMetadata {
            is_dir,
            is_file: !is_dir,
            is_symlink: false,
            len,
        }
    }

    #[test]
    fn moving_from_a_shortcut_onto_a_file_selects_that_file() {
        let mut state = State {
            files: Files::new(PathBuf::from("/tmp"), Platform::Unix, &BTreeMap::new()),
            rendered_rows: 12,
            bar_hover: Some(Bar::Enter),
            ..State::default()
        };
        state.files.apply_listing(vec![
            (PathBuf::from("/host/a"), Some(meta(false, 1))),
            (PathBuf::from("/host/b"), Some(meta(false, 1))),
        ]);
        let changed = state.on_mouse(Mouse::Hover(4, 0));
        assert!(changed);
        assert!(state.bar_hover.is_none());
        let selected: Vec<_> = state
            .files
            .rows(12)
            .into_iter()
            .filter(|row| row.selected)
            .map(|row| row.name)
            .collect();
        assert_eq!(selected, vec!["b".to_owned()]);
    }
}

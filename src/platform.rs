//! Host path rules from the built-in strider plugin in Zellij 0.46.1.
//!
//! Wasm `PathBuf` only parses `/`. Windows paths are stored with `/` and
//! shown again with `\`.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Platform {
    #[default]
    Unix,
    Windows,
}

impl Platform {
    pub fn detect(initial_cwd: &str) -> Self {
        let bytes = initial_cwd.as_bytes();
        let drive = matches!(
            (bytes.first(), bytes.get(1), bytes.get(2)),
            (Some(c), Some(b':'), Some(b'\\' | b'/')) if c.is_ascii_alphabetic()
        );
        if drive || matches!((bytes.first(), bytes.get(1)), (Some(b'\\'), Some(b'\\'))) {
            return Platform::Windows;
        }
        Platform::Unix
    }

    /// Windows stores `\` as `/` because the wasm `PathBuf` only parses `/`.
    /// On Unix a backslash is a normal character in a name.
    pub fn normalize(path: &Path, platform: Platform) -> PathBuf {
        if platform != Platform::Windows {
            return path.to_path_buf();
        }
        let text = path.to_string_lossy();
        if text.contains('\\') {
            PathBuf::from(text.replace('\\', "/"))
        } else {
            path.to_path_buf()
        }
    }

    pub fn to_host_display(path: &Path, platform: Platform) -> String {
        let text = path.to_string_lossy();
        match platform {
            Platform::Windows => text.replace('/', "\\"),
            Platform::Unix => text.into_owned(),
        }
    }

    pub fn separator(self) -> char {
        match self {
            Platform::Windows => '\\',
            Platform::Unix => '/',
        }
    }

    /// `C:` is the current directory on that drive. The drive root is `C:/`.
    pub fn ensure_drive_root(path: PathBuf, platform: Platform) -> PathBuf {
        if platform == Platform::Windows {
            let text = path.to_string_lossy();
            let bytes = text.as_bytes();
            let bare = text.len() == 2
                && matches!(bytes.first(), Some(c) if c.is_ascii_alphabetic())
                && matches!(bytes.get(1), Some(b':'));
            if bare {
                return PathBuf::from(format!("{text}/"));
            }
        }
        path
    }

    pub fn virtual_root_display_name(path: &Path, platform: Platform) -> String {
        let text = path.to_string_lossy();
        match platform {
            Platform::Windows if text.starts_with("//wsl.localhost/") => {
                let rest = &text["//wsl.localhost/".len()..];
                format!("{} (WSL)", rest.trim_end_matches('/'))
            }
            Platform::Windows => Platform::to_host_display(path, platform),
            Platform::Unix => text.into_owned(),
        }
    }

    pub fn is_root(path: &Path, platform: Platform) -> bool {
        let text = path.to_string_lossy();
        match platform {
            Platform::Unix => text == "/" || text.is_empty(),
            Platform::Windows => {
                let bytes = text.as_bytes();
                let drive = (text.len() == 3 || text.len() == 2)
                    && matches!(bytes.first(), Some(c) if c.is_ascii_alphabetic())
                    && matches!(bytes.get(1), Some(b':'))
                    && (text.len() == 2 || matches!(bytes.get(2), Some(b'/')));
                if drive {
                    return true;
                }
                if let Some(rest) = text.strip_prefix("//") {
                    let parts = rest.split('/').filter(|part| !part.is_empty()).count();
                    return parts <= 2;
                }
                text.is_empty()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_unix_and_windows() {
        assert_eq!(Platform::detect("/Users/ada"), Platform::Unix);
        assert_eq!(Platform::detect("C:\\Users\\ada"), Platform::Windows);
        assert_eq!(Platform::detect("D:/Projects"), Platform::Windows);
        assert_eq!(
            Platform::detect("\\\\wsl.localhost\\Ubuntu"),
            Platform::Windows
        );
    }

    #[test]
    fn normalize_and_display() {
        assert_eq!(
            Platform::normalize(&PathBuf::from("C:\\Users\\ada"), Platform::Windows),
            PathBuf::from("C:/Users/ada")
        );
        assert_eq!(
            Platform::normalize(&PathBuf::from("/host/report\\draft.txt"), Platform::Unix),
            PathBuf::from("/host/report\\draft.txt")
        );
        assert_eq!(
            Platform::to_host_display(&PathBuf::from("C:/Users/ada"), Platform::Windows),
            "C:\\Users\\ada"
        );
        assert_eq!(
            Platform::to_host_display(&PathBuf::from("/Users/ada"), Platform::Unix),
            "/Users/ada"
        );
    }

    #[test]
    fn roots_and_drive_letters() {
        assert!(Platform::is_root(&PathBuf::from("/"), Platform::Unix));
        assert!(!Platform::is_root(&PathBuf::from("/Users"), Platform::Unix));
        assert!(Platform::is_root(&PathBuf::from("C:/"), Platform::Windows));
        assert!(Platform::is_root(&PathBuf::from("C:"), Platform::Windows));
        assert!(!Platform::is_root(
            &PathBuf::from("C:/Users"),
            Platform::Windows
        ));
        assert!(Platform::is_root(
            &PathBuf::from("//server/share"),
            Platform::Windows
        ));
        assert!(!Platform::is_root(
            &PathBuf::from("//server/share/folder"),
            Platform::Windows
        ));
        assert_eq!(
            Platform::ensure_drive_root(PathBuf::from("C:"), Platform::Windows),
            PathBuf::from("C:/")
        );
        assert_eq!(
            Platform::virtual_root_display_name(
                &PathBuf::from("//wsl.localhost/Ubuntu/"),
                Platform::Windows
            ),
            "Ubuntu (WSL)"
        );
    }
}

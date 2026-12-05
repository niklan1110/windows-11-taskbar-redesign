//! App index (§3.2).
//!
//! Linux (dev box): parses `.desktop` entries from the system/user
//! application dirs. Windows: walks Start-Menu directories for `.lnk`
//! shortcuts. Both code paths compile everywhere — the Windows walk reads
//! env-var-driven paths, so it is compile- and unit-checked on Linux. UWP
//! enumeration (`IAppListEntries`) and FS-watch rebuilds land in stage 06.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::types::{ItemKind, SearchItem, SearchSource};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub exec: Option<String>,
    pub icon: Option<String>,
    pub comment: Option<String>,
}

#[derive(Debug, Default)]
pub struct AppIndex {
    /// Additional directories scanned after the platform defaults.
    pub extra_dirs: Vec<PathBuf>,
}

impl AppIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enumerate all discoverable apps, deduplicated by id.
    pub fn scan(&self) -> Vec<AppEntry> {
        let mut out: Vec<AppEntry> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        let mut push = |entry: Option<AppEntry>| {
            if let Some(e) = entry {
                if !seen.contains(&e.id) {
                    seen.push(e.id.clone());
                    out.push(e);
                }
            }
        };

        for dir in self.desktop_dirs() {
            for_each_file(&dir, &["desktop"], &mut |path| {
                let id = file_stem(path);
                let content = fs::read_to_string(path).unwrap_or_default();
                push(parse_desktop(&content, &id));
            });
        }
        if cfg!(windows) {
            for dir in start_menu_dirs() {
                for_each_file(&dir, &["lnk", "appref-ms"], &mut |path| {
                    push(Some(AppEntry {
                        id: path.to_string_lossy().to_lowercase(),
                        name: file_stem(path),
                        exec: Some(path.to_string_lossy().into_owned()),
                        icon: None,
                        comment: None,
                    }));
                });
            }
        }
        out.sort_by_key(|a| a.name.to_lowercase());
        out
    }

    /// `.desktop` locations: freedesktop system + user dirs (Linux) and any
    /// caller-provided extras (used by tests).
    pub fn desktop_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if cfg!(unix) {
            dirs.push(PathBuf::from("/usr/share/applications"));
            if let Some(home) = std::env::var_os("HOME") {
                dirs.push(PathBuf::from(home).join(".local/share/applications"));
            }
        }
        dirs.extend(self.extra_dirs.iter().cloned());
        dirs
    }
}

/// Windows Start-Menu roots from well-known env vars. Compiles on every
/// platform; on non-Windows the vars are simply unset.
pub fn start_menu_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs"));
    }
    if let Some(pd) = std::env::var_os("ProgramData") {
        dirs.push(PathBuf::from(pd).join("Microsoft/Windows/Start Menu/Programs"));
    }
    dirs
}

/// Recursive directory walk invoking `on_file` for files with one of the
/// given extensions (case-insensitive). Missing directories are skipped.
pub fn for_each_file(dir: &Path, extensions: &[&str], on_file: &mut dyn FnMut(&Path)) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            for_each_file(&path, extensions, on_file);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
        {
            on_file(&path);
        }
    }
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string()
}

/// Parse a `.desktop` file's `[Desktop Entry]` group. Returns `None` for
/// hidden/nodisplay entries or entries without a name. Pure function — unit
/// tested directly.
pub fn parse_desktop(content: &str, fallback_id: &str) -> Option<AppEntry> {
    let mut name: Option<String> = None;
    let mut exec: Option<String> = None;
    let mut icon: Option<String> = None;
    let mut comment: Option<String> = None;
    let mut hidden = false;
    let mut in_section = false;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_section = section == "Desktop Entry";
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        // Locale suffixes like Name[de] are ignored in favor of the base key.
        let key = key.split_once('[').map_or(key, |(k, _)| k);
        match key.trim() {
            "Name" => {
                name.get_or_insert_with(|| value.to_string());
            }
            "Exec" => {
                exec.get_or_insert_with(|| value.to_string());
            }
            "Icon" => {
                icon.get_or_insert_with(|| value.to_string());
            }
            "Comment" => {
                comment.get_or_insert_with(|| value.to_string());
            }
            "Hidden" => hidden |= value.trim().eq_ignore_ascii_case("true"),
            "NoDisplay" => hidden |= value.trim().eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if hidden {
        return None;
    }
    let name = name?;
    Some(AppEntry {
        id: fallback_id.to_string(),
        name,
        exec: exec.as_deref().map(strip_exec_codes),
        icon,
        comment,
    })
}

/// Drop freedesktop field codes (`%f`, `%U`, ...) from an Exec line.
fn strip_exec_codes(exec: &str) -> String {
    exec.split_whitespace()
        .filter(|tok| !(tok.starts_with('%') && tok.len() == 2))
        .collect::<Vec<_>>()
        .join(" ")
}

impl SearchSource for AppIndex {
    fn id(&self) -> &'static str {
        "apps"
    }

    fn search(&self, query: &str, max: usize) -> Vec<SearchItem> {
        self.scan()
            .into_iter()
            .filter(|a| {
                crate::rank::fuzzy_score(query, &a.name).is_some()
                    || a.comment
                        .as_deref()
                        .is_some_and(|c| crate::rank::fuzzy_score(query, c).is_some())
            })
            .take(max)
            .map(|a| {
                SearchItem::new(
                    ItemKind::App,
                    a.name,
                    a.comment.unwrap_or_else(|| "Application".into()),
                )
                .with_path(a.exec.unwrap_or(a.id))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# comment
[Desktop Entry]
Type=Application
Name=Firefox Web Browser
Name[de]=Firefox Webbrowser
GenericName=Web Browser
Comment=Browse the World Wide Web
Exec=firefox --private-window %u
Icon=firefox
Categories=Network;WebBrowser;
Terminal=false

[Desktop Action new-window]
Name=New Window
Exec=firefox --new-window %u
";

    #[test]
    fn parses_desktop_entry() {
        let app = parse_desktop(SAMPLE, "firefox").unwrap();
        assert_eq!(app.id, "firefox");
        assert_eq!(app.name, "Firefox Web Browser");
        assert_eq!(app.exec.as_deref(), Some("firefox --private-window"));
        assert_eq!(app.icon.as_deref(), Some("firefox"));
        assert_eq!(app.comment.as_deref(), Some("Browse the World Wide Web"));
    }

    #[test]
    fn hidden_and_unnamed_entries_are_skipped() {
        assert!(parse_desktop("[Desktop Entry]\nName=X\nHidden=true\n", "x").is_none());
        assert!(parse_desktop("[Desktop Entry]\nName=X\nNoDisplay=True\n", "x").is_none());
        assert!(parse_desktop("[Desktop Entry]\nExec=x\n", "x").is_none());
    }

    #[test]
    fn keys_outside_desktop_entry_section_ignored() {
        let content = "[Desktop Action a]\nName=Wrong\nExec=wrong\n[Desktop Entry]\nName=Right\n";
        assert_eq!(parse_desktop(content, "a").unwrap().name, "Right");
    }

    #[test]
    fn exec_codes_stripped() {
        assert_eq!(
            strip_exec_codes("code --new-window %f %U"),
            "code --new-window"
        );
        assert_eq!(strip_exec_codes("plain"), "plain");
    }

    #[test]
    fn scan_reads_extra_dirs_end_to_end() {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("w11tr-apps-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("demo.desktop"), SAMPLE).unwrap();
        fs::write(
            dir.join("hidden.desktop"),
            "[Desktop Entry]\nName=Secret\nNoDisplay=true\n",
        )
        .unwrap();

        let index = AppIndex {
            extra_dirs: vec![dir.clone()],
        };
        let apps = index.scan();
        assert!(apps.iter().any(|a| a.name == "Firefox Web Browser"));
        assert!(!apps.iter().any(|a| a.name == "Secret"));

        let hits = index.search("frefox", 10); // fuzzy-tolerant typo
        assert!(hits.iter().any(|h| h.title == "Firefox Web Browser"));
        assert!(index
            .search("zzzzqqq", 10)
            .iter()
            .all(|h| h.title != "Firefox Web Browser"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn start_menu_dirs_reads_env_vars() {
        // Compile-checked on Linux; values are absent here, present on Windows.
        let _ = start_menu_dirs();
    }
}

#![doc = include_str!("../README.md")]

use std::path::{Path, PathBuf};

mod os;
pub use os::{EXTENSION, EXTENSION_S, get_menu_path};

/// Notifies the OS desktop shell to refresh cached shortcut icons (Windows).
pub fn refresh_icon_cache() {
    #[cfg(target_os = "windows")]
    os::refresh_icon_cache();
}

/// Fetches the path to user's `Desktop` folder
#[must_use]
pub fn get_desktop_dir() -> Option<PathBuf> {
    dirs::desktop_dir().or_else(|| dirs::home_dir().map(|n| n.join("Desktop")))
}

/// Information about the desktop shortcut to create. **Use this to create shortcuts!**
#[derive(Debug, Clone)]
pub struct Shortcut {
    /// Name of the shortcut.
    ///
    /// A sanitized version of this will be used as the filename,
    /// and the regular version will be the display name if possible.
    pub name: String,
    /// Leave blank for none. Unsupported on macOS
    pub description: String,
    /// The executable binary to use.
    ///
    /// *No need for quotes/escaping! We will handle that*
    pub exec: String,
    /// The arguments to pass to the executable.
    ///
    /// *No need for quotes/escaping! We will handle that*
    pub exec_args: Vec<String>,
    /// Path to icon, leave empty for none.
    ///
    /// Unimplemented on macOS currently (TODO)
    pub icon: String,
}

impl Shortcut {
    /// Creates the shortcut and save it to `path`.
    ///
    /// Note: On Linux, if you just place the shortcut anywhere,
    /// it may not work. You may need to save it to system-wide locations
    /// (see [`Self::generate_to_applications`]).
    pub async fn generate(&self, path: &Path) -> std::io::Result<()> {
        os::create(self, path).await
    }

    /// Creates the shortcut and adds it to Start Menu/Applications/Application Menu.
    ///
    /// This also *tries* to refresh the application list, it may take a while to update though.
    pub async fn generate_to_applications(&self) -> std::io::Result<()> {
        os::create_in_applications(self).await
    }

    /// Gets the recommended filename for the shortcut based on OS behavior.
    #[must_use]
    pub fn get_filename(&self) -> String {
        let mut filtered_name = make_filename_safe(&self.name, !cfg!(target_os = "windows"));
        filtered_name.push_str(EXTENSION);
        filtered_name
    }

    #[cfg(target_family = "unix")]
    fn get_formatted_args(&self) -> String {
        self.exec_args
            .iter()
            .map(|n| quote_arg(n))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Quotes one argument for the platform's shortcut format.
///
/// - macOS: POSIX shell single-quoting (the generated `.app` runs a
///   shell shim, where Rust's `{:?}` double-quoting would still allow
///   `$(...)`/backtick substitution from argument contents).
/// - other Unix: freedesktop `.desktop` Exec quoting (double quotes,
///   with `\\`, `"`, `$`, `` ` `` escaped and literal `%` doubled).
#[cfg(target_family = "unix")]
pub(crate) fn quote_arg(arg: &str) -> String {
    if cfg!(target_os = "macos") {
        shell_quote(arg)
    } else {
        desktop_quote(arg)
    }
}

#[cfg(target_family = "unix")]
pub(crate) fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

#[cfg(target_family = "unix")]
#[allow(dead_code)] // referenced by `quote_arg`'s untaken branch on macOS
pub(crate) fn desktop_quote(arg: &str) -> String {
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    for c in arg.chars() {
        match c {
            '"' | '\\' | '$' | '`' => {
                out.push('\\');
                out.push(c);
            }
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn make_filename_safe(input: &str, remove_spaces: bool) -> String {
    let mut out = String::with_capacity(input.len());

    for c in input.chars() {
        match c {
            '-' | '_' | '.' => out.push(c),
            ' ' | '/' | '\\' | '|' | ':' => out.push('_'),
            '<' | '>' | '"' | '\'' | '?' | '*' => {}
            c if c.is_control() => {}
            c if c.is_whitespace() => out.push(if remove_spaces { '_' } else { ' ' }),

            _ => out.push(c),
        }
    }

    // Collapse multiple underscores
    let mut collapsed = String::with_capacity(out.len());
    let mut last_was_underscore = false;

    for c in out.chars() {
        if c == '_' {
            if !last_was_underscore {
                collapsed.push(c);
                last_was_underscore = true;
            }
        } else {
            collapsed.push(c);
            last_was_underscore = false;
        }
    }

    // Trim leading/trailing spaces, dots, and underscores (Windows edge cases)
    let trimmed = collapsed
        .trim_matches(|c: char| c == ' ' || c == '.' || c == '_')
        .to_string();

    // Avoid reserved Windows filenames
    let upper = trimmed.to_ascii_uppercase();
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];

    // Windows also treats e.g. "CON.txt"/"COM1.log" as device names,
    // so check the stem before any extension too.
    let stem = upper.split('.').next().unwrap_or_default();
    if reserved.contains(&upper.as_str()) || reserved.contains(&stem) || trimmed.is_empty() {
        "_".to_string()
    } else {
        trimmed
    }
}

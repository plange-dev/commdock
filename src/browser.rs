//! Findet und startet den Browser. Anrufe brauchen Chrome oder Edge, daher keine eigene Web-Engine.
use std::{io, path::{Path, PathBuf}, process::{Child, Command, Stdio}};

/// WM_CLASS der Fenster; daran erkennt der Desktop unser Symbol.
pub const CLASS: &str = "commdock";
const NAMES: [&str; 6] = ["google-chrome-stable", "google-chrome", "microsoft-edge-stable", "microsoft-edge", "brave-browser", "chromium"];

pub fn find() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs: Vec<_> = std::env::split_paths(&path).collect();
    NAMES.iter().flat_map(|n| dirs.iter().map(move |d| d.join(n))).find(|p| {
        // Snap-Browser duerfen nicht auf unseren Profilordner zugreifen.
        p.is_file() && !p.starts_with("/snap") && !std::fs::canonicalize(p).is_ok_and(|r| r.ends_with("snap"))
    })
}

pub fn open(browser: &Path, profile: &Path, url: &str, extra: &[String]) -> io::Result<Child> {
    std::fs::create_dir_all(profile)?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(profile, std::fs::Permissions::from_mode(0o700))?;
    Command::new(browser)
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--class={CLASS}"))
        .arg(format!("--app={url}"))
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--hide-crash-restore-bubble",
            // Unter Wayland kann nur ein X11-Fenster (XWayland) von aussen versteckt und geholt werden.
            "--ozone-platform=x11",
            // Damit Anrufe und Nachrichten auch im versteckten Fenster sofort ankommen.
            "--disable-background-timer-throttling",
            "--disable-backgrounding-occluded-windows",
            "--disable-renderer-backgrounding",
        ])
        .args(extra)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn()
}

//! Adressen und Fenstertitel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Account { Work, Personal }

impl Account {
    pub fn key(self) -> &'static str { match self { Self::Work => "arbeit", Self::Personal => "privat" } }
    pub fn home(self) -> &'static str {
        match self { Self::Work => "https://teams.microsoft.com/", Self::Personal => "https://teams.live.com/" }
    }
}

const HOSTS: [&str; 3] = ["teams.microsoft.com", "teams.live.com", "teams.cloud.microsoft"];

/// Macht aus einem Besprechungslink eine Webadresse. Alles ausserhalb von Teams wird abgelehnt.
pub fn link(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.len() > 8000 || raw.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') { return None; }
    if let Some(rest) = raw.strip_prefix("msteams:") {
        let rest = rest.trim_start_matches('/');
        // Manche Links tragen den Host in sich: msteams://teams.microsoft.com/l/...
        if HOSTS.iter().any(|h| rest.starts_with(&format!("{h}/"))) { return Some(format!("https://{rest}")); }
        return (rest.starts_with("l/") || rest.starts_with("meet/")).then(|| format!("https://teams.microsoft.com/{rest}"));
    }
    let rest = raw.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    HOSTS.contains(&host).then(|| raw.to_string())
}

/// Zahl am Titelanfang, etwa "(3) Chat | ...".
pub fn unread(title: &str) -> u32 {
    title.trim_start().strip_prefix('(').and_then(|t| t.split_once(')'))
        .and_then(|(n, _)| n.trim_end_matches('+').parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links() {
        assert_eq!(link("msteams:/l/meetup-join/x?y=1").as_deref(), Some("https://teams.microsoft.com/l/meetup-join/x?y=1"));
        assert_eq!(link("msteams://teams.live.com/meet/9?p=a").as_deref(), Some("https://teams.live.com/meet/9?p=a"));
        assert_eq!(link("https://teams.microsoft.com/l/a").as_deref(), Some("https://teams.microsoft.com/l/a"));
        for bad in ["https://teams.microsoft.com.boese.de/", "https://teams.microsoft.com@boese.de/", "http://teams.microsoft.com/", "--load-extension=/x",
            "msteams:evil", "file:///etc/passwd", "javascript:1", "https://boese.de/?teams.microsoft.com", "msteams:/l/a b"] {
            assert_eq!(link(bad), None, "{bad}");
        }
    }
    #[test]
    fn counts() {
        assert_eq!(unread("(3) Chat | Mia | Teams"), 3);
        assert_eq!(unread("(99+) Chat"), 99);
        assert_eq!(unread("Chat (3)"), 0);
        assert_eq!(unread("(neu) Chat"), 0);
    }
}

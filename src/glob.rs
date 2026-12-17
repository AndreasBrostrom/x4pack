//! Patterns for --only and --skip. Upper and lower case are the same, like in the game.
//!   *   everything except /        **  everything        ?  one character except /
//!
//! A pattern without / applies to the name of the file in all folders. A pattern with / at the end is everything in this folder.

#[derive(Clone, Default)]
pub struct Filter {
    pub only: Vec<String>,
    pub skip: Vec<String>,
}

impl Filter {
    /// `list` can contain several patterns with commas
    pub fn add(target: &mut Vec<String>, list: &str) {
        target.extend(list.split(',').map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()));
    }

    /// Adds the patterns of x4pack.toml to --skip
    pub fn ignore(&mut self, patterns: &[String]) {
        self.skip.extend(patterns.iter().map(|p| p.trim().to_lowercase()));
    }

    pub fn accepts(&self, path: &str) -> bool {
        let lower = path.to_lowercase();
        (self.only.is_empty() || any(&self.only, &lower)) && !self.skips(path)
    }

    pub fn skips(&self, path: &str) -> bool {
        any(&self.skip, &path.to_lowercase())
    }
}

/// `path` in lower case
pub fn any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|p| matches(p, path))
}

fn matches(pattern: &str, path: &str) -> bool {
    if pattern.ends_with('/') {
        return glob(format!("{pattern}**").as_bytes(), path.as_bytes());
    }
    let subject = if pattern.contains('/') { path } else { path.rsplit('/').next().unwrap_or(path) };
    glob(pattern.as_bytes(), subject.as_bytes())
}

fn glob(p: &[u8], s: &[u8]) -> bool {
    match p.first() {
        None => s.is_empty(),
        Some(b'*') if p.get(1) == Some(&b'*') => {
            let rest = &p[2..];
            // "a/**/b" also matches "a/b"
            let without_slash = rest.strip_prefix(b"/");
            (0..=s.len()).any(|i| glob(rest, &s[i..])) || without_slash.is_some_and(|rest| glob(rest, s))
        }
        Some(b'*') => {
            let end = s.iter().position(|&c| c == b'/').unwrap_or(s.len());
            (0..=end).any(|i| glob(&p[1..], &s[i..]))
        }
        Some(b'?') => s.first().is_some_and(|&c| c != b'/') && glob(&p[1..], &s[1..]),
        Some(c) => s.first() == Some(c) && glob(&p[1..], &s[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        for (pattern, path, expected) in [
            ("*.xml", "libraries/wares.xml", true),
            ("*.xml", "libraries/wares.xml.gz", false),
            ("*.XSM", "assets/a.xsm", false), // Filter makes patterns lower case, see below
            ("libraries/*.xml", "libraries/wares.xml", true),
            ("libraries/*.xml", "libraries/a/wares.xml", false),
            ("libraries/**", "libraries/a/wares.xml", true),
            ("**/rooms/*", "assets/interiors/rooms/room.xml", true),
            ("**/rooms/*", "rooms/room.xml", true),
            ("room_0?.xml", "a/room_01.xml", true),
            ("docs/", "docs/a/b.txt", true),
            ("docs/", "a/docs/b.txt", false),
            ("**/docs/", "a/docs/b.txt", true),
        ] {
            assert_eq!(matches(pattern, path), expected, "{pattern} {path}");
        }
    }

    #[test]
    fn filter() {
        let mut filter = Filter::default();
        Filter::add(&mut filter.only, "*.XML, *.lua");
        Filter::add(&mut filter.skip, "ui/**");
        assert!(filter.accepts("MD/Setup.xml"));
        assert!(!filter.accepts("ui/menu.lua"));
        assert!(!filter.accepts("voice/1.ogg"));
    }
}

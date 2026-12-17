//! Reads archives. The format: a .cat file has one line "<path> <size> <timestamp> <md5>" for each file, and the .dat file has the contents one after the other.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const NO_HASH: &str = "00000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: String,
    pub size: u64,
    pub time: u64,
    pub hash: String,
    pub offset: u64,
}

impl Entry {
    /// A patch removes a file of an earlier catalog. An empty file has no hash either, but a timestamp.
    pub fn is_deletion(&self) -> bool {
        self.size == 0 && self.time == 0 && self.hash == NO_HASH
    }
}

pub struct Catalog {
    /// "01" or "extensions/ego_dlc_split/ext_01"
    pub name: String,
    pub dat: PathBuf,
    pub entries: Vec<Entry>,
}

impl Catalog {
    pub fn open(cat: &Path, name: String) -> Result<Catalog, String> {
        let text = fs::read_to_string(cat).map_err(|e| format!("{}: {e}", cat.display()))?;
        let entries = parse(&text).map_err(|e| format!("{}: {e}", cat.display()))?;
        let dat = cat.with_extension("dat");
        let size = fs::metadata(&dat).map_err(|e| format!("{}: {e}", dat.display()))?.len();
        let expected = entries.last().map_or(0, |e| e.offset + e.size);
        if size != expected {
            return Err(format!("{}: has {size} bytes, but the .cat file expects {expected}", dat.display()));
        }
        Ok(Catalog { name, dat, entries })
    }
}

pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let mut offset = 0u64;
    for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let wrong = || format!("line {} is not readable: {line}", i + 1);
        // from the right, because a path can contain spaces
        let mut parts = line.rsplitn(4, ' ');
        let (hash, time, size, path) = match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(h), Some(t), Some(s), Some(p)) => (h, t, s, p),
            _ => return Err(wrong()),
        };
        if hash.len() != 32 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(wrong());
        }
        let size: u64 = size.parse().map_err(|_| wrong())?;
        let time = time.parse().map_err(|_| wrong())?;
        let path = path.replace('\\', "/");
        // nothing outside of the output folder
        if path.contains(':') || path.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
            return Err(format!("line {}: the path is not safe: {path}", i + 1));
        }
        entries.push(Entry { path, size, time, hash: hash.to_lowercase(), offset });
        offset = offset.checked_add(size).ok_or_else(wrong)?;
    }
    Ok(entries)
}

/// Reads one file and compares it with its hash
pub fn read(dat: &mut File, entry: &Entry) -> Result<Vec<u8>, String> {
    let mut data = vec![0; entry.size as usize];
    dat.seek(SeekFrom::Start(entry.offset)).and_then(|_| dat.read_exact(&mut data)).map_err(|e| format!("{}: {e}", entry.path))?;
    if entry.hash != NO_HASH && format!("{:x}", md5::compute(&data)) != entry.hash {
        return Err(format!("{}: the content does not agree with its hash", entry.path));
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "d41d8cd98f00b204e9800998ecf8427e";

    #[test]
    fn lines() {
        let entries = parse(&format!("a b/c d.xml 10 5 {HASH}\nx.lua 3 6 {HASH}\ngone.xml 0 0 {NO_HASH}\nempty.xml 0 7 {NO_HASH}\n")).unwrap();
        assert_eq!((entries[0].path.as_str(), entries[0].size, entries[0].offset), ("a b/c d.xml", 10, 0));
        assert_eq!((entries[1].offset, entries[1].time), (10, 6));
        assert!(entries[2].is_deletion() && !entries[3].is_deletion());
    }

    #[test]
    fn wrong_lines() {
        for path in ["../x", "a/../x", "/etc/x", "C:/x", "..\\x", "a//x"] {
            assert!(parse(&format!("{path} 1 1 {HASH}")).is_err(), "{path}");
        }
        for line in ["x 1 1", "x a 1 d41d8cd98f00b204e9800998ecf8427e", "x 1 1 d41d8"] {
            assert!(parse(line).is_err(), "{line}");
        }
    }
}

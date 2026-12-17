//! Makes archives

use crate::catalog::NO_HASH;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The path in the archive, with /, and the file on the disk
pub type FileList = Vec<(String, PathBuf)>;

/// All files as (path with /, file), sorted. Hidden files and folders like .git are left out.
pub fn files(root: &Path) -> Result<FileList, String> {
    fn walk(folder: &Path, prefix: &str, found: &mut FileList) -> Result<(), String> {
        for entry in fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            let name = path.file_name().and_then(|n| n.to_str()).ok_or_else(|| format!("{}: the name is not UTF-8", path.display()))?;
            if name.starts_with('.') {
                continue;
            }
            let inner = format!("{prefix}{name}");
            if path.is_dir() {
                walk(&path, &format!("{inner}/"), found)?;
            } else {
                found.push((inner, path.clone()));
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    found.sort_by_key(|(path, _)| path.to_lowercase());
    if let Some(pair) = found.windows(2).find(|w| w[0].0.to_lowercase() == w[1].0.to_lowercase()) {
        return Err(format!("{} and {} are the same file for the game", pair[0].0, pair[1].0));
    }
    Ok(found)
}

/// Writes <cat> and the .dat file next to it. Returns the number of files and bytes.
pub fn write(files: &[(String, PathBuf)], cat: &Path, force: bool) -> Result<(usize, u64), String> {
    if cat.extension().is_none_or(|e| e != "cat") {
        return Err(format!("{}: the name must end with .cat", cat.display()));
    }
    if files.is_empty() {
        return Err("there are no files to pack".into());
    }
    let dat = cat.with_extension("dat");
    if !force && (cat.exists() || dat.exists()) {
        return Err(format!("{} exists already. Use --force to replace it", cat.display()));
    }
    // Complete files only: an error must not destroy the old ones
    let (new_cat, new_dat) = (cat.with_extension("cat.tmp"), cat.with_extension("dat.tmp"));
    let result = write_both(files, &new_cat, &new_dat)
        .and_then(|bytes| fs::rename(&new_dat, &dat).and_then(|_| fs::rename(&new_cat, cat)).map(|_| bytes).map_err(|e| format!("{}: {e}", cat.display())));
    if result.is_err() {
        let _ = fs::remove_file(&new_cat);
        let _ = fs::remove_file(&new_dat);
    }
    result.map(|bytes| (files.len(), bytes))
}

fn write_both(files: &[(String, PathBuf)], cat: &Path, dat: &Path) -> Result<u64, String> {
    let create = |path: &Path| File::create(path).map(BufWriter::new).map_err(|e| format!("{}: {e}", path.display()));
    let (mut cat_file, mut dat_file, mut bytes) = (create(cat)?, create(dat)?, 0);
    for (path, file) in files {
        let mut add = || -> std::io::Result<u64> {
            let data = fs::read(file)?;
            let time = fs::metadata(file)?.modified()?.duration_since(UNIX_EPOCH).map_or(1, |t| t.as_secs().max(1)); // 0 marks a deleted file
            let hash = if data.is_empty() { NO_HASH.into() } else { format!("{:x}", md5::compute(&data)) };
            dat_file.write_all(&data)?;
            writeln!(cat_file, "{path} {} {time} {hash}", data.len())?;
            Ok(data.len() as u64)
        };
        bytes += add().map_err(|e| format!("{}: {e}", file.display()))?;
    }
    cat_file.flush().and_then(|_| dat_file.flush()).map_err(|e| e.to_string())?;
    Ok(bytes)
}

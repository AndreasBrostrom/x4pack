//! Makes a packed mod, ready for the folder extensions of the game

use crate::config::Config;
use crate::glob::{self, Filter};
use crate::pack::{self, FileList};
use crate::{manifest, zip};
use std::fs;
use std::path::{Path, PathBuf};

/// Never in a mod
const SKIP: &str = "tests/**,tools/**,*.cat,*.dat";

/// Makes <out>/<id of the mod> with content.xml, the README, the license and the UI (ui.xml and ui/) as normal files, and everything else in ext_01.cat.
/// The configuration can leave out more files, or add normal files. With `make_zip`, also <out>/<id of the mod>.zip with this folder.
pub fn release(source: &Path, out: &Path, filter: Filter, config: &Config, make_zip: bool, force: bool) -> Result<String, String> {
    let id = manifest::id(source)?;
    let (target, zip_file) = (out.join(&id), out.join(format!("{id}.zip")));
    if target.canonicalize().ok().is_some_and(|t| Some(t) == source.canonicalize().ok()) {
        return Err("the output folder must not be the mod itself".into());
    }
    if make_zip && !force && zip_file.exists() {
        return Err(format!("{} exists already. Use --force to replace it", zip_file.display()));
    }

    let contents = Contents::of(source, filter, config, &[&target, &zip_file])?;
    fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
    let (count, bytes) = write_archive(&contents, &target.join("ext_01.cat"), force)?;
    copy(&contents.loose, &target)?;
    let mut summary = format!("{}: {count} files packed ({bytes} bytes), {} loose", target.display(), contents.loose.len());

    if make_zip {
        // only the files of this release, the folder can have older ones
        let mut files = contents.loose;
        if count > 0 {
            files.extend(["ext_01.cat", "ext_01.dat"].map(|name| (name.to_string(), target.join(name))));
        }
        files.iter_mut().for_each(|(path, _)| *path = format!("{id}/{path}"));
        let size = zip::write(&files, &zip_file)?;
        summary += &format!("\n{}: {} files ({size} bytes)", zip_file.display(), files.len());
    }
    Ok(summary)
}

/// The files of a mod
struct Contents {
    /// in ext_01.cat
    packed: FileList,
    /// next to it
    loose: FileList,
    has_ui: bool,
}

impl Contents {
    /// `results` are the files and folders that the release makes. The output folder can be in the mod: an earlier release does not belong in the new one.
    fn of(source: &Path, mut filter: Filter, config: &Config, results: &[&Path]) -> Result<Contents, String> {
        filter.ignore(&config.ignore);
        Filter::add(&mut filter.skip, SKIP);
        let more_loose: Vec<String> = config.loose.iter().map(|p| p.trim().to_lowercase()).collect();
        let old: Vec<PathBuf> = results.iter().filter_map(|p| p.canonicalize().ok()).collect();
        let is_old = |file: &Path| !old.is_empty() && file.canonicalize().is_ok_and(|f| old.iter().any(|o| f.starts_with(o)));

        let mut contents = Contents { packed: Vec::new(), loose: Vec::new(), has_ui: false };
        for (path, file) in pack::files(source)? {
            if config.is_config(&path, &file) || is_old(&file) {
                continue;
            }
            let lower = path.to_lowercase();
            let is_document = !lower.contains('/') && (lower.starts_with("readme") || lower.starts_with("license"));
            let is_ui = lower == "ui.xml" || lower.starts_with("ui/");
            let is_loose = is_document || is_ui || glob::any(&more_loose, &lower);
            // --only selects what to pack, --skip and ignore apply to everything but content.xml
            if lower == "content.xml" || (is_loose && !filter.skips(&path)) {
                contents.has_ui |= is_ui;
                contents.loose.push((path, file));
            } else if filter.accepts(&path) {
                contents.packed.push((path, file));
            }
        }
        Ok(contents)
    }
}

/// Returns the number of files and bytes. A mod can have only a UI, then there is no archive.
fn write_archive(contents: &Contents, cat: &Path, force: bool) -> Result<(usize, u64), String> {
    if !contents.packed.is_empty() || !contents.has_ui {
        return pack::write(&contents.packed, cat, force);
    }
    if cat.exists() {
        return Err(format!("{} exists, but there are no files to pack. Delete it first", cat.display()));
    }
    Ok((0, 0))
}

fn copy(files: &FileList, target: &Path) -> Result<(), String> {
    for (path, file) in files {
        let to = target.join(path);
        fs::create_dir_all(to.parent().unwrap_or(target)).and_then(|_| fs::copy(file, &to)).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(())
}

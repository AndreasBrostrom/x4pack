//! Finds the archives of the game or of a mod, and selects some of them (--from)

use crate::catalog::Catalog;
use std::fs;
use std::path::{Path, PathBuf};

/// Catalogs in the order in which the game loads them. `input` is the folder of the game, the folder of one mod, or one .cat file.
/// Only the extensions of Egosoft, or with `all_extensions` also the mods.
pub fn find(input: &Path, all_extensions: bool) -> Result<Vec<Catalog>, String> {
    if input.is_file() {
        let name = input.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        return Ok(vec![Catalog::open(input, name)?]);
    }
    let mut found = Vec::new();
    // the game has 01, a mod has subst_01 and ext_01
    for kind in ["", "subst_", "ext_"] {
        numbered(input, kind, "", &mut found)?;
    }
    let mut extensions: Vec<PathBuf> = match fs::read_dir(input.join("extensions")) {
        Ok(dir) => dir.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect(),
        Err(_) => Vec::new(),
    };
    extensions.sort();
    for folder in extensions {
        let id = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if all_extensions || id.starts_with("ego_dlc_") {
            for kind in ["subst_", "ext_"] {
                numbered(&folder, kind, &format!("extensions/{id}/"), &mut found)?;
            }
        }
    }
    if found.is_empty() {
        return Err(format!("{}: there are no catalogs. Give the folder of the game or of a mod, or a .cat file", input.display()));
    }
    Ok(found)
}

/// Only the archives with these names: "base" for the game without extensions, the folder of an extension (ego_dlc_ is optional), or one archive like "08".
pub fn select(catalogs: Vec<Catalog>, names: &[String]) -> Result<Vec<Catalog>, String> {
    let matches = |catalog: &Catalog, name: &str| {
        let full = catalog.name.to_lowercase();
        let extension = full.strip_prefix("extensions/").and_then(|n| n.split('/').next());
        full == name || extension.map_or(name == "base", |e| e == name || e.strip_prefix("ego_dlc_") == Some(name))
    };
    if let Some(unknown) = names.iter().find(|name| !catalogs.iter().any(|c| matches(c, name))) {
        let mut known: Vec<&str> = catalogs.iter().map(|c| c.name.split('/').nth(1).map_or("base", |e| e.strip_prefix("ego_dlc_").unwrap_or(e))).collect();
        known.dedup();
        return Err(format!("--from: there is no {unknown}. Possible: {}", known.join(", ")));
    }
    Ok(catalogs.into_iter().filter(|c| names.iter().any(|name| matches(c, name))).collect())
}

/// 01 to 99. Like the game, it stops at the first missing number.
fn numbered(folder: &Path, kind: &str, prefix: &str, found: &mut Vec<Catalog>) -> Result<(), String> {
    for number in 1..100 {
        let stem = format!("{kind}{number:02}");
        let cat = folder.join(format!("{stem}.cat"));
        if !cat.is_file() {
            break;
        }
        found.push(Catalog::open(&cat, format!("{prefix}{stem}"))?);
    }
    Ok(())
}

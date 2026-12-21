//! Removes old files from the output folder (--prune)

use crate::catalog::Catalog;
use crate::glob::Filter;
use crate::plan::plan;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Removes files that are not in the catalog anymore (a .dds file of a texture stays while the texture is there), only in the folders of the catalogs. Files that a filter leaves out stay.
pub fn prune(catalogs: &[Catalog], out: &Path) -> Result<usize, String> {
    let mut removed = 0;
    for catalog in catalogs {
        let folder = out.join(&catalog.name);
        let all = plan(std::slice::from_ref(catalog), &Filter::default(), false);
        // and the .dds files of the textures (--dds)
        let dds = all.iter().filter_map(|j| crate::unpack::dds_path(&j.path));
        let known: HashSet<PathBuf> = all.iter().map(|j| j.path.clone()).chain(dds).map(|p| same_file(&out.join(p))).collect();
        if folder.is_dir() {
            removed += prune_folder(&folder, &known).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
    }
    Ok(removed)
}

/// Windows does not distinguish upper and lower case: a file can have the spelling of an older version
fn same_file(path: &Path) -> PathBuf {
    if cfg!(windows) {
        path.to_string_lossy().to_lowercase().into()
    } else {
        path.into()
    }
}

fn prune_folder(folder: &Path, known: &HashSet<PathBuf>) -> std::io::Result<usize> {
    let mut removed = 0;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            removed += prune_folder(&entry.path(), known)?;
            let _ = fs::remove_dir(entry.path()); // only works if it is empty
        } else if !known.contains(&same_file(&entry.path())) {
            fs::remove_file(entry.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

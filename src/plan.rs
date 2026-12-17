//! Which files a command uses, and where they go in the output folder

use crate::catalog::{Catalog, Entry};
use crate::glob::Filter;
use std::collections::HashMap;

pub struct Job<'a> {
    pub catalog: &'a Catalog,
    pub entry: &'a Entry,
    /// in the output folder
    pub path: String,
}

/// One folder for each catalog, or everything in one tree like the game sees it
pub fn plan<'a>(catalogs: &'a [Catalog], filter: &Filter, merged: bool) -> Vec<Job<'a>> {
    let mut jobs: Vec<Job> = Vec::new();
    let mut known: HashMap<String, Option<usize>> = HashMap::new(); // path in lower case -> number of the job
    let mut folders: HashMap<String, String> = HashMap::new(); // lower case -> the first spelling
    for catalog in catalogs {
        let base = match (merged, catalog.name.rsplit_once('/')) {
            (false, _) => format!("{}/", catalog.name),
            // subst_* replaces files of the game, ext_* belongs to the extension
            (true, Some((folder, stem))) if !stem.starts_with("subst_") => format!("{folder}/"),
            _ => String::new(),
        };
        for entry in catalog.entries.iter().filter(|e| filter.accepts(&e.path)) {
            let mut path = format!("{base}{}", entry.path);
            if merged {
                path = same_folders(&path, &mut folders);
            }
            let slot = known.entry(path.to_lowercase()).or_default();
            if entry.is_deletion() {
                *slot = None;
                continue;
            }
            // a later file replaces an earlier one
            if let Some(number) = *slot {
                jobs[number] = Job { catalog, entry, path };
            } else {
                *slot = Some(jobs.len());
                jobs.push(Job { catalog, entry, path });
            }
        }
    }
    let mut keep = vec![false; jobs.len()];
    known.values().flatten().for_each(|&number| keep[number] = true);
    let mut keep = keep.into_iter();
    jobs.retain(|_| keep.next().unwrap_or(false));
    jobs
}

/// Only these files. A name is a path that list shows, like "08/libraries/wares.xml", or else the path in the archives: then each archive with this file counts.
pub fn select<'a>(jobs: Vec<Job<'a>>, names: &[String]) -> Result<Vec<Job<'a>>, String> {
    let lower: Vec<(String, String)> = jobs.iter().map(|j| (j.path.to_lowercase(), j.entry.path.to_lowercase())).collect();
    let mut keep = vec![false; jobs.len()];
    for name in names {
        let wanted = name.replace('\\', "/").to_lowercase();
        let shown = lower.iter().any(|(path, _)| *path == wanted);
        let mut found = false;
        for (number, (path, inner)) in lower.iter().enumerate() {
            if *(if shown { path } else { inner }) == wanted {
                keep[number] = true;
                found = true;
            }
        }
        if !found {
            return Err(format!("--file: there is no {name} in the selected files. See x4pack list"));
        }
    }
    Ok(jobs.into_iter().zip(keep).filter_map(|(job, keep)| keep.then_some(job)).collect())
}

/// The catalogs can write the same folder in different ways, for the game this is the same
fn same_folders(path: &str, folders: &mut HashMap<String, String>) -> String {
    let Some((folder, name)) = path.rsplit_once('/') else { return path.to_string() };
    let key = folder.to_lowercase();
    if !folders.contains_key(&key) {
        let spelling = same_folders(folder, folders);
        folders.insert(key.clone(), spelling);
    }
    format!("{}/{name}", folders[&key])
}

/// Size and path of each file
pub fn list(jobs: &[Job]) -> String {
    jobs.iter().map(|j| format!("{:>12}  {}\n", j.entry.size, j.path)).collect()
}

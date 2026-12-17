//! Writes the files of a plan, or only compares them with their hashes

use crate::catalog::read;
use crate::plan::Job;
use std::collections::HashSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

#[derive(Default)]
pub struct Summary {
    pub written: usize,
    pub unchanged: usize,
    pub bytes: u64,
    pub errors: Vec<String>,
}

/// Without `out`, the files are only compared with their hashes
pub fn run(jobs: &[Job], out: Option<&Path>, force: bool, threads: usize) -> Result<Summary, String> {
    if let Some(out) = out {
        let folders: HashSet<PathBuf> = jobs.iter().filter_map(|j| out.join(&j.path).parent().map(PathBuf::from)).collect();
        for folder in folders {
            fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
    }
    let next = AtomicUsize::new(0);
    let total = Mutex::new(Summary::default());
    const BATCH: usize = 64; // neighbours in the .dat file
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut summary = Summary::default();
                let mut open: Option<(&Path, File)> = None;
                loop {
                    let start = next.fetch_add(BATCH, Ordering::Relaxed);
                    if start >= jobs.len() {
                        break;
                    }
                    for job in &jobs[start..jobs.len().min(start + BATCH)] {
                        match one(job, out, force, &mut open) {
                            Ok(true) => {
                                summary.written += 1;
                                summary.bytes += job.entry.size;
                            }
                            Ok(false) => summary.unchanged += 1,
                            Err(e) => summary.errors.push(format!("{}: {e}", job.catalog.name)),
                        }
                    }
                }
                let mut total = total.lock().unwrap();
                total.written += summary.written;
                total.unchanged += summary.unchanged;
                total.bytes += summary.bytes;
                total.errors.append(&mut summary.errors);
            });
        }
    });
    Ok(total.into_inner().unwrap())
}

/// Returns false if the file is there already, with the same size and date
fn one<'a>(job: &Job<'a>, out: Option<&Path>, force: bool, open: &mut Option<(&'a Path, File)>) -> Result<bool, String> {
    let time = UNIX_EPOCH + Duration::from_secs(job.entry.time);
    let target = out.map(|out| out.join(&job.path));
    if let (Some(target), false) = (&target, force)
        && let Ok(old) = fs::symlink_metadata(target)
    {
        let seconds = old.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|t| t.as_secs());
        if old.is_file() && old.len() == job.entry.size && seconds == Some(job.entry.time) {
            return Ok(false);
        }
    }
    let dat = job.catalog.dat.as_path();
    if open.as_ref().map(|(path, _)| *path) != Some(dat) {
        *open = Some((dat, File::open(dat).map_err(|e| format!("{}: {e}", dat.display()))?));
    }
    let data = read(&mut open.as_mut().unwrap().1, job.entry)?;
    if let Some(target) = target {
        // The date comes last: if we are stopped before, the next run writes the file again
        let write = || -> std::io::Result<()> {
            fs::write(&target, &data)?;
            File::options().write(true).open(&target)?.set_modified(time)
        };
        write().map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(true)
}

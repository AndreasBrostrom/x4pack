//! Writes the files of a plan, or only compares them with their hashes

use crate::catalog::read;
use crate::plan::Job;
use flate2::read::MultiGzDecoder;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

#[derive(Default)]
pub struct Summary {
    pub written: usize,
    pub unchanged: usize,
    pub bytes: u64,
    /// .dds files from textures (--dds)
    pub textures: usize,
    pub errors: Vec<String>,
}

/// Without `out`, the files are only compared with their hashes. With `dds`, a texture `x.gz` also becomes `x.dds`.
pub fn run(jobs: &[Job], out: Option<&Path>, force: bool, dds: bool, threads: usize) -> Result<Summary, String> {
    if let Some(out) = out {
        let folders: HashSet<PathBuf> = jobs.iter().filter_map(|j| out.join(&j.path).parent().map(PathBuf::from)).collect();
        for folder in folders {
            fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
    }
    // a .dds file of the archive is not replaced by one from a texture
    let paths: HashSet<String> = if dds { jobs.iter().map(|j| j.path.to_lowercase()).collect() } else { HashSet::new() };
    let texture = |job: &Job| dds_path(&job.path).filter(|p| dds && out.is_some() && !paths.contains(&p.to_lowercase()));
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
                        match one(job, out, texture(job).as_deref(), force, &mut open) {
                            Ok((file, texture)) => {
                                if file {
                                    summary.written += 1;
                                    summary.bytes += job.entry.size;
                                } else {
                                    summary.unchanged += 1;
                                }
                                summary.textures += texture as usize;
                            }
                            Err(e) => summary.errors.push(format!("{}: {e}", job.catalog.name)),
                        }
                    }
                }
                let mut total = total.lock().unwrap();
                total.written += summary.written;
                total.unchanged += summary.unchanged;
                total.bytes += summary.bytes;
                total.textures += summary.textures;
                total.errors.append(&mut summary.errors);
            });
        }
    });
    Ok(total.into_inner().unwrap())
}

/// `x.gz` -> `x.dds`. The textures of the game are .dds files in gzip.
pub fn dds_path(path: &str) -> Option<String> {
    let stem = path.len().checked_sub(3).filter(|&n| path.is_char_boundary(n) && path[n..].eq_ignore_ascii_case(".gz"))?;
    Some(format!("{}.dds", &path[..stem]))
}

/// Whether the file, and the .dds file of a texture, were written. A file that is there already, with the same size and date, is not.
fn one<'a>(job: &Job<'a>, out: Option<&Path>, dds: Option<&str>, force: bool, open: &mut Option<(&'a Path, File)>) -> Result<(bool, bool), String> {
    let time = UNIX_EPOCH + Duration::from_secs(job.entry.time);
    let target = out.map(|out| out.join(&job.path));
    let dds = out.zip(dds).map(|(out, dds)| out.join(dds));
    let current = |path: &Option<PathBuf>, size: Option<u64>| {
        let Some(old) = path.as_ref().filter(|_| !force).and_then(|p| fs::symlink_metadata(p).ok()) else { return false };
        let seconds = old.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|t| t.as_secs());
        old.is_file() && size.is_none_or(|size| old.len() == size) && seconds == Some(job.entry.time)
    };
    let file_current = current(&target, Some(job.entry.size));
    // the size of the .dds file is only known after it is unpacked
    let dds = if current(&dds, None) { None } else { dds };
    if file_current && dds.is_none() {
        return Ok((false, false));
    }
    let data = {
        let dat = job.catalog.dat.as_path();
        if open.as_ref().map(|(path, _)| *path) != Some(dat) {
            *open = Some((dat, File::open(dat).map_err(|e| format!("{}: {e}", dat.display()))?));
        }
        read(&mut open.as_mut().unwrap().1, job.entry)?
    };
    // The date comes last: if we are stopped before, the next run writes the file again
    let write = |target: &Path, data: &[u8]| {
        let write = || -> std::io::Result<()> {
            fs::write(target, data)?;
            File::options().write(true).open(target)?.set_modified(time)
        };
        write().map_err(|e| format!("{}: {e}", target.display()))
    };
    if let Some(target) = target.as_ref().filter(|_| !file_current) {
        write(target, &data)?;
    }
    let mut texture = false;
    if let Some(dds) = dds {
        let mut image = Vec::new();
        // other .gz files stay as they are
        if MultiGzDecoder::new(data.as_slice()).read_to_end(&mut image).is_ok() && image.starts_with(b"DDS ") {
            write(&dds, &image)?;
            texture = true;
        }
    }
    Ok((!file_current, texture))
}

#[cfg(test)]
mod tests {
    #[test]
    fn dds_path() {
        assert_eq!(super::dds_path("assets/a_diff.gz").as_deref(), Some("assets/a_diff.dds"));
        assert_eq!(super::dds_path("A.GZ").as_deref(), Some("A.dds"));
        assert_eq!(super::dds_path("a.xml"), None);
        assert_eq!(super::dds_path("gz"), None);
        assert_eq!(super::dds_path("äz"), None);
    }
}

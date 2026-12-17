//! A .zip file of a packed mod, to give it to others

use ::zip::{write::SimpleFileOptions, CompressionMethod, DateTime, ZipWriter};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Writes the files (path in the .zip file, file) to `target`. Returns its size.
pub fn write(files: &[(String, PathBuf)], target: &Path) -> Result<u64, String> {
    // A complete file only: an error must not destroy the old one
    let mut new = target.as_os_str().to_owned();
    new.push(".tmp");
    let new = PathBuf::from(new);
    let result = write_all(files, &new)
        .and_then(|_| fs::rename(&new, target).and_then(|_| fs::metadata(target)).map_err(|e| format!("{}: {e}", target.display())));
    if result.is_err() {
        let _ = fs::remove_file(&new);
    }
    result.map(|data| data.len())
}

fn write_all(files: &[(String, PathBuf)], target: &Path) -> Result<(), String> {
    let wrong = |e: io::Error| format!("{}: {e}", target.display());
    let mut zip = ZipWriter::new(BufWriter::new(File::create(target).map_err(wrong)?));
    for (path, file) in files {
        let mut add = || -> io::Result<()> {
            let data = fs::metadata(file)?;
            let seconds = data.modified()?.duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
            let options = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .last_modified_time(date(seconds))
                .large_file(data.len() >= 0xF000_0000); // 4 GB is the limit of the old format, also for the compressed size
            zip.start_file(path.as_str(), options)?;
            io::copy(&mut BufReader::with_capacity(1 << 20, File::open(file)?), &mut zip).map(|_| ())
        };
        add().map_err(|e| format!("{}: {e}", file.display()))?;
    }
    zip.finish().map_err(io::Error::from).and_then(|mut file| io::Write::flush(&mut file)).map_err(wrong)
}

/// The date in UTC. The format starts at 1980, an older date becomes 1980-01-01.
fn date(seconds: u64) -> DateTime {
    let (days, rest) = (seconds / 86400, seconds % 86400);
    // days to a date, with years that start in March: then the leap day is the last day
    let shifted = days + 719_468;
    let (era, day_of_era) = (shifted / 146_097, shifted % 146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    u16::try_from(year)
        .ok()
        .and_then(|year| DateTime::from_date_and_time(year, month as u8, day as u8, (rest / 3600) as u8, (rest / 60 % 60) as u8, (rest % 60) as u8).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        for (seconds, expected) in [(0, "1980-01-01 00:00:00"), (951_782_400, "2000-02-29 00:00:00"), (1_735_689_598, "2024-12-31 23:59:58"), (1_772_323_200, "2026-03-01 00:00:00")] {
            assert_eq!(date(seconds).to_string(), expected);
        }
    }
}

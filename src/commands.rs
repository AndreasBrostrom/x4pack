//! One function for each command. They connect the other parts and print the result.

use crate::catalog::Catalog;
use crate::cli::{Command, Options};
use crate::config::Config;
use crate::glob::Filter;
use crate::plan::{self, Job};
use crate::{find, font, pack, prune, release, unpack};
use std::io::Write;
use std::path::Path;

pub fn run(options: &Options) -> Result<(), String> {
    match options.command {
        Command::Unpack => unpack(options),
        Command::List => list(options),
        Command::Archives => archives(options),
        Command::Verify => verify(options),
        Command::Pack => pack(options),
        Command::Release => release(options),
        Command::Font => font(options),
    }
}

fn unpack(options: &Options) -> Result<(), String> {
    let (catalogs, out) = (catalogs(options)?, options.output());
    read_files(options, &catalogs, Some(out))?;
    if options.prune {
        println!("{} old files removed", prune::prune(&catalogs, out)?);
    }
    Ok(())
}

fn verify(options: &Options) -> Result<(), String> {
    read_files(options, &catalogs(options)?, None)
}

fn list(options: &Options) -> Result<(), String> {
    let catalogs = catalogs(options)?;
    let text = plan::list(&jobs(options, &catalogs)?);
    let _ = std::io::stdout().write_all(text.as_bytes()); // an error if for example "head" has enough
    Ok(())
}

fn archives(options: &Options) -> Result<(), String> {
    for catalog in catalogs(options)? {
        let bytes = catalog.entries.iter().map(|e| e.size).sum();
        println!("{:<40}{:>8} files {:>10}", catalog.name, catalog.entries.len(), size(bytes));
    }
    Ok(())
}

fn pack(options: &Options) -> Result<(), String> {
    let config = Config::load(options.input(), options.config.as_deref())?;
    let mut filter = options.filter.clone();
    filter.ignore(&config.ignore);
    let mut files = pack::files(options.input())?;
    files.retain(|(path, file)| !config.is_config(path, file) && filter.accepts(path));
    let (count, bytes) = pack::write(&files, options.output(), options.force)?;
    println!("{count} files, {}", size(bytes));
    Ok(())
}

fn release(options: &Options) -> Result<(), String> {
    let config = Config::load(options.input(), options.config.as_deref())?;
    let summary = release::release(options.input(), options.output(), options.filter.clone(), &config, options.zip, options.force)?;
    println!("{summary}");
    Ok(())
}

fn font(options: &Options) -> Result<(), String> {
    let catalogs = catalogs(options)?;
    let all = plan::plan(&catalogs, &Filter::default(), true);
    let mut fonts = plan::plan(&catalogs, &options.filter, true);
    if !options.files.is_empty() {
        fonts = plan::select(fonts, &options.files)?;
    }
    for line in font::run(&fonts, &all, options.output(), options.force)? {
        println!("{line}");
    }
    Ok(())
}

/// The archives that the options select
fn catalogs(options: &Options) -> Result<Vec<Catalog>, String> {
    // a name in --from can also be a mod
    let catalogs = find::find(options.input(), options.all_extensions || !options.from.is_empty())?;
    if options.from.is_empty() { Ok(catalogs) } else { find::select(catalogs, &options.from) }
}

/// The files that the options select
fn jobs<'a>(options: &Options, catalogs: &'a [Catalog]) -> Result<Vec<Job<'a>>, String> {
    let jobs = plan::plan(catalogs, &options.filter, options.merged);
    if options.files.is_empty() { Ok(jobs) } else { plan::select(jobs, &options.files) }
}

/// Writes the files to `out`, or without `out` only compares them with their hashes
fn read_files(options: &Options, catalogs: &[Catalog], out: Option<&Path>) -> Result<(), String> {
    let jobs = jobs(options, catalogs)?;
    // More do not help: with 4 to 8, the disk is the limit
    let threads = options.threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get().min(8)));
    let summary = unpack::run(&jobs, out, options.force, options.dds, threads)?;
    let what = if out.is_some() { "written" } else { "correct" };
    println!("{} archives, {} files {what} ({}), {} unchanged", catalogs.len(), summary.written, size(summary.bytes), summary.unchanged);
    if options.dds {
        println!("{} textures written as .dds", summary.textures);
    }
    if summary.errors.is_empty() {
        return Ok(());
    }
    summary.errors.iter().take(20).for_each(|e| eprintln!("  {e}"));
    Err(format!("{} files have errors", summary.errors.len()))
}

fn size(bytes: u64) -> String {
    match bytes {
        0..1_000_000 => format!("{:.1} kB", bytes as f64 / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", bytes as f64 / 1e6),
        _ => format!("{:.1} GB", bytes as f64 / 1e9),
    }
}

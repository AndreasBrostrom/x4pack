//! The arguments of the program. A new option needs a line in `Command::rules`, in `parse`, and in help.txt.

use crate::glob::Filter;
use std::path::{Path, PathBuf};

pub const HELP: &str = include_str!("help.txt");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Unpack,
    List,
    Archives,
    Verify,
    Pack,
    Release,
    Font,
}

impl Command {
    fn from_name(name: &str) -> Option<Command> {
        Some(match name {
            "unpack" => Command::Unpack,
            "list" => Command::List,
            "archives" => Command::Archives,
            "verify" => Command::Verify,
            "pack" => Command::Pack,
            "release" => Command::Release,
            "font" => Command::Font,
            _ => return None,
        })
    }

    /// The number of paths, and the options. All commands also have --only and --skip.
    fn rules(self) -> (usize, &'static [&'static str]) {
        match self {
            Command::Unpack => (2, &["--from", "--file", "--threads", "--merged", "--prune", "--dds", "--all-extensions", "--force"]),
            Command::List => (1, &["--from", "--file", "--merged", "--all-extensions"]),
            Command::Archives => (1, &["--from", "--all-extensions"]),
            Command::Verify => (1, &["--from", "--file", "--threads", "--all-extensions"]),
            Command::Pack => (2, &["--config", "--force"]),
            Command::Release => (2, &["--config", "--zip", "--force"]),
            Command::Font => (2, &["--from", "--file", "--all-extensions", "--force"]),
        }
    }
}

pub struct Options {
    pub command: Command,
    /// As many as the command needs
    paths: Vec<PathBuf>,
    pub filter: Filter,
    pub from: Vec<String>,
    pub files: Vec<String>,
    pub threads: Option<usize>,
    pub config: Option<PathBuf>,
    pub merged: bool,
    pub prune: bool,
    pub dds: bool,
    pub all_extensions: bool,
    pub zip: bool,
    pub force: bool,
}

impl Options {
    fn new(command: Command) -> Options {
        Options {
            command,
            paths: Vec::new(),
            filter: Filter::default(),
            from: Vec::new(),
            files: Vec::new(),
            threads: None,
            config: None,
            merged: false,
            prune: false,
            dds: false,
            all_extensions: false,
            zip: false,
            force: false,
        }
    }

    pub fn input(&self) -> &Path {
        &self.paths[0]
    }

    /// Only for commands with two paths
    pub fn output(&self) -> &Path {
        &self.paths[1]
    }
}

/// `args` starts with the command
pub fn parse(args: &[String]) -> Result<Options, String> {
    let name = &args[0];
    let command = Command::from_name(name).ok_or_else(|| format!("unknown command {name}. See x4pack --help"))?;
    let (count, allowed) = command.rules();
    let mut options = Options::new(command);
    let mut args = args[1..].iter();
    while let Some(arg) = args.next() {
        let arg = arg.as_str();
        if !arg.starts_with("--") {
            options.paths.push(arg.into());
            continue;
        }
        let unknown = || format!("{arg} is not an option of this command. See x4pack --help");
        if !["--only", "--skip"].contains(&arg) && !allowed.contains(&arg) {
            return Err(unknown());
        }
        let mut value = |what: &str| args.next().ok_or_else(|| format!("{arg} needs {what}"));
        match arg {
            "--only" => Filter::add(&mut options.filter.only, value("patterns")?),
            "--skip" => Filter::add(&mut options.filter.skip, value("patterns")?),
            "--from" => Filter::add(&mut options.from, value("names")?),
            // no list with commas: a path can contain them
            "--file" => options.files.push(value("a path")?.clone()),
            "--config" => options.config = Some(value("a file")?.into()),
            "--threads" => {
                let what = "a number from 1 to 256";
                let number = value(what)?.parse().ok().filter(|n| (1..=256).contains(n));
                options.threads = Some(number.ok_or_else(|| format!("{arg} needs {what}"))?);
            }
            "--merged" => options.merged = true,
            "--prune" => options.prune = true,
            "--dds" => options.dds = true,
            "--all-extensions" => options.all_extensions = true,
            "--zip" => options.zip = true,
            "--force" => options.force = true,
            _ => return Err(unknown()),
        }
    }
    if options.paths.len() != count {
        return Err(format!("{name} needs {count} path(s). See x4pack --help"));
    }
    if options.merged && options.prune {
        return Err("--prune does not work with --merged".into());
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each option in `rules` must also be in `parse` and in the help
    #[test]
    fn all_options() {
        for name in ["unpack", "list", "archives", "verify", "pack", "release", "font"] {
            let (count, options) = Command::from_name(name).unwrap().rules();
            assert!(HELP.contains(&format!("  x4pack {name} ")), "{name}");
            for option in options.iter().chain(&["--only", "--skip"]) {
                let mut args: Vec<String> = [name, "in", "out"][..=count].iter().map(|a| a.to_string()).collect();
                args.push(option.to_string());
                if ["--only", "--skip", "--from", "--file", "--config", "--threads"].contains(option) {
                    assert!(parse(&args).is_err(), "{name} {option}");
                    args.push("1".into());
                }
                assert!(parse(&args).is_ok(), "{name} {option}");
                assert!(HELP.contains(&format!("\n  {option} ")), "{option}");
            }
        }
    }
}

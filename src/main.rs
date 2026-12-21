mod atlas;
mod catalog;
mod cli;
mod commands;
mod config;
mod find;
mod font;
mod glob;
mod manifest;
mod outline;
mod pack;
mod plan;
mod prune;
mod release;
mod ttf;
mod unpack;
mod zip;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{}", cli::HELP);
        return ExitCode::SUCCESS;
    }
    if args[0] == "--version" || args[0] == "-V" {
        println!("x4pack {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match cli::parse(&args).and_then(|options| commands::run(&options)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("x4pack: {message}");
            ExitCode::FAILURE
        }
    }
}

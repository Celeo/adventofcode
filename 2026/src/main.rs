//! Advent of Code 2023

#![deny(clippy::all, clippy::pedantic)]

use clap::Parser;
use log::{debug, error};
use std::{env, fs, process};

mod day01;
mod day02;

#[allow(clippy::type_complexity)]
const DAY_RESOLVER: &[(&str, fn(&str))] = &[
    ("day01a", day01::part_a::run),
    ("day01b", day01::part_b::run),
    ("day02a", day02::part_a::run),
    ("day02b", day02::part_b::run),
];

/// Advent of Code 2023
#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Day and part to run
    day_part: String,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

fn main() {
    let args = Args::parse();
    if args.debug {
        unsafe {
            env::set_var("RUST_LOG", "debug");
        }
    } else if env::var("RUST_LOG").is_err() {
        unsafe {
            env::set_var("RUST_LOG", "info");
        }
    }
    pretty_env_logger::init();
    debug!("CLI args: {args:?}");

    let day_fn = if args.day_part.starts_with("day") {
        args.day_part
    } else {
        format!("day{}", args.day_part)
    };
    if let Some(matching) = DAY_RESOLVER.iter().find(|&(name, _)| name == &day_fn) {
        let path = format!("src/{}/input.txt", &day_fn[..day_fn.len() - 1]);
        debug!("Loading {path}");
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                error!("Could not read input file: {e}");
                process::exit(1);
            }
        };
        debug!("Running {}", matching.0);
        matching.1(&text);
    } else {
        error!("Could not find matching function");
    }
}

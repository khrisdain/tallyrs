//! tallyrs FILE... : prints lines, words, chars and bytes for each file, then a total.
use std::{env, fs, process};

use tallyrs::{count, Counts};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("tallyrs {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.is_empty() {
        eprintln!("usage: tallyrs FILE...");
        process::exit(2);
    }
    let mut total = Counts::default();
    for path in &args {
        match fs::read_to_string(path) {
            Ok(text) => {
                let c = count(&text);
                println!(
                    "{:>7} {:>7} {:>7} {:>7} {path}",
                    c.lines, c.words, c.chars, c.bytes
                );
                total.add(c);
            }
            Err(e) => {
                eprintln!("tallyrs: {path}: {e}");
                process::exit(1);
            }
        }
    }
    if args.len() > 1 {
        println!(
            "{:>7} {:>7} {:>7} {:>7} total",
            total.lines, total.words, total.chars, total.bytes
        );
    }
}

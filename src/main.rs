mod types;
use std::env;
use std::error::Error;
use std::fs;
use types::FileStats;

fn count_file(filename: &str) -> Result<FileStats, Box<dyn Error>> {
    let contents = fs::read_to_string(filename)?;

    let lines = contents.lines().count();
    let words = contents.split_whitespace().count();
    let characters = contents.chars().count();

    Ok(FileStats {
        lines,
        words,
        characters,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo run -- <filename>");
        return Ok(());
    }

    let filename = &args[1];

    match count_file(filename) {
        Ok(stats) => {
            println!("File: {}", filename);
            println!("Lines: {}", stats.lines);
            println!("Words: {}", stats.words);
            println!("Characters: {}", stats.characters);
        }
        Err(e) => {
            println!("Error reading file: {}", e);
        }
    }

    Ok(())
}

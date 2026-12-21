use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    part_one(&contents)?;
    Ok(())
}

fn part_one(contents: &str) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}
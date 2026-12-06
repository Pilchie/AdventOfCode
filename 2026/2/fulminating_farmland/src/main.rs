use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Something went wrong reading the file");
    part_one(&contents)?;

    Ok(())
}

fn part_one(contents: &str) -> Result<(), Box<dyn std::error::Error>> {

    Ok(())
}



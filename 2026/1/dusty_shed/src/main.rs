use std::collections::HashMap;
use std::{env, fs, println};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Something went wrong reading the file");
    part_one(&contents)?;
    Ok(())
}

fn part_one(contents: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut map = HashMap::new();
    for (index, line) in contents.lines().enumerate() {
        match line.parse::<i32>() {
            Ok(v) => {
                let count = map.entry(v).or_insert(0);
                *count += 1;
            }
            Err(e) => {
                println!(
                    "Failed to parse line '{}' with value '{}', error: '{}'",
                    index + 1,
                    line,
                    e
                );
                return Err(Box::new(e).into());
            }
        }
    }
    let mut vals: Vec<_> = map.into_iter().collect();
    vals.sort_by_key(|&(_, v)| v);
    let res = vals[vals.len() - 3..]
        .into_iter()
        .map(|(k, _)| k)
        .product::<i32>();
    println!("{}", res);
    Ok(())
}

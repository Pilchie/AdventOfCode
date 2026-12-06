use std::{collections::HashMap, env, fmt, fs};

#[derive(Debug)]
struct Error {
    message: String
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {
}

impl Error {
    fn new(message: String) -> Self {
        Self { message }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Something went wrong reading the file");
    part_one(&contents)?;

    Ok(())
}

fn part_one(contents: &str) -> Result<(), Box<dyn std::error::Error>> {
    for line in contents.lines() {
        let parts = line.split_once(' ');
        match parts {
            Some((pattern, result)) => {
                let expected = result.parse::<usize>()?;
                let actual = distance(pattern);
                if actual != expected {
                    return Err(Box::new(Error::new(format!("Pattern: {}, expected {}, got {}", pattern, expected, actual))).into())
                } else {
                    println!("Pattern {} got distance {}", pattern, actual)
                }
            },
            None => {
                let actual = distance(line);
                println!("Pattern {} got distance {}", line, actual)
            }
        }
    }

    Ok(())
}

fn distance(pattern: &str) -> usize {
    let mut current = 0;

    let remainders = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    for waypoint in pattern.chars() {
        let mut offset = 1;
        while (current + offset) % remainders.len() != remainders[&waypoint] {
            offset += 1;
        }
        current += offset;
    }

    current
}



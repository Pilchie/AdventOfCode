use std::{env, fmt, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    part_one(&contents)?;
    part_two(&contents)?;
    Ok(())
}

fn part_one(barcodes: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut sum = 0;

    for code in barcodes.lines() {
        sum += instructions_for(code)?;
    }
    println!("Part One: The total number of instructions is {}", sum);

    Ok(())
}

fn part_two(barcode: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut merged = String::new();
    for line in barcode.lines() {
        merged.push_str(line);
    }

    println!(
        "Part Two: The total number of instructions is {} for {} char barcode",
        instructions_for(&merged)?,
        merged.len(),
    );
    Ok(())
}

fn instructions_for(barcode: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mut patterns = Vec::new();
    for c in barcode.chars() {
        patterns = generate_patterns(&patterns, c);
        for pattern in &patterns {
            //println!("Checking pattern: {:?}", pattern);
            if pattern_repeats(pattern, barcode) {
                return Ok(pattern.len());
            }
        }
    }

    Err(Box::new(Error::new(String::from("bad"))).into())
}

fn generate_patterns(patterns: &[Vec<char>], c: char) -> Vec<Vec<char>> {
    let mut res = Vec::new();

    if patterns.is_empty() {
        if c == '?' {
            for cc in "roygbv".chars() {
                res.push(vec![cc]);
            }
        } else {
            res.push(vec![c]);
        }
        return res;
    }

    if c == '?' {
        for cc in "roygbv".chars() {
            for p in patterns {
                let mut n = p.clone();
                n.push(cc);
                res.push(n);
            }
        }
    } else {
        res = patterns.to_vec();
        for i in 0..res.len() {
            res[i].push(c);
        }
    }

    res
}

fn pattern_repeats(pattern: &[char], barcode: &str) -> bool {
    for (i, bc) in barcode.chars().enumerate() {
        let pc = pattern[i % pattern.len()];
        if bc != pc && bc != '?' {
            return false;
        }
    }

    true
}

#[derive(Debug)]
struct Error {
    message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}

impl Error {
    fn new(message: String) -> Self {
        Self { message }
    }
}

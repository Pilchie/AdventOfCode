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
    for bi in 1..=barcode.len() {
        let candidate = &barcode[..bi];
        if candidate_matches(candidate, barcode) {
            return Ok(candidate.len());
        }
    }

    Err(Box::new(Error::new(String::from("No match found"))).into())
}

fn candidate_matches(candidate: &str, barcode: &str) -> bool {
    let mut s = 0;
    let mut candidate: Vec<_> = candidate.chars().collect();
    while s + candidate.len() < barcode.len() {
        for i in 0..candidate.len() {
            let cc = candidate[i];
            let bc = barcode.chars().nth(s + i).unwrap();
            if cc == '?' {
                if bc == '?' {
                    // Let both float.
                } else {
                    // Fix the pattern to this value
                    candidate[i] = bc;
                }
            } else {
                if cc == bc {
                    // Match, we're good.
                } else if bc == '?' {
                    // Can be filled with bc
                } else {
                    // There's a conflict.
                    return false;
                }
            }
        }
        s += candidate.len();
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

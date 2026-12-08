use std::{env, fmt, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    part_one(&contents)?;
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

fn instructions_for(barcode: &str) -> Result<usize, Box<dyn std::error::Error>> {
    for i in 1..=barcode.len() {
        for pattern in generate_patterns(&barcode[..i]) {
            if pattern_repeats(&pattern, barcode) {
                return Ok(pattern.len());
            }
        }
    }

    Err(Box::new(Error::new(String::from("bad"))).into())
}

fn generate_patterns(pattern: &str) -> Vec<Vec<char>> {
    let mut res = Vec::new();

    let fc = pattern.chars().nth(0).unwrap();
    if fc == '?' {
        for cc in "roygbv".chars() {
            res.push(vec![cc]);
        }
    } else {
        res.push(vec![fc]);
    }

    for pc in pattern.chars().skip(1) {
        let mut new = Vec::new();

        for pp in res {
            if pc == '?' {
                for cc in "roygbv".chars() {
                    let mut n = pp.clone();
                    n.push(cc);
                    new.push(n);
                }
            } else {
                let mut n = pp.clone();
                n.push(pc);
                new.push(n);
            }
        }

        res = new;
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

use std::{collections::HashSet, env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    let mut operations = vec![Operation::NoOp];
    operations.extend(Operation::parse_list(&contents)?);

    part_one(&operations)?;
    Ok(())
}

fn part_one(operations: &[Operation]) -> Result<(), Box<dyn std::error::Error>> {
    let mut vals = HashSet::new();
    for i in operations {
        for j in operations {
            for k in operations {
                let value = k.apply(j.apply(i.apply(0)?)?)?;
                vals.insert(value);
            }
        }
    }

    let sum: u32 = vals.into_iter().sum();
    println!("The sum of the combinatons is {}", sum);
    Ok(())
}

#[derive(Debug)]
enum Operation<'a> {
    Digit(u32),
    Mul(u32),
    Div(u32),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
    NoOp,
}

impl<'a> Operation<'a> {
    fn parse_list(input: &str) -> Result<Vec<Operation>, Box<dyn std::error::Error>> {
        let sections: Vec<_> = input.split(' ').collect();
        let mut res = Vec::new();
        for s in sections {
            if s.len() < 3 || &s[..1] != "[" || &s[s.len() - 1..] != "]" {
                return Err(Error::new(format!("Malformed section: '{}'", s)));
            }

            let s = &s[1..s.len() - 1];

            if let Ok(op) = match s.len() {
                1 => Ok(Operation::Digit(s.parse::<u32>()?)),
                2 => match &s[..1] {
                    "*" => Ok(Operation::Mul(s[1..].parse::<u32>()?)),
                    "/" => Ok(Operation::Div(s[1..].parse::<u32>()?)),
                    _ => Err(Error::new(format!("Unexpected pattern: {}", s))),
                },
                3 => {
                    if s == "oct" {
                        Ok(Operation::Octal)
                    } else {
                        Err(Error::new(format!("Unexpected pattern: {}", s)))
                    }
                }
                4 => {
                    if s == "bksp" {
                        Ok(Operation::Backspace)
                    } else {
                        match &s[1..s.len() - 1] {
                            "->" => Ok(Operation::Replace(&s[..1], &s[s.len() - 1..])),
                            _ => Err(Error::new(format!("Unexpected pattern: {}", s))),
                        }
                    }
                },
                _ => Err(Error::new(format!("Unexpected pattern: {}", s)))
            } {
                res.push(op);
            }
        }
        Ok(res)
    }

    fn apply(&self, input: u32) -> Result<u32, Box<dyn std::error::Error>> {
        match self {
            Operation::Digit(v) => {
                if input == 0 {
                    Ok(*v)
                } else {
                    Ok(input * 10 + v)
                }
            }
            Operation::Mul(v) => Ok(input * v),
            Operation::Div(v) => Ok(input / v),
            Operation::Replace(c1, c2) => {
                let s = input.to_string().replace(*c1, &c2.to_string());
                s.parse::<u32>().map_err(|e| Box::new(e).into())
            }
            Operation::Octal => {
                let s = format!("{:o}", input);
                s.parse::<u32>().map_err(|e| Box::new(e).into())
            }
            Operation::Backspace => Ok(input / 10),
            Operation::NoOp => Ok(input),
        }
    }
}

#[derive(Debug)]
struct Error {
    message: String,
}

impl Error {
    fn new(message: String) -> Box<dyn std::error::Error> {
        Box::new(Self { message }).into()
    }
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

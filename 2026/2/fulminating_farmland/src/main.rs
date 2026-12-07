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
    part_two(&contents)?;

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

fn part_two(pattern: &str) -> Result<(), Box<dyn std::error::Error>> {
    let distances_between = HashMap::from([
        (('r', 'o'), 1),
        (('r', 'y'), 2),
        (('r', 'g'), 3),
        (('r', 'b'), 4),
        (('r', 'v'), 5),
        (('r', 'r'), 6),

        (('o', 'y'), 1),
        (('o', 'g'), 2),
        (('o', 'b'), 3),
        (('o', 'v'), 4),
        (('o', 'r'), 5),
        (('o', 'o'), 6),

        (('y', 'g'), 1),
        (('y', 'b'), 2),
        (('y', 'v'), 3),
        (('y', 'r'), 4),
        (('y', 'o'), 5),
        (('y', 'y'), 6),

        (('g', 'b'), 1),
        (('g', 'v'), 2),
        (('g', 'r'), 3),
        (('g', 'o'), 4),
        (('g', 'y'), 5),
        (('g', 'g'), 6),

        (('b', 'v'), 1),
        (('b', 'r'), 2),
        (('b', 'o'), 3),
        (('b', 'y'), 4),
        (('b', 'g'), 5),
        (('b', 'b'), 6),

        (('v', 'r'), 1),
        (('v', 'o'), 2),
        (('v', 'y'), 3),
        (('v', 'g'), 4),
        (('v', 'b'), 5),
        (('v', 'v'), 6),
    ]);

    for line in pattern.lines() {
        let chars: Vec<_> = line.chars().collect();
        let res = part_two_rec(&chars, 'r', &distances_between)?;
        println!("for pattern {}, distance is {}", line, res)
    }

    Ok(())
}

fn part_two_rec(pattern: &[char], current: char, distances_between: &HashMap<(char, char), usize>) -> Result<usize, Box<dyn std::error::Error>>
{
    if pattern.len() == 0 { 
        return Ok(0);
    }

    if pattern.iter().any(|c| *c == current) {
        let rest: Vec<_> = pattern.iter().filter(|c| *c != &current).cloned().collect();
        let res = 6 * pattern.iter().filter(|c| *c == &current).count() + part_two_rec(
            &rest, current, distances_between)?;
        return Ok(res);
    } else {
        let next = "roygbv".chars().filter(|c| pattern.contains(c)).max_by_key(|c| distances_between[&(current, *c)]).unwrap();
        let mut sorted: Vec<char> = pattern.to_vec();
        sorted.sort();
        for (i, x) in sorted.iter().enumerate() {
            if x == &next {
                let mut rest = sorted[..i].to_vec();
                rest.extend_from_slice(&sorted[i+1..]);
                return Ok(distances_between[&(current, next)] + part_two_rec(&rest, next, distances_between)?);
            }
        }
        
        return Err(Box::new(Error::new(String::from("Couldn't get rest of slice").into())));
    }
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



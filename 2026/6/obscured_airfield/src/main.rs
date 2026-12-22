use std::{
    collections::{HashMap, HashSet, VecDeque}, env, fs,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    let mut nodes = HashMap::new();
    for line in contents.lines() {
        let (p1, rest) = line
            .split_once('-')
            .ok_or(Error::new(format!("Invalid input {line}")))?;
        for p2 in rest.split(',') {
            let p1 = p1.parse::<u16>()?;
            let p2 = p2.parse::<u16>()?;
            let e1 = nodes.entry(p1).or_insert(Vec::new());
            e1.push(p2);
            let e2 = nodes.entry(p2).or_default();
            e2.push(p1);
        }
    }
    part_one(&nodes)?;
    Ok(())
}

fn part_one(nodes: &HashMap<u16, Vec<u16>>) -> Result<(), Box<dyn std::error::Error>> {
    let corners: Vec<_> = nodes
        .iter()
        .filter_map(|n| if n.1.len() == 2 { Some(*n.0) } else { None })
        .collect();

    let mut distance_maps = HashMap::new();
    for corner in corners {
        let mut length_to = HashMap::new();
        length_to.insert(corner, 0);
        let mut to_visit = VecDeque::new();
        to_visit.push_back(corner);
        while !to_visit.is_empty() {
            let cur = to_visit.pop_front().expect("We just checked is_empty");
            let cur_len: usize = length_to[&cur];
            for d in &nodes[&cur] {
                if !length_to.contains_key(d) || length_to[d] > cur_len + 1 {
                    length_to.insert(*d, cur_len + 1);
                    to_visit.push_back(*d);
                }
            }
        }
        distance_maps.insert(corner, length_to);
    }

    for n in nodes {
        let distances: HashSet<_> = distance_maps.values().map(|lt| lt[n.0]).collect();
        if distances.len() == 1 {
            println!("Center node is {}", n.0);
            return Ok(());
        }
        
    }

    Err(Error::new("Didn't find a center".to_string()))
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

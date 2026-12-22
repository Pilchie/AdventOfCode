use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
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
    let corners: Vec<_> = nodes
        .iter()
        .filter_map(|n| if n.1.len() == 2 { Some(*n.0) } else { None })
        .collect();

    let mut distance_maps = HashMap::new();
    for corner in &corners {
        let mut length_to = HashMap::new();
        length_to.insert(corner, 0);
        let mut to_visit = VecDeque::new();
        to_visit.push_back(corner);
        while !to_visit.is_empty() {
            let cur = to_visit.pop_front().expect("We just checked is_empty");
            let cur_len: usize = length_to[&cur];
            for d in &nodes[&cur] {
                if !length_to.contains_key(d) || length_to[d] > cur_len + 1 {
                    length_to.insert(d, cur_len + 1);
                    to_visit.push_back(d);
                }
            }
        }
        distance_maps.insert(corner, length_to);
    }
    part_one(&nodes, &distance_maps)?;

    let (target, fixed) = match args[1].starts_with("test") {
        true => (7, vec![(11, 20), (10, 22), (12, 20)]),
        false => (2026, vec![(47, 30), (29, 59), (56, 35)]),
    };
    part_two(&nodes, &corners, &distance_maps, &fixed, target)?;
    Ok(())
}

fn part_one(
    nodes: &HashMap<u16, Vec<u16>>,
    distance_maps: &HashMap<&u16, HashMap<&u16, usize>>,
) -> Result<(), Box<dyn std::error::Error>> {
    for n in nodes {
        let distances: HashSet<_> = distance_maps.values().map(|lt| lt[n.0]).collect();
        if distances.len() == 1 {
            println!("Part 1: Center node is {}", n.0);
            return Ok(());
        }
    }

    Err(Error::new("Didn't find a center".to_string()))
}

fn part_two(
    nodes: &HashMap<u16, Vec<u16>>,
    corners: &[u16],
    distance_maps: &HashMap<&u16, HashMap<&u16, usize>>,
    fixed: &[(i32, i32)],
    target: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    for pinned_corner in corners {
        for x_corner in corners {
            if x_corner == pinned_corner {
                continue;
            }

            for y_corner in corners {
                if y_corner == pinned_corner || x_corner == y_corner {
                    continue;
                }

                if distance_maps[pinned_corner][x_corner] != distance_maps[pinned_corner][y_corner]
                {
                    continue;
                }

                let pinned = pin_coords(pinned_corner, x_corner, y_corner, nodes, distance_maps);
                let delta = (fixed[0].0 - pinned[&1].0, fixed[0].1 - pinned[&1].1);

                if pinned[&2].0 + delta.0 == fixed[1].0
                    && pinned[&2].1 + delta.1 == fixed[1].1
                    && pinned[&3].0 + delta.0 == fixed[2].0
                    && pinned[&3].1 + delta.1 == fixed[2].1
                {
                    println!(
                        "Part 2: coordinates of node {target} are: ({}, {})",
                        pinned[&target].0 + delta.0,
                        pinned[&target].1 + delta.1
                    );
                    return Ok(());
                }
            }
        }
    }

    Err(Error::new("Couldn't find a match!".to_string()))
}

fn pin_coords(
    pinned: &u16,
    xcorner: &u16,
    ycorner: &u16,
    nodes: &HashMap<u16, Vec<u16>>,
    distance_maps: &HashMap<&u16, HashMap<&u16, usize>>,
) -> HashMap<u16, (i32, i32)> {
    println!("Pinning from for pinned: {pinned}, xcorner: {xcorner}, ycorner: {ycorner}");

    let width = distance_maps[pinned][xcorner] as i32;
    let height = distance_maps[pinned][ycorner] as i32;

    let mut res = HashMap::new();
    let mut cur = pinned;

    for y in 0..=height {
        let y0 = cur;
        for x in 0..=width {
            if res.contains_key(cur) {
                continue;
            }
            res.insert(*cur, (x as i32, y as i32));

            for n in &nodes[cur] {
                if distance_maps[pinned][n] == (x + y + 1) as usize
                    && distance_maps[xcorner][n] == ((width - x - 1) + y) as usize
                {
                    cur = n;
                }
            }
        }

        for n in &nodes[y0] {
            if distance_maps[pinned][n] == (y + 1) as usize
                && distance_maps[ycorner][n] == (height - y - 1) as usize
            {
                cur = n;
            }
        }
    }

    res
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

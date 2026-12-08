use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    let grid = Grid::parse(&contents);

    part_one(&grid);
    part_two(&grid);
    Ok(())
}

fn part_one(grid: &Grid) {
    let mut count = 0;

    for row in 0..grid.rows.len() - 1 {
        for col in 0..grid.rows[row].len() - 1 {
            if grid.rows[row][col] == '#' {
                for col2 in col + 1..grid.rows[row].len() {
                    if grid.rows[row][col2] == '#' {
                        let diff = col2 - col;
                        if row + diff < grid.rows.len() {
                            if grid.rows[row + diff][col] == '#'
                                && grid.rows[row + diff][col2] == '#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("Part one: There are {} squares", count);
}

fn part_two(grid: &Grid) {
    let mut count = 0;
    for row in 0..grid.rows.len() - 1 {
        for col in 0..grid.rows[row].len() - 1 {
            count += squares_at(row as i32, col as i32, grid);
        }
    }

    println!("Part two: There are {} squares", count);
}

fn squares_at(tlr: i32, tlc: i32, grid: &Grid) -> usize {
    if grid.at(tlr, tlc) != '#' {
        return 0;
    }

    let mut count = 0;

    for dim in 1..grid.width() {
        for rotate in 0..dim {
            let delta = dim - rotate;
            let trr = tlr + rotate;
            let trc = tlc + delta;

            let blr = tlr + delta;
            let blc = tlc - rotate;

            let brr = trr + delta;
            let brc = trc - rotate;

            // println!("dim {}, rotate {}", dim, rotate);
            // println!("Checking ({},{}) - ({},{})", tlc, tlr, trc, trr);
            // println!("         ({},{}) - ({},{})", blc, blr, brc, brr);

            if grid.at(trr, trc) == '#' && grid.at(blr, blc) == '#' && grid.at(brr, brc) == '#' {
                count += 1;
            }
        }
    }
    count
}

struct Grid {
    rows: Vec<Vec<char>>,
}

impl Grid {
    fn parse(map: &str) -> Self {
        let mut rows = Vec::new();
        for line in map.lines() {
            let mut row = Vec::new();
            for c in line.chars() {
                row.push(c);
            }
            rows.push(row);
        }
        Self { rows }
    }

    fn at(&self, row: i32, col: i32) -> char {
        if row < 0 || col < 0 {
            return '.';
        }

        if row as usize >= self.rows.len() || col as usize >= self.rows[row as usize].len() {
            return '.';
        }

        self.rows[row as usize][col as usize]
    }

    fn width(&self) -> i32 {
        self.rows[0].len() as i32
    }
}

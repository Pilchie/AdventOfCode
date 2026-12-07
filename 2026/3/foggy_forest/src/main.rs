use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let contents = fs::read_to_string(&args[1])?;

    let grid = Grid::parse(&contents);

    part_one(&grid);
    Ok(())
}

fn part_one(grid: &Grid) {
    let mut count = 0;

    for row in 0..grid.rows.len() - 1 {
        for col in 0..grid.rows[row].len() - 1 {
            if grid.rows[row][col] == '#' {
                for col2 in col+1..grid.rows[row].len() {
                    if grid.rows[row][col2] == '#' {
                        let diff = col2 - col;
                        if row + diff < grid.rows.len() {
                            if grid.rows[row+diff][col] == '#' && grid.rows[row+diff][col2] == '#' {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("There are {} squares", count);
}

struct Grid {
    rows: Vec<Vec<char>>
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
}

use std::fs;
use std::io::BufReader;
use std::io::prelude::*;
use std::path::PathBuf;

use clap::Parser;

/// AOC 2026 Day 3 CLI
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the puzzle input
    #[arg(index = 1)]
    file: PathBuf,

    /// Whether to display the grid in the terminal
    #[arg(short, long, default_value_t = false)]
    display: bool,

    /// Whether to include rotation in the grid search
    #[arg(short, long, default_value_t = false)]
    with_rotation: bool,
}

const TREE: u8 = '#' as u8;
const GROUND: u8 = '.' as u8;

/// Simple matrix type to
#[derive(Debug, Default)]
struct Grid<T> {
    data: Vec<T>,
    height: usize,
    width: usize,
}

impl<T: Default + Clone> Grid<T> {
    fn empty(height: usize, width: usize) -> Self {
        Self::fill(height, width, Default::default())
    }

    fn fill(height: usize, width: usize, value: T) -> Self {
        let length = height * width;

        // let default_value: T = Default::default();
        let data = vec![value; length];

        Self {
            data,
            height,
            width,
        }
    }

    fn new(height: usize, width: usize, data: Vec<T>) -> Self {
        assert!(data.len() == height * width);

        Self {
            data,
            height,
            width,
        }
    }

    fn get(&self, y: usize, x: usize) -> Option<&T> {
        let index = self.index(y, x);

        if index < self.width * self.height {
            Some(&self.data[index])
        } else {
            None
        }
    }

    fn index(&self, y: usize, x: usize) -> usize {
        x + self.width * y
    }
}

fn read(filename: PathBuf) -> Grid<u8> {
    let file = fs::File::open(filename).expect("file should exist");
    let reader = BufReader::new(file);

    let mut lines = reader.lines().peekable();
    let width = lines.peek().unwrap().as_ref().unwrap().len();

    let mut data: Vec<u8> = Vec::new();
    let mut height = 0;
    while let Some(Ok(line)) = lines.next() {
        data.extend_from_slice(line.as_bytes());
        height += 1;
    }

    Grid::new(height, width, data)
}

fn print_grid(grid: &Grid<u8>) {
    for y in 0..grid.height {
        for x in 0..grid.width {
            let value = match grid.get(y, x) {
                Some(val) => char::from(*val),
                None => '?',
            };
            print!("[{}]", value);
        }
        println!("");
    }
}

fn count_grid_aligned_squares(grid: Grid<u8>) -> u32 {
    let mut square_counter = 0;

    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(y, x) == Some(&TREE) {
                // First find a potential corner of the square
                for sub_x in (x + 1)..grid.width {
                    if grid.get(y, sub_x) == Some(&TREE) {
                        let distance = sub_x - x;

                        // Check if the other two corners at (x, y + d) and (x + d, y + d) have trees
                        if grid.get(y + distance, x) == Some(&TREE)
                            && grid.get(y + distance, x + distance) == Some(&TREE)
                        {
                            square_counter += 1;
                        }
                    }
                }
            }
        }
    }

    square_counter
}

fn count_all_squares(grid: Grid<u8>) -> u32 {
    let mut square_counter = 0;

    // Top-level search: find the starting (left-hand) corner
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(y, x) == Some(&TREE) {
                println!("found a tree at (y, x) = ({}, {})", y, x);
                // Sub-grid search: find the next corner of the square
                for sub_y in y..grid.height {
                    for sub_x in (x + 1)..grid.width {
                        if grid.get(sub_y, sub_x) == Some(&TREE) {
                            let dy = sub_y - y;
                            let dx = sub_x - x;

                            let has_3rd_corner = if x as i32 - dy as i32 >= 0 {
                                grid.get(y + dx, x - dy) == Some(&TREE)
                            } else {
                                false
                            };

                            let has_4th_corner = if sub_x as i32 - dy as i32 >= 0 {
                                grid.get(sub_y + dx, sub_x - dy) == Some(&TREE)
                            } else {
                                false
                            };

                            // Validate the remaining two corners
                            if has_3rd_corner && has_4th_corner {
                                square_counter += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    square_counter
}

fn main() {
    let args = Args::parse();

    let grid = read(args.file);

    if args.display {
        print_grid(&grid);
    }

    let count = if args.with_rotation {
        count_all_squares(grid)
    } else {
        count_grid_aligned_squares(grid)
    };

    println!("\nfound {} square groups of trees", count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_grid() {
        let mat: Grid<i32> = Grid::empty(3, 3);

        assert_eq!(mat.get(1, 1), Some(&0));
    }

    #[test]
    fn create_filled_grid() {
        let mat: Grid<i32> = Grid::fill(3, 3, 10);

        assert_eq!(mat.get(1, 1), Some(&10));
    }
}

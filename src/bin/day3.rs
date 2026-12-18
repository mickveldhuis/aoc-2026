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

    fn set(&mut self, y: usize, x: usize, value: T) {
        let index = self.index(y, x);

        self.data[index] = value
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
    println!("width = {}", width);

    let mut data: Vec<u8> = Vec::new();
    let mut height = 0;
    while let Some(Ok(line)) = lines.next() {
        // let new_line: Vec<char> = line.chars().collect();
        data.extend_from_slice(line.as_bytes());
        height += 1;
    }

    Grid::new(height, width, data)
}

fn count_squares(grid: Grid<u8>) -> u32 {
    let mut square_counter = 0;

    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(y, x) == &TREE {
                let mut maybe_distance: Option<usize> = None;

                // First find a potential corner of the square
                for sub_x in (x + 1)..grid.width {
                    if grid.get(y, sub_x) == &TREE {
                        maybe_distance = Some(sub_x - x);
                        break;
                    }
                }

                // Check if the other two corners at (x, y + d) and (x + d, y + d) have trees
                if let Some(distance) = maybe_distance {
                    println!("distance = {}", distance);
                    if grid.get(y + distance, x) == &TREE
                        && grid.get(y + distance, x + distance) == &TREE
                    {
                        square_counter += 1;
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

    // for y in 0..grid.height {
    //     for x in 0..grid.width {
    //         print!("[{}]", grid.get(y, x));
    //     }
    //     println!("");
    // }

    let count = count_squares(grid);

    println!("number of trees aranged in squares = {}", count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_grid() {
        let mat: Grid<i32> = Grid::empty(3, 3);

        assert_eq!(mat.get(1, 1), &0);
    }

    #[test]
    fn create_filled_grid() {
        let mat: Grid<i32> = Grid::fill(3, 3, 10);

        assert_eq!(mat.get(1, 1), &10);
    }

    #[test]
    fn overwrite_grid() {
        let mut mat: Grid<i32> = Grid::empty(2, 3);
        mat.set(0, 2, 200);
        assert_ne!(mat.get(0, 0), mat.get(0, 2));
        assert_eq!(mat.get(0, 2), &200);
    }
}

use std::fs;
use std::path::PathBuf;

use clap::Parser;

/// AOC 2026 Day 2 CLI
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the puzzle input
    #[arg(index = 1)]
    file: PathBuf,
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = &'static str;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err("Waypoint only accepts: r, o, y, g, b, v."),
        }
    }
}

impl Waypoint {
    fn distance(&self, target: &Waypoint) -> i32 {
        let current = *self as i32;
        let next = *target as i32;

        let n = 6; // number of waypoints
        if current != next {
            (next - current).rem_euclid(n)
        } else {
            n
        }
    }
}

fn parse_program(program: String) -> Vec<Waypoint> {
    let instructions = program.trim().chars();

    let mut program = Vec::new();
    for instruction in instructions {
        program.push(Waypoint::try_from(instruction).unwrap());
    }
    program
}

fn execute_program(program: Vec<Waypoint>) -> i32 {
    let mut current = Waypoint::Red;

    let mut dist = 0;
    for instruction in program.iter() {
        let instruction_distance = current.distance(&instruction);

        dist += instruction_distance;

        current = *instruction;
    }

    dist
}

fn main() {
    let args = Args::parse();

    let program = parse_program(fs::read_to_string(args.file).expect("file should exist"));
    let distance = execute_program(program);
    println!("the robot travelled a distance of {}", distance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_waypoint() {
        assert_eq!(Waypoint::try_from('r').unwrap(), Waypoint::Red);
    }

    #[test]
    fn test_obbvb() {
        let program = parse_program("obbvb".to_string());
        let distance = execute_program(program);
        assert_eq!(distance, 16);
    }

    #[test]
    fn test_roygbv() {
        let program = parse_program("roygbv".to_string());
        let distance = execute_program(program);
        assert_eq!(distance, 11);
    }

    #[test]
    fn test_vbgyor() {
        let program = parse_program("vbgyor".to_string());
        let distance = execute_program(program);
        assert_eq!(distance, 30);
    }

    #[test]
    fn test_vvvvvv() {
        let program = parse_program("vvvvvv".to_string());
        let distance = execute_program(program);
        assert_eq!(distance, 35);
    }
}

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

    /// Whether to reorder or not
    #[arg(short, long, default_value_t = false)]
    reorder: bool,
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
    fn distance_to(&self, target: &Waypoint) -> i32 {
        let current = *self as i32;
        let next = *target as i32;

        let n = 6; // number of waypoints
        if current != next {
            (next - current).rem_euclid(n)
        } else {
            n
        }
    }

    fn distance_from(&self, origin: &Waypoint) -> i32 {
        let current = *origin as i32;
        let next = *self as i32;

        let n = 6; // number of waypoints
        if current != next {
            (next - current).rem_euclid(n)
        } else {
            n
        }
    }
}

fn parse(program: String) -> Vec<Waypoint> {
    let instructions = program.trim().chars();

    let mut program = Vec::new();
    for instruction in instructions {
        program.push(Waypoint::try_from(instruction).unwrap());
    }
    program
}

fn reorder(mut program: Vec<Waypoint>) -> Vec<Waypoint> {
    let mut current = Waypoint::Red;

    let mut reordered_program = Vec::new();
    while !program.is_empty() {
        // 1. find waypoint with largest distance to the (current) origin
        let max_index = program
            .iter()
            .map(|w| w.distance_from(&current)) // convert the program instructions to distances from the origin
            .enumerate()
            .max_by_key(|(_, dist)| *dist) // need to deref the &&i32 at least once
            .map(|(index, _)| index)
            .expect("non-empty vector, should have a maximum value");

        current = program.remove(max_index);

        reordered_program.push(current);
    }

    reordered_program
}

fn execute(program: Vec<Waypoint>) -> i32 {
    let mut current = Waypoint::Red;

    let mut dist = 0;
    for instruction in program.iter() {
        let instruction_distance = current.distance_to(&instruction);

        dist += instruction_distance;

        current = *instruction;
    }

    dist
}

fn main() {
    let args = Args::parse();

    let mut program = parse(fs::read_to_string(args.file).expect("file should exist"));

    if args.reorder {
        program = reorder(program);
    }

    let distance = execute(program);
    println!("the robot travelled a distance of {}", distance);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::iter::zip;

    #[test]
    fn create_waypoint() {
        assert_eq!(Waypoint::try_from('r').unwrap(), Waypoint::Red);
    }

    #[test]
    fn test_obbvb() {
        let program = parse("obbvb".to_string());
        let distance = execute(program);
        assert_eq!(distance, 16);
    }

    #[test]
    fn test_roygbv() {
        let program = parse("roygbv".to_string());
        let distance = execute(program);
        assert_eq!(distance, 11);
    }

    #[test]
    fn test_vbgyor() {
        let program = parse("vbgyor".to_string());
        let distance = execute(program);
        assert_eq!(distance, 30);
    }

    #[test]
    fn test_vvvvvv() {
        let program = parse("vvvvvv".to_string());
        let distance = execute(program);
        assert_eq!(distance, 35);
    }

    #[test]
    fn test_argmax() {
        let program = parse("obbvb".to_string());
        let reference = Waypoint::Red;

        // Convert to distances
        let distances: Vec<i32> = program
            .iter()
            .map(|w| w.distance_from(&reference))
            .collect();

        // Find the maximum distance in the vector
        let arg = distances
            .iter()
            .enumerate()
            .max_by_key(|(_, dist)| *dist) // need to deref the &&i32 at least once
            .map(|(index, _)| index)
            .expect("non-empty vector, should have a maximum value");

        // The maximum distance is red-violet, violet is at index 3.
        assert_eq!(arg, 3);
    }

    #[test]
    fn test_max_waypoint() {
        let program = parse("obbvb".to_string());
        let reference = Waypoint::Red;

        // Convert to distances
        let program_distances: Vec<(Waypoint, i32)> = program
            .iter()
            .map(|w| (w.clone(), w.distance_from(&reference)))
            .collect();

        // Find the maximum distance in the vector
        let max_waypoint = program_distances
            .iter()
            .max_by_key(|(_, dist)| *dist) // need to deref the &&i32 at least once
            .map(|(waypoint, _)| waypoint)
            .expect("non-empty vector, should have a waypoint");

        // The maximum distance is red-violet.
        assert_eq!(*max_waypoint, Waypoint::Violet);
    }

    #[test]
    fn test_rybryb() {
        let program = parse("rybryb".to_string());
        let reordered_program = reorder(program);
        let distance = execute(reordered_program);
        assert_eq!(distance, 32);
    }

    #[test]
    fn test_groovyyoyo() {
        let program = parse("groovyyoyo".to_string());
        let reordered_program = reorder(program);
        let distance = execute(reordered_program);
        assert_eq!(distance, 55);
    }

    #[test]
    fn test_roygbvroygbvroygbv() {
        let program = parse("roygbvroygbvroygbv".to_string());
        let reordered_program = reorder(program);
        let distance = execute(reordered_program);
        assert_eq!(distance, 103);
    }
}

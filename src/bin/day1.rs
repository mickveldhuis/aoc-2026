use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BinaryHeap};
use std::fs;
use std::path::PathBuf;

use clap::Parser;

/// AOC 2026 Day 1 CLI
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the puzzle input
    #[arg(index = 1)]
    file: PathBuf,

    /// Whether to use a min-heap or default max-heap
    #[arg(short, long, default_value_t = false)]
    minheap: bool,
}

#[derive(Debug)]
struct InventoryItem {
    id: i32,
    count: i32,
}

impl Ord for InventoryItem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialOrd for InventoryItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for InventoryItem {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Eq for InventoryItem {}

fn read_input(filename: PathBuf) -> Vec<i32> {
    let input: String = fs::read_to_string(filename).expect("file should exist");

    input
        .trim()
        .split("\n")
        .map(|s| s.parse().expect("string integer"))
        .collect()
}

fn construct_map(ids: Vec<i32>) -> BTreeMap<i32, i32> {
    let mut map: BTreeMap<i32, i32> = BTreeMap::new();

    for id in ids {
        map.entry(id).and_modify(|val| *val += 1).or_insert(1);
    }

    map
}

fn construct_heap(mut ids: BTreeMap<i32, i32>) -> BinaryHeap<InventoryItem> {
    let mut heap: BinaryHeap<InventoryItem> = BinaryHeap::new();

    while let Some((id, count)) = ids.pop_first() {
        heap.push(InventoryItem { id, count });
    }

    heap
}

fn construct_minheap(mut ids: BTreeMap<i32, i32>) -> BinaryHeap<Reverse<InventoryItem>> {
    let mut heap: BinaryHeap<Reverse<InventoryItem>> = BinaryHeap::new();

    while let Some((id, count)) = ids.pop_first() {
        heap.push(Reverse(InventoryItem { id, count }));
    }

    heap
}

fn main() {
    let args = Args::parse();

    let ids = read_input(args.file);
    // let ids = read_input("puzzles/day1.txt");

    let map = construct_map(ids);

    let mut mult: i32 = 1;
    if args.minheap {
        let mut heap = construct_minheap(map); // part 2

        println!("thingamabobs, thingamajigs, and screws:");
        for _ in 0..3 {
            if let Some(Reverse(item)) = heap.pop() {
                mult *= item.id;
                println!(" id = {} / count = {}", item.id, item.count);
            }
        }
    } else {
        let mut heap = construct_heap(map); // part 1

        println!("contraptions, gizmos, and apparatuses:");
        for _ in 0..3 {
            if let Some(item) = heap.pop() {
                mult *= item.id;
                println!(" id = {} / count = {}", item.id, item.count);
            }
        }
    }

    println!("mulitplied IDs = {}", mult);
}

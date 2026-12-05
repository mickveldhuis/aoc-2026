use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};
use std::fs;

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

fn read_input(filename: &str) -> Vec<i32> {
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

fn main() {
    let ids = read_input("puzzles/day1.txt");

    let map = construct_map(ids);

    let mut heap = construct_heap(map);
    let mut mult: i32 = 1;

    for _ in 0..3 {
        if let Some(item) = heap.pop() {
            mult *= item.id;
            println!("id = {} / count = {}", item.id, item.count);
        }
    }

    println!("mulitplied IDs = {}", mult);
}

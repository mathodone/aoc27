use std::fs;
use std::collections::HashMap;

// read input file
fn read_input() -> String {
    // returns Result<String, io::Error>
    // .unwrap is a method that extracts the inner value if successful
    fs::read_to_string("day1.txt").unwrap()
}

fn get_counts() -> HashMap<i32, u32> {
    let contents = read_input();

    // map for tracking counts
    let mut counts: HashMap<i32, u32> = HashMap::new();

    // iterate through contents
    for line in contents.lines() {
        let id: i32 = line.parse().unwrap();

        // * means to dereference to mutate in place
        *counts.entry(id).or_insert(0) += 1;
    }

    counts
}

// takes a slice and computes the product
fn product_of(pairs: &[(i32, u32)]) -> i64 {
    pairs.iter().map(|p| p.0 as i64).product()
}

fn main() {

    // PART 1
    let counts = get_counts();

    // create Vec of pairs since HashMaps aren't ordered
    // Vec<T> is a contiguous growable array stored on the heap
    // into_iter() consumes the map and yields owned (k,v)
    let mut pairs: Vec<(i32, u32)> = counts.into_iter().collect();
    pairs.sort_by_key(|a| std::cmp::Reverse(a.1));

    let product1: i64 = product_of(&pairs[..3]);
    println!("Part 1: {}", product1);

    // PART 2
    let product2: i64 = product_of(&pairs[pairs.len() - 3..]);
    println!("Part 2: {}", product2);
}
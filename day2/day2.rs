// I'm overall pleased with this solution but the next refactor step would definitely be to
// define distances such that they are not manually enumerated.
//
// I figured out a possible closed-form solution for Part 2 but did not feel like figuring out
// how to define the "Transition Function" that would be necessary. Basically the approach is:
// We start on r and the furthest distance for a given color is that same color, so repeat 'r'
// until count = 0 and then we have to transition to the next furthest. That transition value
// is a distance that gets added to the total distance based on what the transition actually is,
// i.e. we end up with something like, for a given program 'rvrrgbrvygb':
// count(r)*6 + transition(r,v) + count(v)*6 + transition(v,b) + ... 
use std::fs;
use std::collections::HashMap;
use std::collections::BTreeSet;

fn read_input() -> String {
    fs::read_to_string("day2.txt").unwrap()
}

fn part1(input: &str) {
    // PART 1
    // Enumerate the possible cycles w/ distances and simply walk through the input
    //
    // Path is "roygbv" so we start on r
    let mut cur_char = 'r';
    let mut part1_distance = 0;

    // Distance between chars depending where you are (cur_char)
    let distances: HashMap<char, HashMap<char, u32>> = HashMap::from([
        ('r', HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)])),
        ('o', HashMap::from([('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)])),
        ('y', HashMap::from([('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)])),
        ('g', HashMap::from([('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)])),
        ('b', HashMap::from([('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)])),
        ('v', HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)])),
    ]);

    // Walk the path and calculate distances
    for l in input.trim().chars() {
        let dist = distances[&cur_char][&l];
        part1_distance += dist;
        cur_char = l;
    }

    println!("Part 1: {}", part1_distance);
}

fn part2(input: &str) {
    // PART 2
    // Walk the path and at each step, determine what the furthest distance you can walk is
    // Create a map of counts based on the input and pick chars that give you the furthest distance if count > 0
    // Otherwise get the second largest etc until you run out of letters to choose
    //
    // Start on 'r' again
    let mut cur_char = 'r';
    let mut part2_distance = 0;
    let mut counts: HashMap<char, u32> = HashMap::new();

    // Create counts
    for c in input.trim().chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // Walk the path until we run out of inputs in counts
    let total_steps = counts.values().sum();

    // Ordered such that for any given cur_char, we know which inputs are the furthest away
    let distances2 = HashMap::from([
        ('r', BTreeSet::from([(1, 'o'), (2, 'y'), (3, 'g'), (4, 'b'), (5, 'v'), (6, 'r')])),
        ('o', BTreeSet::from([(1, 'y'), (2, 'g'), (3, 'b'), (4, 'v'), (5, 'r'), (6, 'o')])),
        ('y', BTreeSet::from([(1, 'g'), (2, 'b'), (3, 'v'), (4, 'r'), (5, 'o'), (6, 'y')])),
        ('g', BTreeSet::from([(1, 'b'), (2, 'v'), (3, 'r'), (4, 'o'), (5, 'y'), (6, 'g')])),
        ('b', BTreeSet::from([(1, 'v'), (2, 'r'), (3, 'o'), (4, 'y'), (5, 'g'), (6, 'b')])),
        ('v', BTreeSet::from([(1, 'r'), (2, 'o'), (3, 'y'), (4, 'g'), (5, 'b'), (6, 'v')])),
    ]);

    // Iterate as long as we have steps available to take
    for _ in 0..total_steps {
        // The next step to take is the char that gives us the largest distance and has count > 0
        let next = distances2[&cur_char].iter().rev().find(|pair| {
            counts.get(&pair.1).copied().unwrap_or(0) > 0
        });
        
        // Unwrap the step that contains the furthest distance and store the char and distance
        let furthest_pair = next.unwrap();
        let furthest_char = furthest_pair.1;
        let furthest_dist = furthest_pair.0;

        // Decrement the count
        *counts.get_mut(&furthest_char).unwrap() -= 1;

        // Add distance
        part2_distance += furthest_dist;

        // Move
        cur_char = furthest_char;
    }

    println!("Part 2: {}", part2_distance);
}

fn main() {
    let input = read_input();

    part1(&input);
    part2(&input);
}

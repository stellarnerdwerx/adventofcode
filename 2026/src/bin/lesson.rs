use itertools::Itertools;

fn main() {
    let text = std::fs::read_to_string("inputs/day01.txt").unwrap();

    // Step 2 (as a lambda chain): every line -> a number
    let ids: Vec<i64> = text.lines().map(|line| line.parse().unwrap()).collect();

    // Step 3: count how many times each id shows up (like value_counts)
    let counts = ids.iter().counts();

    // a dict has no order, so turn it into a list of (id, count) pairs...
    let mut pairs: Vec<(&i64, usize)> = counts.into_iter().collect();
    // ...and sort it, biggest count first
    pairs.sort_by_key(|pair| std::cmp::Reverse(pair.1));

    // Step 4: take the first 3 pairs, pull out just the id, multiply them
    let part1: i64 = pairs.iter().take(3).map(|pair| *pair.0).product();

    // Step 5: same thing, but start from the END of the list
    let part2: i64 = pairs.iter().rev().take(3).map(|pair| *pair.0).product();

    println!("part 1: {}", part1);
    println!("part 2: {}", part2);
}

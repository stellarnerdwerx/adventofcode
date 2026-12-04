use itertools::Itertools;
use std::collections::HashSet;

const DAY: &str = "03";

// Python: trees = set((row, col) for row, line in enumerate(grid)
//                     for col, char in enumerate(line) if char == '#')
// -> HashSet is Rust's set: "is there a tree here?" is instant
// i64 (not usize) because part 2 subtracts and can go negative
fn parse(input: &str) -> HashSet<(i64, i64)> {
    let mut trees = HashSet::new();
    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert((row as i64, col as i64));
            }
        }
    }
    trees
}

fn part1(input: &str) -> i64 {
    let trees = parse(input);
    let mut total = 0;

    // Python: for row, line in enumerate(grid):
    for (row, line) in input.lines().enumerate() {
        let row = row as i64;

        // Python: cols = [col for col, char in enumerate(line) if char == '#']
        let cols: Vec<i64> = line
            .chars()
            .enumerate()
            .filter(|(_, ch)| *ch == '#')
            .map(|(col, _)| col as i64)
            .collect();

        // Python: for left, right in combinations(cols, 2):
        // -> each pair comes back as an array of 2: [left, right]
        for [left, right] in cols.into_iter().array_combinations() {
            let size = right - left;
            // Python: if (row + size, left) in trees and (row + size, right) in trees:
            if trees.contains(&(row + size, left)) && trees.contains(&(row + size, right)) {
                total += 1;
            }
        }
    }

    total
}

fn part2(input: &str) -> i64 {
    let trees = parse(input);
    let mut total = 0;

    // Python: for (r1, c1), (r2, c2) in permutations(trees, 2):
    // -> each pair comes back as a small list of 2, so pull the two trees out
    for pair in trees.iter().permutations(2) {
        let (r1, c1) = *pair[0];
        let (r2, c2) = *pair[1];

        // Python: dr, dc = r2 - r1, c2 - c1
        let (dr, dc) = (r2 - r1, c2 - c1);

        // Python: if (r1 + dc, c1 - dr) in trees and (r2 + dc, c2 - dr) in trees:
        if trees.contains(&(r1 + dc, c1 - dr)) && trees.contains(&(r2 + dc, c2 - dr)) {
            total += 1;
        }
    }

    // Python: total // 4
    // dividing two integers in Rust already rounds down, so / is enough
    total / 4
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day03
    let path = format!("inputs/day{DAY}.txt");
    let input = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path} - paste your puzzle input there"));
    let input = input.trim_end();

    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample1() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"), 2);
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn sample2() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."), 1);
        assert_eq!(part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"), 6);
        assert_eq!(part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."), 6);
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"), 196);
    }
}

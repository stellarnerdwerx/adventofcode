use itertools::Itertools;

const DAY: &str = "01";

// Python: df = pd.read_csv(...)  ->  every line of text becomes a number
fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

// Python: df['line'].value_counts()
// -> a list of (id, count) pairs, most common first
fn value_counts(input: &str) -> Vec<(i64, usize)> {
    let mut pairs: Vec<(i64, usize)> = parse(input)
        .into_iter()
        .counts()
        .into_iter()
        .collect();
    pairs.sort_by_key(|pair| std::cmp::Reverse(pair.1));
    pairs
}

fn part1(input: &str) -> i64 {
    // Python: counts.head(3).index.prod()
    value_counts(input).iter().take(3).map(|pair| pair.0).product()
}

fn part2(input: &str) -> i64 {
    // Python: counts.tail(3).index.prod()
    value_counts(input).iter().rev().take(3).map(|pair| pair.0).product()
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day01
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

    const SAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn sample1() {
        assert_eq!(part1(SAMPLE), 186276);
    }

    #[test]
    fn sample2() {
        assert_eq!(part2(SAMPLE), 193050);
    }
}

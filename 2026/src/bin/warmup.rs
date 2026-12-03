// Warm-up: port of 2025 day 1 (the dial). Run the tests with:
//   cargo test --bin warmup

// Python: df['way'] = ..., df['count'] = ...
// Rust: turn the text into a Vec of (direction, amount) pairs, e.g. [('L', 68), ('R', 48)]
fn parse(input: &str) -> Vec<(char, i64)> {
    input
        .lines()                                   // iterate over lines
        .map(|line| {                              // like .apply(lambda ...)
            let (way, count) = line.split_at(1);   // "L68" -> ("L", "68")
            (
                way.chars().next().unwrap(),       // "L" -> 'L'
                count.parse().unwrap(),            // "68" -> 68
            )
        })
        .collect()                                 // gather the results into a Vec
}

fn part1(input: &str) -> i64 {
    let mut dial: i64 = 50;
    let mut zeros = 0;

    for (way, count) in parse(input) {
        if way == 'R' {
            dial += count;
        } else {
            dial -= count;
        }
        // Python's % always gives 0..99. In Rust, % can go negative,
        // so use rem_euclid for the Python behavior.
        dial = dial.rem_euclid(100);
        if dial == 0 {
            zeros += 1;
        }
    }
    zeros
}

fn part2(input: &str) -> i64 {
    let mut dial: i64 = 50;
    let mut zeros = 0;

    for (way, count) in parse(input) {
        for _ in 0..count {                        // click one step at a time, like your Python
            dial = if way == 'R' { dial + 1 } else { dial - 1 };
            dial = dial.rem_euclid(100);
            if dial == 0 {
                zeros += 1;
            }
        }
    }
    zeros
}

fn main() {
    let input = std::fs::read_to_string("inputs/warmup.txt")
        .expect("put your 2025 day 1 input in inputs/warmup.txt");
    let input = input.trim_end();
    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";

    #[test]
    fn sample1() {
        assert_eq!(part1(SAMPLE), 3);
    }

    #[test]
    fn sample2() {
        assert_eq!(part2(SAMPLE), 6);
    }
}

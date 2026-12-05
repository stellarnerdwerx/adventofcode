use itertools::Itertools;
use petgraph::graphmap::DiGraphMap;
use petgraph::visit::{Dfs, Walker};
use std::collections::HashSet;

const DAY: &str = "05";

// Python: buttons = text.replace('[', '').replace(']', '').split()
fn parse(input: &str) -> Vec<&str> {
    input.split_whitespace().map(|b| b.trim_matches(['[', ']'])).collect()
}

// Python: def press(value, button):
// u64 = a whole number that can't go negative (the screen never does)
fn press(value: u64, button: &str) -> u64 {
    // Python: return int(oct(value)[2:])
    // Rust's {:o} gives the octal digits with no '0o' in front, so no [2:] needed
    if button == "oct" {
        return format!("{value:o}").parse().unwrap();
    }
    // Python: return value // 10
    if button == "bksp" {
        return value / 10;
    }
    // Python: if button[0] == '*': return value * int(button[1:])
    if button.starts_with('*') {
        return value * button[1..].parse::<u64>().unwrap();
    }
    // Python: if button[0] == '/': return value // int(button[1:])
    if button.starts_with('/') {
        return value / button[1..].parse::<u64>().unwrap();
    }
    // Python: a, b = button.split('->')
    //         return int(str(value).replace(a, b))
    if let Some((a, b)) = button.split_once("->") {
        return value.to_string().replace(a, b).parse().unwrap();
    }
    // Python: if value == 0: return int(button)
    if value == 0 {
        return button.parse().unwrap();
    }
    // Python: return int(str(value) + button)
    format!("{value}{button}").parse().unwrap()
}

fn part1(input: &str) -> u64 {
    let buttons = parse(input);

    // Python: out = []
    let mut out = Vec::new();

    // Python: for n in range(4):
    for n in 0..4 {
        // Python: for presses in product(buttons, repeat=n):
        // -> repeat_n makes n copies of the button list, multi_cartesian_product is product()
        for presses in std::iter::repeat_n(buttons.iter(), n).multi_cartesian_product() {
            let mut value = 0;
            for button in presses {
                value = press(value, button);
            }
            out.push(value);
        }
    }

    // Python: sum(set(out))
    out.into_iter().collect::<HashSet<u64>>().iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse(input);

    // Python: G = nx.DiGraph()
    // petgraph is Rust's networkx; DiGraphMap lets the numbers themselves be the nodes
    let mut g = DiGraphMap::<u64, ()>::new();

    // Python: for value in range(10000):
    for value in 0..10000 {
        for button in &buttons {
            let result = press(value, button);
            // Python: if result <= 9999: G.add_edge(value, result)
            // -> () because our edges don't carry any extra info
            if result <= 9999 {
                g.add_edge(value, result, ());
            }
        }
    }

    // Python: sum(nx.descendants(G, 0))
    // -> Dfs walks everything reachable from 0 (it includes 0 itself, which adds nothing to a sum)
    Dfs::new(&g, 0).iter(&g).sum()
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day05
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

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    // every button example from the puzzle text
    #[test]
    fn buttons() {
        assert_eq!(press(0, "3"), 3);
        assert_eq!(press(3, "3"), 33);
        assert_eq!(press(0, "*11"), 0);
        assert_eq!(press(123, "*11"), 1353);
        assert_eq!(press(118, "/7"), 16);
        assert_eq!(press(16, "/7"), 2);
        assert_eq!(press(101, "1->8"), 808);
        assert_eq!(press(0, "0->8"), 8);
        assert_eq!(press(123, "oct"), 173);
        assert_eq!(press(173, "oct"), 255);
        assert_eq!(press(26, "bksp"), 2);
        assert_eq!(press(2, "bksp"), 0);
        assert_eq!(press(0, "bksp"), 0);
    }

    #[test]
    fn sample1() {
        assert_eq!(part1(SAMPLE), 4268);
    }

    #[test]
    fn sample2() {
        assert_eq!(part2(SAMPLE), 35332647);
    }
}

const DAY: &str = "02";

const ORDER: &str = "roygbv";

// Python: df = pd.DataFrame({'color': list(text)})
// -> one entry per letter
fn parse(input: &str) -> Vec<char> {
    input.chars().collect()
}

// Python: order.index(color)
// -> position of a color on the strip (r=0 ... v=5)
fn index(color: char) -> i64 {
    ORDER.find(color).unwrap() as i64
}

fn part1(input: &str) -> i64 {
    let color = parse(input);

    // Python: df['pos'] = df['color'].apply(order.index)
    let pos: Vec<i64> = color.iter().map(|&c| index(c)).collect();

    // Python: df['prev'] = df['pos'].shift(fill_value=0)
    // -> the same list pushed one step along, with the start (red = 0) in front
    let mut prev = vec![0];
    prev.extend(&pos[..pos.len() - 1]);

    // Python: df['dist'] = (df['pos'] - df['prev']) % 6
    // rem_euclid is Python's %  (Rust's own % can go negative)
    // Python: df.loc[df['dist'] == 0, 'dist'] = 6
    let mut total = 0;
    for i in 0..pos.len() {
        let mut dist = (pos[i] - prev[i]).rem_euclid(6);
        if dist == 0 {
            dist = 6;
        }
        total += dist;
    }

    // Python: df['dist'].sum()
    total
}

fn part2(input: &str) -> i64 {
    let color = parse(input);

    // Python: counts = df['color'].value_counts()
    // -> how many of each color are left, in the same order as `order`
    let mut counts = [0usize; 6];
    for &c in &color {
        counts[index(c) as usize] += 1;
    }

    let mut pos = 0;
    let mut total = 0;

    // Python: for i in range(len(df)):
    for _ in 0..color.len() {
        let mut best_dist = 0;
        let mut best_color = 0;

        // Python: for color in counts.index:
        for c in 0..6 {
            // Python: if counts[color] == 0: continue
            if counts[c] == 0 {
                continue;
            }
            // Python: dist = (order.index(color) - pos) % 6
            let mut dist = (c as i64 - pos).rem_euclid(6);
            if dist == 0 {
                dist = 6;
            }
            // Python: if dist > best_dist:
            if dist > best_dist {
                best_dist = dist;
                best_color = c;
            }
        }

        total += best_dist;
        counts[best_color] -= 1;
        pos = best_color as i64;
    }

    total
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day02
    let path = format!("inputs/day{DAY}.txt");
    let input = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path} - paste your puzzle input there"));
    let input = input.trim();

    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn sample2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}

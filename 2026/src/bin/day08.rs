const DAY: &str = "08";

// Python: seed = lines[0].split()[-1]
//         start = int(lines[1].split()[-1])
//         length = int(lines[2].split()[-1])
// -> the last word of each line, so "Seed: abcde" and "abcde" both work
// u64 because part 2 adds 100000000000000 (a plain 32-bit number is far too small)
fn parse(input: &str) -> (Vec<char>, u64, u64) {
    let mut last_words = input.lines().map(|line| line.split_whitespace().last().unwrap());
    let seed = last_words.next().unwrap().chars().collect();
    let start = last_words.next().unwrap().parse().unwrap();
    let length = last_words.next().unwrap().parse().unwrap();
    (seed, start, length)
}

// Python: def letter(p):
fn letter(seed: &[char], p: u64) -> char {
    let n = seed.len() as u64;

    // Python: if p <= len(seed): return seed[p - 1]
    if p <= n {
        return seed[(p - 1) as usize];
    }

    // Python: for step in range(1, p):
    //             if len(seed) + step * (step + 1) // 2 >= p: break
    // -> find the first step that reaches position p, one step at a time
    let mut step = 1;
    for s in 1..p {
        step = s;
        if n + s * (s + 1) / 2 >= p {
            break;
        }
    }

    // Python: j = p - (len(seed) + (step - 1) * step // 2)
    let j = p - (n + (step - 1) * step / 2);

    // Python: return letter(2 * step - j)
    letter(seed, 2 * step - j)
}

// Python: def letter2(p):
// -> same as letter, but jumps straight to the step with a square root
fn letter2(seed: &[char], p: u64) -> char {
    let n = seed.len() as u64;

    if p <= n {
        return seed[(p - 1) as usize];
    }

    // Python: need = p - len(seed)
    //         # solve for N in N(N+1)/2 = need
    //         step = (isqrt(8 * need + 1) - 1) // 2
    //         if step * (step + 1) // 2 < need: step += 1
    // -> isqrt is a square root that stays a whole number
    let need = p - n;
    let mut step = ((8 * need + 1).isqrt() - 1) / 2;
    if step * (step + 1) / 2 < need {
        step += 1;
    }

    let j = p - (n + (step - 1) * step / 2);
    letter2(seed, 2 * step - j)
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse(input);

    // Python: df = pd.DataFrame({'pos': range(start, start + length)})
    //         df['letter'] = df['pos'].apply(letter)
    //         ''.join(df['letter'])
    // -> map() is .apply(), collect() into a String is the join
    (start..start + length).map(|p| letter(&seed, p)).collect()
}

fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);

    // Python: range(start + 100000000000000, start + 100000000000000 + length)
    let start = start + 100000000000000;
    (start..start + length).map(|p| letter2(&seed, p)).collect()
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day08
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

    // the input is three lines: seed, start, length
    #[test]
    fn sample1() {
        assert_eq!(part1("abcde\n60\n8"), "dceacbed");
    }

    #[test]
    fn sample2() {
        assert_eq!(part2("abcde\n60\n8"), "edebcaac");
    }

    #[test]
    fn parsing() {
        assert_eq!(part1("Seed: abcde\nPassword start: 60\nPassword length: 8"), "dceacbed");
    }
}

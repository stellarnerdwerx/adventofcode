use std::collections::{HashMap, HashSet};

const DAY: &str = "04";

// Python: df = pd.read_csv('inputs/day04.txt', header=None, names=['barcode'])
// -> one barcode per line
fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

// Python: def fewest(barcode):
fn fewest(barcode: &str) -> usize {
    // Python: pos = pd.DataFrame({'color': list(barcode)})
    //         pos = pos[pos['color'] != '?'].copy() # remove ?s
    // -> a list of (position, color) pairs, keeping the position like the df index did
    let pos: Vec<(usize, char)> = barcode
        .chars()
        .enumerate()
        .filter(|(_, color)| *color != '?')
        .collect();

    // Python: for n in range(1, len(barcode)+1):
    // -> 1..=len includes len itself, so no +1 needed
    for n in 1..=barcode.len() {
        // Python: pos['group'] = pos.index % n
        //         pos.groupby('group')['color'].nunique()
        // -> for each group, the set of colors in it (a set keeps only unique ones)
        let mut groups: HashMap<usize, HashSet<char>> = HashMap::new();
        for &(i, color) in &pos {
            groups.entry(i % n).or_default().insert(color);
        }

        // Python: if (... .nunique() <= 1).all(): return n
        if groups.values().all(|colors| colors.len() <= 1) {
            return n;
        }
    }

    // Python just falls off the end here (and never gets here: n = len always works)
    // Rust insists every path returns a number, so return that last guess
    barcode.len()
}

fn part1(input: &str) -> usize {
    // Python: df['fewest'] = df['barcode'].apply(lambda x: fewest(x))
    //         df['fewest'].sum()
    parse(input).iter().map(|barcode| fewest(barcode)).sum()
}

fn part2(input: &str) -> usize {
    // Python: fewest(''.join(df['barcode']))
    // -> concat() glues the lines together with nothing in between
    fewest(&parse(input).concat())
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day04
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

    const SAMPLE1: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";

    const SAMPLE2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

    // every barcode from the part 1 example
    #[test]
    fn barcodes() {
        assert_eq!(fewest("rgbrgbrgbr"), 3);
        assert_eq!(fewest("?rv"), 2);
        assert_eq!(fewest("o??v???y"), 5);
        assert_eq!(fewest("??bg?v??"), 4);
        assert_eq!(fewest("??b?????"), 1);
        assert_eq!(fewest("???"), 1);
    }

    #[test]
    fn sample1() {
        assert_eq!(part1(SAMPLE1), 16);
    }

    #[test]
    fn sample2() {
        assert_eq!(part2(SAMPLE2), 16);
    }
}

use nalgebra::{DMatrix, DVector};
use petgraph::algo::toposort;
use petgraph::graphmap::DiGraphMap;
use petgraph::visit::{Dfs, Reversed, Walker};
use std::collections::{HashMap, HashSet};

const DAY: &str = "07";

// Python: df['kind'] + df['nums'] + df['needs'] in one go
// -> an enum is a type that is exactly one of a few shapes, each carrying its own data:
//    'at' has coordinates, 'from' has who + the move, 'between' has the two locations
enum Kind<'a> {
    At(i64, i64),
    From(&'a str, i64, i64),
    Between(&'a str, &'a str),
}

// one line of the input: who it's about, and how to find them
struct Clue<'a> {
    name: &'a str,
    kind: Kind<'a>,
}

impl<'a> Clue<'a> {
    // Python: df['needs'] / get_needs(w)
    // -> &'a str: the names point into the input text, not into this Clue
    fn needs(&self) -> Vec<&'a str> {
        match self.kind {
            Kind::At(..) => vec![],
            Kind::From(m, ..) => vec![m],
            Kind::Between(a, b) => vec![a, b],
        }
    }
}

// Python: "x,y" -> [int(n) for n in w.split(',')]
// i64::from_str handles the + and - signs, like int() does
fn two_nums(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

// Python: df['words'] = df['input'].apply(lambda x: x.split())
//         df['name'] = ... w[0]
//         df['kind'] = ... w[2] if w[2] in ['at', 'between'] else 'from'
fn parse(input: &str) -> Vec<Clue<'_>> {
    input
        .lines()
        .map(|line| {
            let w: Vec<&str> = line.split_whitespace().collect();
            // match = Python's if/elif/else on w[2], but checked by the compiler
            let kind = match w[2] {
                "at" => {
                    let (x, y) = two_nums(w[3]);
                    Kind::At(x, y)
                }
                "between" => Kind::Between(w[3], w[5]),
                _ => {
                    let (dx, dy) = two_nums(w[2]);
                    Kind::From(w[4], dx, dy)
                }
            };
            Clue { name: w[0], kind }
        })
        .collect()
}

// Python: G = nx.DiGraph()
//         for ix, row in df.iterrows():
//             G.add_node(row['name'])
//             for n in row['needs']:
//                 G.add_edge(n, row['name'])
fn graph<'a>(clues: &[Clue<'a>]) -> DiGraphMap<&'a str, ()> {
    let mut g = DiGraphMap::new();
    for clue in clues {
        g.add_node(clue.name);
        for n in clue.needs() {
            g.add_edge(n, clue.name, ());
        }
    }
    g
}

// Python: def locate(target):
fn locate(clues: &[Clue], target: &str) -> (i64, i64) {
    let g = graph(clues);

    // Python: rules = df.set_index('name')
    // -> a HashMap from name to its clue (a name with two clues keeps the last one,
    //    but nothing on SHOVEL's chain has two)
    let rules: HashMap<&str, &Clue> = clues.iter().map(|c| (c.name, c)).collect();

    // Python: need = nx.ancestors(G, target)
    //         need.add(target)
    // -> walk the arrows backwards (Reversed) from target; the walk includes target
    //    itself, so no .add needed
    let need: HashSet<&str> = Dfs::new(Reversed(&g), target).iter(Reversed(&g)).collect();

    // Python: for name in nx.topological_sort(G.subgraph(need)):
    // -> toposort the whole graph and skip what we don't need: same order, and
    //    petgraph has no subgraph() like networkx
    //    (toposort returns an error if there's a cycle, so unwrap = "there isn't one")
    let mut spot: HashMap<&str, (i64, i64)> = HashMap::new();
    for name in toposort(&g, None).unwrap() {
        if !need.contains(name) {
            continue;
        }
        // Python: if row['kind'] == 'at': ... elif 'from': ... else: ...
        let pos = match rules[name].kind {
            Kind::At(x, y) => (x, y),
            Kind::From(m, dx, dy) => {
                let (x, y) = spot[m];
                (x + dx, y + dy)
            }
            Kind::Between(a, b) => {
                let (x1, y1) = spot[a];
                let (x2, y2) = spot[b];
                // Rust's / on whole numbers already rounds down like Python's //
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        };
        spot.insert(name, pos);
    }
    spot[target]
}

fn part1(input: &str) -> String {
    // Python: x, y = locate('SHOVEL')
    //         print('part 1:', f'{x},{y}')
    let (x, y) = locate(&parse(input), "SHOVEL");
    format!("{x},{y}")
}

// part 2 with the target passed in, so the test can use SHOVEL from the example
fn solve(clues: &[Clue], target: &str) -> String {
    let g = graph(clues);

    // Python: names = list(G.nodes)
    //         col = {n: i for i, n in enumerate(names)}
    let names: Vec<&str> = g.nodes().collect();
    let col: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();

    // Python: eq = np.zeros((len(df), len(names)))
    //         bx = np.zeros(len(df)); by = np.zeros(len(df))
    // -> DMatrix / DVector are nalgebra's numpy arrays (D = size decided at runtime)
    let mut eq = DMatrix::<f64>::zeros(clues.len(), names.len());
    let mut bx = DVector::<f64>::zeros(clues.len());
    let mut by = DVector::<f64>::zeros(clues.len());

    // Python: for ix, row in df.iterrows():
    for (ix, clue) in clues.iter().enumerate() {
        match clue.kind {
            // N = x
            Kind::At(x, y) => {
                eq[(ix, col[clue.name])] = 1.0;
                bx[ix] = x as f64;
                by[ix] = y as f64;
            }
            // N - M = dx
            Kind::From(m, dx, dy) => {
                eq[(ix, col[clue.name])] = 1.0;
                eq[(ix, col[m])] -= 1.0;
                bx[ix] = dx as f64;
                by[ix] = dy as f64;
            }
            // 2N - A - B = 0
            Kind::Between(a, b) => {
                eq[(ix, col[clue.name])] = 2.0;
                eq[(ix, col[a])] -= 1.0;
                eq[(ix, col[b])] -= 1.0;
            }
        }
    }

    // Python: xs = np.linalg.lstsq(eq, bx, rcond=None)[0]
    //         ys = np.linalg.lstsq(eq, by, rcond=None)[0]
    // -> lstsq does an SVD under the hood; here we do the SVD ourselves once and reuse
    //    it for x and y. 1e-9 = treat anything that small as zero (like rcond)
    let svd = eq.svd(true, true);
    let xs = svd.solve(&bx, 1e-9).unwrap();
    let ys = svd.solve(&by, 1e-9).unwrap();

    // Python: x, y = round(xs[col['X']]), round(ys[col['X']])
    let x = xs[col[target]].round() as i64;
    let y = ys[col[target]].round() as i64;
    format!("{x},{y}")
}

fn part2(input: &str) -> String {
    solve(&parse(input), "X")
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day07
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

    const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn sample1() {
        assert_eq!(part1(SAMPLE), "10185,13797");
    }

    #[test]
    fn sample2() {
        // the example has no X, but least squares should find SHOVEL too
        assert_eq!(solve(&parse(SAMPLE), "SHOVEL"), "10185,13797");
    }
}

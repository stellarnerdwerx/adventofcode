use itertools::iproduct;
use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;
use std::collections::HashMap;

const DAY: &str = "06";

// Python: df = pd.read_csv('inputs/day06.txt', sep='-', ...)
//         df['conn'] = df['conn'].apply(lambda x: x.split(','))
//         G = nx.Graph()
//         for ix, row in df.iterrows():
//             for c in row['conn']:
//                 G.add_edge(row['light'], c)
// -> UnGraphMap is nx.Graph: wires go both ways, and the ids themselves are the nodes
fn parse(input: &str) -> UnGraphMap<&str, ()> {
    let mut g = UnGraphMap::new();
    for line in input.lines() {
        // split_once('-') splits at the first dash only: "5-7,6,2" -> ("5", "7,6,2")
        let (light, conn) = line.split_once('-').unwrap();
        for c in conn.split(',') {
            g.add_edge(light, c, ());
        }
    }
    g
}

// Python: nx.single_source_shortest_path_length(G, start)
// -> dijkstra finds the cheapest path to every light; with every wire costing 1,
//    cheapest = fewest steps
// -> petgraph hands back its own kind of HashMap, so .collect() turns it into Rust's usual one
fn steps_from<'a>(g: &UnGraphMap<&'a str, ()>, start: &'a str) -> HashMap<&'a str, i64> {
    dijkstra(g, start, None, |_| 1).into_iter().collect()
}

fn part1(input: &str) -> String {
    let g = parse(input);

    // Python: nx.center(G)[0]
    // -> the light whose farthest light is the closest
    //    (for each light: steps to its farthest light, then keep the smallest)
    g.nodes()
        .min_by_key(|&n| *steps_from(&g, n).values().max().unwrap())
        .unwrap()
        .to_string()
}

// part 2 with the three spots passed in, so the test can use the example's spots
fn place(input: &str, targets: &HashMap<&str, (i64, i64)>, light: &str) -> String {
    let g = parse(input);

    // Python: corners = [n for n, d in G.degree if d == 2]
    let corners: Vec<&str> = g.nodes().filter(|&n| g.neighbors(n).count() == 2).collect();

    // Python: A = corners[0]
    //         steps_A = nx.single_source_shortest_path_length(G, A)
    //         side = max(steps_A.values()) // 2
    let a = corners[0];
    let steps_a = steps_from(&g, a);
    let side = steps_a.values().max().unwrap() / 2;

    // Python: B = [c for c in corners if steps_A[c] == side][0]
    //         steps_B = nx.single_source_shortest_path_length(G, B)
    let b = *corners.iter().find(|&&c| steps_a[c] == side).unwrap();
    let steps_b = steps_from(&g, b);

    // Python: pos['row'] = ... (steps_A[x] + steps_B[x] - side) // 2
    //         pos['col'] = ... (steps_A[x] - steps_B[x] + side) // 2
    // -> a HashMap from light to (row, col) does the job of the pos df
    let pos: HashMap<&str, (i64, i64)> = g
        .nodes()
        .map(|x| {
            let row = (steps_a[x] + steps_b[x] - side) / 2;
            let col = (steps_a[x] - steps_b[x] + side) / 2;
            (x, (row, col))
        })
        .collect();

    // Python: def orient(light, flip_r, flip_c, swap):
    // -> a closure: a small function that can see pos, like orient() could in Python
    let orient = |light: &str, flip_r: i64, flip_c: i64, swap: bool| {
        let (mut r, mut c) = pos[light];
        if swap {
            (r, c) = (c, r);
        }
        (flip_r * r, flip_c * c)
    };

    // Python: for flip_r, flip_c, swap in product([1, -1], [1, -1], [False, True]):
    // -> iproduct! is itertools' product() for a few lists at once
    for (flip_r, flip_c, swap) in iproduct!([1, -1], [1, -1], [false, true]) {
        // Python: r1, c1 = orient('1', flip_r, flip_c, swap)
        //         shift = (targets['1'][0] - r1, targets['1'][1] - c1)
        let (r1, c1) = orient("1", flip_r, flip_c, swap);
        let shift = (targets["1"].0 - r1, targets["1"].1 - c1);

        // Python: fits = True
        //         for light in ['2', '3']: ... fits = False
        let mut fits = true;
        for l in ["2", "3"] {
            let (r, c) = orient(l, flip_r, flip_c, swap);
            if (r + shift.0, c + shift.1) != targets[l] {
                fits = false;
            }
        }

        // Python: if fits: print('part 2:', f'{r + shift[0]},{c + shift[1]}')
        // -> return it instead of printing, so main() and the test can both use it
        if fits {
            let (r, c) = orient(light, flip_r, flip_c, swap);
            return format!("{},{}", r + shift.0, c + shift.1);
        }
    }

    // Python just prints nothing if no way fits; Rust needs every path to give an answer
    panic!("no way of facing the grid puts lights 1, 2 and 3 on their spots")
}

fn part2(input: &str) -> String {
    // Python: targets = {'1': (47, 30), '2': (29, 59), '3': (56, 35)}
    let targets = HashMap::from([("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))]);
    place(input, &targets, "2026")
}

fn main() {
    // run from the 2026 folder: cargo run --release --bin day06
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

    const SAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn sample1() {
        assert_eq!(part1(SAMPLE), "6");
    }

    #[test]
    fn sample2() {
        // the example's own spots for 1, 2 and 3 put light 7 at 12,22
        let targets = HashMap::from([("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))]);
        assert_eq!(place(SAMPLE, &targets, "7"), "12,22");
    }
}

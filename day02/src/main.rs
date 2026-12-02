use std::{env, fs, path::Path};

use crate::entry::Entries;

mod entry;

const WAYPOINTS: i64 = 6;

fn part1(input: &str) -> String {
    input
        .chars()
        .filter(|&c| "roygbv".contains(c))
        .fold(('r', 0), |(a, d), b| (b, d + distance(a, b)))
        .1
        .to_string()
}

fn part2(input: &str) -> String {
    Entries::from(input).max_distance().to_string()
}

/// `cargo run -p day02 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 2`)", path.display()));
    match env::args().nth(1).as_deref() {
        Some("1") => println!("{}", part1(&input)),
        Some("2") => println!("{}", part2(&input)),
        _ => {
            println!("part 1: {}", part1(&input));
            println!("part 2: {}", part2(&input));
        }
    }
}

fn pos(waypoint: char) -> i64 {
    match waypoint {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        c => unreachable!("Unknown waypoint: {c}"),
    }
}

fn distance(a: char, b: char) -> i64 {
    let distance = pos(b) - pos(a);
    if distance <= 0 {
        distance + WAYPOINTS
    } else {
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        assert_eq!(part1("obbvb"), "16");
        assert_eq!(part1("roygbv"), "11");
        assert_eq!(part1("vbgyor"), "30");
        assert_eq!(part1("vvvvvv"), "35");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}

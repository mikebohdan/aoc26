use std::path::Path;
use std::{env, fs};

use crate::region::Region;

mod bitset;
mod region;

fn part1(input: &str) -> String {
  input
    .trim()
    .split("\n\n")
    .map(|region| Region::parse(region.lines()).map(|mut region| region.calc_total_instruction_len()))
    .product::<Option<u64>>()
    .expect("invalid input")
    .to_string()
}

fn part2(input: &str) -> String {
  input
    .trim()
    .split("\n\n")
    .map(|region| Region::parse(region.lines()).map(|region| region.optimal_path_broadcast()))
    .product::<Option<u64>>()
    .expect("invalid input")
    .to_string()
}

/// `cargo run -p day10 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 10`)", path.display()));
  match env::args().nth(1).as_deref() {
    Some("1") => println!("{}", part1(&input)),
    Some("2") => println!("{}", part2(&input)),
    _ => {
      println!("part 1: {}", part1(&input));
      println!("part 2: {}", part2(&input));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "48384");
  }

  #[test]
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "11424");
  }
}

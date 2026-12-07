use std::path::Path;
use std::{env, fs};

use crate::coordinates::Coordinates;
use crate::stack_machine::StackMachine;

mod coordinates;
mod equations;
mod stack_machine;

fn part1(input: &str) -> String {
  let coordinates = input
    .lines()
    .map(Coordinates::parse)
    .collect::<Option<_>>()
    .expect("Bad input.");
  let mut stack_machine = StackMachine::new(coordinates);
  let (x, y) = stack_machine.coord("SHOVEL").expect("Location cannot be found.");

  format!("{x},{y}")
}

fn part2(input: &str) -> String {
  let coordinates: Vec<_> = input
    .lines()
    .map(Coordinates::parse)
    .collect::<Option<_>>()
    .expect("Bad input.");
  let (x, y) = equations::solve(&coordinates, "X").expect("Location cannot be found.");

  format!("{x},{y}")
}

/// `cargo run -p day07 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 7`)", path.display()));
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
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "10185,13797");
  }

  /// The puzzle gives no example for part 2. Here `X` and `A` form a cycle,
  /// and `B`, which has no line of its own, is only known through `C`.
  #[test]
  fn example_part2() {
    let input = "X is +2,+2 from A\nA is between X and B\nC is +1,+1 from B\nC is at 2,4";
    assert_eq!(part2(input), "5,7");
  }
}

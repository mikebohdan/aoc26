use std::path::Path;
use std::{env, fs};

use crate::expr::{Eval, Expr, Reval};

mod expr;

fn part1(input: &str) -> String {
  let instructions = input
    .lines()
    .map(|s| s.strip_prefix("acc = ").and_then(Expr::parse))
    .collect::<Option<Vec<_>>>()
    .expect("Bad input.");
  let mut eval = Eval::new(2026);
  eval.eval(&instructions).to_string()
}

fn part2(input: &str) -> String {
  let instructions = input
    .lines()
    .map(|s| s.strip_prefix("acc = ").and_then(Expr::parse))
    .collect::<Option<Vec<_>>>()
    .expect("Bad input.");
  let mut reverse_eval = Reval::new(2026);
  let ranges = reverse_eval.reval(&instructions);
  ranges.iter().map(|(lo, hi)| hi - lo + 1).sum::<i64>().to_string()
}

/// `cargo run -p day11 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 11`)", path.display()));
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
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "3545");
  }

  #[test]
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "40");
  }
}

use std::path::Path;
use std::{env, fs};

use crate::password::Input;

mod password;

fn part1(input: &str) -> String { password::extract(&Input::from(input)) }

fn part2(input: &str) -> String {
  let mut input = Input::from(input);
  input.pos += 100_000_000_000_000;
  password::extract(&input)
}

/// `cargo run -p day08 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 8`)", path.display()));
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

  const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "dceacbed");
  }

  #[test]
  fn part1_more_cases() {
    // password lies entirely inside the seed: no steps needed
    assert_eq!(part1("Seed: abcde\nPassword start: 1\nPassword length: 5\n"), "abcde");
    // one letter past the seed: step 1
    assert_eq!(part1("Seed: abcde\nPassword start: 1\nPassword length: 6\n"), "abcdea");
    // straddles the end of the seed
    assert_eq!(part1("Seed: abcde\nPassword start: 4\nPassword length: 5\n"), "deacb");
    // ends on a later step than the page example
    assert_eq!(
      part1("Seed: abcde\nPassword start: 64\nPassword length: 8\n"),
      "cbedeacc"
    );
  }

  #[test]
  fn part1_my_case() {
    assert_eq!(
      part1("Seed: abcde\nPassword start: 32\nPassword length: 12\n"),
      "bcdeaccdebbe"
    );
  }

  #[test]
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "edebcaac");
    assert_eq!(
      part2("Seed: abcde\nPassword start: 32\nPassword length: 12\n"),
      "bedeacebcaac"
    );
  }
}

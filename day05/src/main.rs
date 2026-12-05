use std::collections::HashSet;
use std::path::Path;
use std::{env, fs};

use crate::state::State;
use crate::syn::Cmd;

mod state;
mod syn;

fn part1(input: &str) -> String {
  let buttons = syn::parse(input).expect("Bad input.");
  let reachable: HashSet<u64> = programs(&buttons, 3).iter().map(|p| eval(p)).collect();
  reachable.iter().sum::<u64>().to_string()
}

/// Every sequence of at most `presses` buttons, including the empty one.
fn programs(buttons: &[Cmd], presses: usize) -> Vec<Vec<Cmd>> {
  let mut all = vec![Vec::new()];
  let mut last = vec![Vec::new()];

  for _ in 0..presses {
    last = last
      .iter()
      .flat_map(|p: &Vec<Cmd>| {
        buttons.iter().map(move |&b| {
          let mut next = p.clone();
          next.push(b);
          next
        })
      })
      .collect();
    all.extend(last.iter().cloned());
  }
  all
}

fn eval(program: &[Cmd]) -> u64 {
  let mut state = State::new();
  for cmd in program {
    state.eval(cmd);
  }
  state.get()
}

fn part2(input: &str) -> String {
  let _ = input;
  todo!("day 5 part 2")
}

/// `cargo run -p day05 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 5`)", path.display()));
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

  /// The example microwave from the puzzle text.
  const EXAMPLE: &str = "[9][*9][/2][1->9][oct][bksp]";

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "4268");
  }

  #[test]
  #[ignore = "part 2 not unlocked yet: fill in the example and expected answer"]
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "");
  }
}

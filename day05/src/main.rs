use std::collections::HashSet;
use std::path::Path;
use std::{env, fs};

use crate::state::State;
use crate::syn::Cmd;

mod state;
mod syn;

fn part1(input: &str) -> String {
  let buttons = syn::parse(input).expect("Bad input.");
  let reachable: HashSet<u64> = programs(&buttons, 3).map(|p| eval(&p)).collect();
  reachable.iter().sum::<u64>().to_string()
}

fn part2(input: &str) -> String {
  let buttons = syn::parse(input).expect("Bad input.");

  let start = State::new();
  let mut seen = HashSet::from([start.get()]);
  let mut frontier = vec![start];

  while !frontier.is_empty() {
    let mut next = Vec::new();
    for state in &frontier {
      for button in &buttons {
        let mut pressed = state.clone();
        pressed.eval(button);
        if seen.insert(pressed.get()) {
          next.push(pressed);
        }
      }
    }
    frontier = next;
  }

  seen.iter().sum::<u64>().to_string()
}

fn programs(buttons: &[Cmd], presses: usize) -> impl Iterator<Item = Vec<Cmd>> + '_ {
  let mut indices: Vec<usize> = Vec::new();
  let mut done = false;

  std::iter::from_fn(move || {
    if done {
      return None;
    }

    let program = indices.iter().map(|&i| buttons[i]).collect();

    if let Some(i) = indices.iter().rposition(|&i| i + 1 < buttons.len()) {
      indices[i] += 1;
      indices[i + 1..].fill(0);
    } else if indices.len() < presses && !buttons.is_empty() {
      indices.resize(indices.len() + 1, 0);
      indices.fill(0);
    } else {
      done = true;
    }

    Some(program)
  })
}

fn eval(program: &[Cmd]) -> u64 {
  let mut state = State::new();
  for cmd in program {
    state.eval(cmd);
  }
  state.get()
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
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "35332647");
  }
}

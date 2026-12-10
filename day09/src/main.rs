use std::path::Path;
use std::str::FromStr;
use std::{env, fs};

use crate::mainboard::Mainboard;
use crate::printable::Printable;

mod junction;
mod mainboard;
mod printable;

fn part1(input: &str) -> String {
  let mut board = Mainboard::from_str(input).expect("Bad input.");
  board.reconstruct();
  board.print_cost().to_string()
}

fn part2(input: &str) -> String {
  let mut board = Mainboard::from_str(input).expect("Bad input.");
  assert!(board.close_loop(), "no single loop repairs this board");
  board.print_cost().to_string()
}

/// `cargo run -p day09 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 9`)", path.display()));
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
  use crate::junction::Junction;

  const EXAMPLE: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
  const SMALL: &str = "F-7\n|#|\nL-J\n";
  const LARGE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

  const LARGE_DEDUCED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

  fn solved(input: &str) -> String {
    let mut board = Mainboard::from_str(input).unwrap();
    board.reconstruct();
    board.to_string()
  }

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "290521");
  }

  #[test]
  fn small_part1() {
    assert_eq!(part1(SMALL), "50104");
  }

  #[test]
  fn large_part1() {
    assert_eq!(part1(LARGE), "1853455");
  }

  #[test]
  fn example_reconstruction() {
    assert_eq!(solved(EXAMPLE), "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n");
  }

  #[test]
  fn large_reconstruction() {
    assert_eq!(solved(LARGE), LARGE_DEDUCED);
  }

  #[test]
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "662985");
  }

  #[test]
  fn large_part2() {
    assert_eq!(part2(LARGE), "2663193");
  }

  #[test]
  fn example_loop() {
    let mut board = Mainboard::from_str(EXAMPLE).unwrap();
    assert!(board.close_loop());
    assert_eq!(board.to_string(), "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n");
  }

  #[test]
  fn loop_from_nothing() {
    let mut board = Mainboard::from_str("..\n..").unwrap();
    assert!(board.close_loop());
    assert_eq!(board.to_string(), "F7\nLJ\n");
  }

  #[test]
  fn impossible_loop() {
    assert!(!Mainboard::from_str("...").unwrap().close_loop());
  }

  #[test]
  fn single_tile_is_unknown() {
    assert_eq!(part1("."), "0");
  }

  #[test]
  fn corner_tile_forced() {
    assert_eq!(solved("..\n.."), "F7\nLJ\n");
  }

  fn side_char(state: Option<bool>, enable: char, disable: char) -> char {
    match state {
      Some(true) => enable,
      Some(false) => disable,
      None => '.',
    }
  }

  #[test]
  fn deduction_is_exhaustively_legal() {
    let options = [Some(true), Some(false), None];

    for &a in &options {
      for &b in &options {
        for &l in &options {
          for &r in &options {
            let neighbor = |c| Junction::from(c as u8);
            let (above, below) = (neighbor(side_char(a, '|', '-')), neighbor(side_char(b, '|', '-')));
            let (left, right) = (neighbor(side_char(l, '-', '|')), neighbor(side_char(r, '-', '|')));

            let mut node = Junction::from(b'.');
            let changed = node.deduce_from_neighbors(above, below, left, right);
            assert_eq!(changed, !node.is_damaged());

            let known = [a, b, l, r];
            let enabled = known.iter().filter(|s| **s == Some(true)).count();
            let disabled = known.iter().filter(|s| **s == Some(false)).count();
            let determined = (enabled == 2 || disabled == 2) && enabled <= 2 && disabled <= 2;
            assert_eq!(changed, determined, "{known:?}");

            if changed {
              let (up, down, lft, rgt) = match node.to_char() {
                '|' => (true, true, false, false),
                '-' => (false, false, true, true),
                'F' => (false, true, false, true),
                '7' => (false, true, true, false),
                'L' => (true, false, false, true),
                'J' => (true, false, true, false),
                other => panic!("illegal shape {other:?} for {known:?}"),
              };
              for (got, want) in [up, down, lft, rgt].into_iter().zip(known) {
                assert!(want.is_none_or(|w| w == got), "{known:?} -> {}", node.to_char());
              }
            }

            let before = node;
            assert!(!node.deduce_from_neighbors(above, below, left, right));
            assert_eq!(node, before);
          }
        }
      }
    }
  }
}

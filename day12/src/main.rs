mod map;
mod node;
mod zoom;

use std::collections::HashMap;
use std::path::Path;
use std::{env, fs};

use map::Map;
use zoom::Zoom;

const EXPANSIONS: usize = 8;

type Rooms = HashMap<char, Map>;

fn parse(input: &str) -> (Rooms, Rooms) {
  let mut pictures = Rooms::new();
  let mut templates = Rooms::new();
  let blocks: Vec<&str> = input
    .split("\n\n")
    .map(|block| block.trim_matches('\n'))
    .filter(|block| !block.is_empty())
    .collect();

  for room in blocks.chunks(3) {
    let [header, template, picture] = room else {
      panic!("incomplete room: {room:?}");
    };
    let name = header
      .strip_prefix("Room \"")
      .and_then(|rest| rest.chars().next())
      .unwrap_or_else(|| panic!("bad room header: {header}"));
    templates.insert(name, Map::new(template));
    pictures.insert(name, Map::new(picture));
  }

  (pictures, templates)
}

fn part1(input: &str) -> String {
  let (pictures, templates) = parse(input);
  let mut zoom = Zoom::new(&pictures);
  for _ in 0..=EXPANSIONS {
    zoom.zoom(&templates);
  }
  zoom.result().expect("room T has no west-east path").to_string()
}

fn part2(input: &str) -> String {
  let _ = input;
  todo!("day 12 part 2")
}

/// `cargo run -p day12 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 12`)", path.display()));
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
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "19472200");
  }

  #[test]
  fn parses_rooms_separated_by_extra_blank_lines() {
    let spaced = EXAMPLE.replace("\n\nRoom", "\n\n\nRoom");

    assert_eq!(part1(&spaced), "19472200");
  }

  #[test]
  #[ignore = "fill in the example and expected answer"]
  fn example_part2() {
    assert_eq!(part2(EXAMPLE), "");
  }
}

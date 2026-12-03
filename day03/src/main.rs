use std::path::Path;
use std::{env, fs};

mod grid;
mod tilt_grid;

fn part1(input: &str) -> String {
  let mut grid = grid::Grid::default();
  let mut n = 0;

  for (i, line) in input.lines().enumerate() {
    for (j, c) in line.bytes().enumerate() {
      if b'#' != c {
        continue;
      }

      n += grid.get_squares(i, j);
      grid.insert(i, j);
    }
  }

  n.to_string()
}

fn part2(input: &str) -> String {
  let mut grid = tilt_grid::TiltGrid::default();
  let mut n = 0;

  for (i, line) in input.lines().filter(|s| !s.is_empty()).enumerate() {
    for (j, c) in line.bytes().enumerate() {
      if b'#' != c {
        continue;
      }

      n += grid.get_squares(i, j);
      grid.insert(i, j);
    }
  }

  n.to_string()
}

/// `cargo run -p day03 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 3`)", path.display()));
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

  /// Example maps from the puzzle text, with the number of squares each
  /// contains.
  const PART1_EXAMPLES: &[(&str, &str)] = &[
    // one square each
    ("#...#\n.....\n.....\n.....\n#...#\n", "1"),
    (".#..#\n.....\n.....\n.#..#\n.....\n", "1"),
    (".....\n.....\n.##..\n.##..\n.....\n", "1"),
    ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", "1"),
    // two squares each
    ("#..#\n.##.\n.##.\n#..#\n", "2"),
    ("#...#\n.....\n..#.#\n.....\n#.#.#\n", "2"),
    ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", "2"),
    (".##..\n.##.#\n.....\n#.##.\n..##.\n", "2"),
    // four small squares and one large
    ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", "5"),
    // every square in a full 5x5 grid
    ("#####\n#####\n#####\n#####\n#####\n", "30"),
  ];

  #[test]
  fn example_part1() {
    for (map, expected) in PART1_EXAMPLES {
      assert_eq!(part1(map), *expected, "map:\n{map}");
    }
  }

  /// Part 2 example maps (squares at any rotation), with the number of
  /// squares each contains.
  const PART2_EXAMPLES: &[(&str, &str)] = &[
    // one square each
    ("#...#\n.....\n.....\n.....\n#...#\n", "1"),
    (".#...\n....#\n.....\n#....\n...#.\n", "1"),
    ("..#..\n.....\n#...#\n.....\n..#..\n", "1"),
    ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", "1"),
    // four small squares, a medium square and a large square
    ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", "6"),
    ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", "6"),
    ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", "5"),
    // every square in a full 7x7 grid
    ("#######\n#######\n#######\n#######\n#######\n#######\n#######\n", "196"),
  ];

  #[test]
  fn example_part2() {
    for (map, expected) in PART2_EXAMPLES {
      assert_eq!(part2(map), *expected, "map:\n{map}");
    }
  }
}

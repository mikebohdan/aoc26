use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::{env, fs};

mod grid;

use grid::{Grid, Point};

type SimpleGraph<'a> = HashMap<&'a str, HashSet<&'a str>>;

struct NodeLongestPath<'a>(&'a str, usize);

impl<'a> PartialEq for NodeLongestPath<'a> {
  fn eq(&self, other: &Self) -> bool { self.1 == other.1 }
}

impl<'a> Eq for NodeLongestPath<'a> {}

#[allow(clippy::non_canonical_partial_ord_impl)]
impl<'a> PartialOrd for NodeLongestPath<'a> {
  fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { self.1.partial_cmp(&other.1) }
}

impl<'a> Ord for NodeLongestPath<'a> {
  fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.1.cmp(&other.1) }
}

fn part1(input: &str) -> String {
  let graph = parse(input);

  graph
    .keys()
    .map(|k| NodeLongestPath(k, logest_path(&graph, k)))
    .min()
    .unwrap()
    .0
    .to_string()
}

fn parse(s: &str) -> SimpleGraph<'_> {
  s.lines()
    .filter(|line| !line.is_empty())
    .map(|line| {
      line
        .split_once('-')
        .unwrap_or_else(|| panic!("missing '-' in line {line:?}"))
    })
    .fold(HashMap::new(), |mut acc, (k, w)| {
      for node in w.split(',') {
        acc.entry(k).or_default().insert(node);
        acc.entry(node).or_default().insert(k);
      }
      acc
    })
}

fn logest_path<'a>(graph: &SimpleGraph<'a>, node: &'a str) -> usize {
  grid::distances(graph, node).into_values().max().unwrap_or(0)
}

fn locate(input: &str, anchors: &[(&str, Point); 3], target: &str) -> String {
  let (x, y) = Grid::new(&parse(input)).locate(anchors, target);
  format!("{x},{y}")
}

fn part2(input: &str) -> String {
  let anchors = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
  locate(input, &anchors, "2026")
}

/// `cargo run -p day06 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 6`)", path.display()));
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

  #[test]
  fn parse_links_both_directions() {
    let graph = parse(EXAMPLE);
    assert_eq!(graph.len(), 9);
    assert_eq!(graph["6"], HashSet::from(["1", "5", "8", "9"]));
    assert_eq!(graph["8"], HashSet::from(["3", "6", "7"]));
    assert_eq!(graph.values().map(HashSet::len).sum::<usize>(), 24);
  }

  #[test]
  fn example_part1() {
    assert_eq!(part1(EXAMPLE), "6");
  }

  #[test]
  fn example_part2() {
    let anchors = [("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))];
    assert_eq!(locate(EXAMPLE, &anchors, "7"), "12,22");
  }
}

pub const BLOCKED: u64 = u64::MAX;

#[derive(Clone, Copy, Debug)]
pub enum Side {
  North,
  East,
  South,
  West,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
  pub west_east: u64,
  pub west_north: u64,
  pub north_east: u64,
  pub south_east: u64,
  pub west_south: u64,
  pub north_south: u64,
}

impl Node {
  pub fn new_space() -> Self {
    Self::uniform(1)
  }

  pub fn new_wall() -> Self {
    Self::uniform(BLOCKED)
  }

  fn uniform(length: u64) -> Self {
    Self {
      west_east: length,
      west_north: length,
      north_east: length,
      south_east: length,
      west_south: length,
      north_south: length,
    }
  }

  pub fn passes(&self) -> [(Side, Side, u64); 6] {
    use Side::{East, North, South, West};
    [
      (West, East, self.west_east),
      (West, North, self.west_north),
      (North, East, self.north_east),
      (South, East, self.south_east),
      (West, South, self.west_south),
      (North, South, self.north_south),
    ]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn lengths(node: Node) -> [u64; 6] {
    node.passes().map(|(_, _, length)| length)
  }

  #[test]
  fn space_costs_one_in_every_direction() {
    assert_eq!(lengths(Node::new_space()), [1; 6]);
  }

  #[test]
  fn wall_blocks_every_direction() {
    assert_eq!(lengths(Node::new_wall()), [BLOCKED; 6]);
  }

  #[test]
  fn passes_cover_each_pair_of_sides_once() {
    let mut pairs: Vec<(usize, usize)> = Node::new_space()
      .passes()
      .iter()
      .map(|&(a, b, _)| ((a as usize).min(b as usize), (a as usize).max(b as usize)))
      .collect();
    pairs.sort();
    assert_eq!(pairs, [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]);
  }
}

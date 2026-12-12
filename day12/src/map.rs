use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashMap},
};

use crate::node::{BLOCKED, Node, Side};

#[derive(Debug)]
pub struct Map {
  template: Vec<Vec<char>>,
}

impl Map {
  pub fn new(picture: &str) -> Self {
    let template: Vec<Vec<char>> = picture.lines().map(|line| line.chars().collect()).collect();
    assert!(
      template.iter().all(|row| row.len() == template.len()),
      "template must be square"
    );
    Self { template }
  }

  pub fn wrap(&self, zoom: &HashMap<char, Node>) -> Node {
    let graph = self.graph(zoom);
    let [north, east, south, west] = self.doors();
    let from_west = shortest(&graph, west);
    let from_north = shortest(&graph, north);
    let from_east = shortest(&graph, east);

    Node {
      west_east: from_west[east],
      west_north: from_west[north],
      north_east: from_north[east],
      south_east: from_east[south],
      west_south: from_west[south],
      north_south: from_north[south],
    }
  }

  fn horizontal(&self, row: usize, col: usize) -> usize {
    row * self.template.len() + col
  }

  fn vertical(&self, row: usize, col: usize) -> usize {
    let size = self.template.len();
    (size + 1) * size + row * (size + 1) + col
  }

  fn door(&self, row: usize, col: usize, side: Side) -> usize {
    match side {
      Side::North => self.horizontal(row, col),
      Side::East => self.vertical(row, col + 1),
      Side::South => self.horizontal(row + 1, col),
      Side::West => self.vertical(row, col),
    }
  }

  fn doors(&self) -> [usize; 4] {
    let last = self.template.len() - 1;
    let middle = self.template.len() / 2;
    [
      self.door(0, middle, Side::North),
      self.door(middle, last, Side::East),
      self.door(last, middle, Side::South),
      self.door(middle, 0, Side::West),
    ]
  }

  fn graph(&self, zoom: &HashMap<char, Node>) -> Vec<Vec<(usize, u64)>> {
    let size = self.template.len();
    let mut graph = vec![Vec::new(); 2 * size * (size + 1)];

    for (row, names) in self.template.iter().enumerate() {
      for (col, name) in names.iter().enumerate() {
        for (from, to, length) in zoom[name].passes() {
          if length == BLOCKED {
            continue;
          }
          let from = self.door(row, col, from);
          let to = self.door(row, col, to);
          graph[from].push((to, length));
          graph[to].push((from, length));
        }
      }
    }

    graph
  }
}

fn shortest(graph: &[Vec<(usize, u64)>], start: usize) -> Vec<u64> {
  let mut lengths = vec![BLOCKED; graph.len()];
  let mut queue = BinaryHeap::from([Reverse((0, start))]);
  lengths[start] = 0;

  while let Some(Reverse((length, from))) = queue.pop() {
    if length > lengths[from] {
      continue;
    }
    for &(to, step) in &graph[from] {
      let next = length + step;
      if next < lengths[to] {
        lengths[to] = next;
        queue.push(Reverse((next, to)));
      }
    }
  }

  lengths
}

#[cfg(test)]
mod tests {
  use super::*;

  fn zoom() -> HashMap<char, Node> {
    HashMap::from([('.', Node::new_space()), ('#', Node::new_wall())])
  }

  #[test]
  fn open_square_costs_its_width_between_any_sides() {
    let node = Map::new("...\n...\n...").wrap(&zoom());

    assert_eq!(node.passes().map(|(_, _, length)| length), [3; 6]);
  }

  #[test]
  fn solid_square_is_a_wall() {
    assert_eq!(Map::new("###\n###\n###").wrap(&zoom()), Node::new_wall());
  }

  #[test]
  fn corridor_connects_only_its_two_ends() {
    let node = Map::new("###\n...\n###").wrap(&zoom());

    assert_eq!(
      node,
      Node {
        west_east: 3,
        ..Node::new_wall()
      }
    );
  }

  #[test]
  fn prefers_longer_route_with_cheaper_cells() {
    let mut zoom = zoom();
    zoom.insert(
      'x',
      Node {
        west_east: 100,
        west_north: 100,
        north_east: 100,
        south_east: 100,
        west_south: 100,
        north_south: 100,
      },
    );

    assert_eq!(Map::new("...\n.x.\n...").wrap(&zoom).west_east, 5);
  }
}

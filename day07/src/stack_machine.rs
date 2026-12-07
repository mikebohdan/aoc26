use std::collections::{HashMap, HashSet};

use crate::coordinates::{Coordinates, Position};

enum Node<'a> {
  /// Known from an `at` line, or solved and cached.
  Value(i64, i64),
  /// Every way to derive a location that isn't known yet.
  Recipes(Vec<Position<'a>>),
}

#[derive(Clone, Copy)]
enum Instruction<'a> {
  /// Location being solved and the index of its next recipe to try.
  Store(&'a str, usize),
  Adjust(&'a str, i64, i64),
  Average(&'a str, &'a str),
}

pub struct StackMachine<'a> {
  mem:     HashMap<&'a str, Node<'a>>,
  stack:   Vec<Instruction<'a>>,
  /// Result of the last command: a value, or `None` if it failed.
  data:    Vec<Option<(i64, i64)>>,
  /// Locations with a `Store` on the stack.
  visited: HashSet<&'a str>,
}

impl<'a> StackMachine<'a> {
  pub fn new(coordinates: Vec<Coordinates<'a>>) -> Self {
    let mut mem = HashMap::new();

    for Coordinates { name, position } in coordinates {
      let node = mem.entry(name).or_insert_with(|| Node::Recipes(Vec::new()));
      match (node, position) {
        (node, Position::Exact(x, y)) => *node = Node::Value(x, y),
        (Node::Recipes(recipes), position) => recipes.push(position),
        (Node::Value(..), _) => {}
      }
    }

    Self {
      mem,
      stack: Vec::new(),
      data: Vec::new(),
      visited: HashSet::new(),
    }
  }

  pub fn coord(&mut self, location: &'a str) -> Option<(i64, i64)> {
    if self.value(location).is_none() {
      self.load(location);
    }
    while let Some(instruction) = self.stack.pop() {
      self.step(instruction);
    }
    self.data.clear();
    self.value(location)
  }

  fn value(&self, name: &str) -> Option<(i64, i64)> {
    match self.mem.get(name)? {
      &Node::Value(x, y) => Some((x, y)),
      Node::Recipes(_) => None,
    }
  }

  /// Opens a `Store` frame for an unsolved location. Pushes `None` instead if
  /// it's already on the stack (a cycle) or no line defines it.
  fn load(&mut self, name: &'a str) {
    if self.mem.contains_key(name) && self.visited.insert(name) {
      self.stack.push(Instruction::Store(name, 0));
    } else {
      self.data.push(None);
    }
  }

  fn step(&mut self, instruction: Instruction<'a>) {
    use Instruction::*;

    match instruction {
      Store(name, next) => {
        if let Some(Some((x, y))) = self.data.pop() {
          self.mem.insert(name, Node::Value(x, y));
          self.visited.remove(name);
          return;
        }
        let recipe = match self.mem.get(name) {
          Some(Node::Recipes(recipes)) => recipes.get(next).copied(),
          _ => None,
        };
        let Some(recipe) = recipe else {
          self.visited.remove(name);
          self.data.push(None);
          return;
        };
        self.stack.push(Store(name, next + 1));
        match recipe {
          Position::Exact(x, y) => self.data.push(Some((x, y))),
          Position::Relative(dx, dy, from) => self.stack.push(Adjust(from, dx, dy)),
          Position::Between(a, b) => self.stack.push(Average(a, b)),
        }
      }
      // A `None` on top means a dependency failed: drop the command and leave
      // the `None` for the nearest `Store`.
      Adjust(..) | Average(..) if self.data.last() == Some(&None) => {}
      Adjust(from, dx, dy) => match self.value(from) {
        Some((x, y)) => self.data.push(Some((x + dx, y + dy))),
        None => {
          self.stack.push(instruction);
          self.load(from);
        }
      },
      Average(a, b) => match (self.value(a), self.value(b)) {
        (Some((xa, ya)), Some((xb, yb))) => self.data.push(Some(((xa + xb) / 2, (ya + yb) / 2))),
        (va, _) => {
          self.stack.push(instruction);
          self.load(if va.is_none() { a } else { b });
        }
      },
    }
  }
}

#[cfg(test)]
mod test {
  use super::*;

  fn machine(input: &str) -> StackMachine<'_> {
    StackMachine::new(input.lines().map(|l| Coordinates::parse(l).unwrap()).collect())
  }

  #[test]
  fn skips_cyclic_recipe() {
    let mut m = machine("X is +1,+1 from A\nA is +0,+0 from X\nA is between B and C\nB is at 0,0\nC is at 4,6");
    assert_eq!(m.coord("X"), Some((3, 4)));
  }

  #[test]
  fn failure_inside_a_cycle_is_not_cached() {
    let mut m = machine("X is between A and B\nA is +1,+0 from B\nA is +0,+0 from C\nB is +1,+0 from A\nC is at 10,0");
    assert_eq!(m.coord("X"), Some((10, 0)));
    assert_eq!(m.coord("B"), Some((11, 0)));
  }

  #[test]
  fn skips_recipe_with_unknown_ref() {
    let mut m = machine("X is +1,+1 from NOPE\nX is +1,+1 from A\nA is at 1,2");
    assert_eq!(m.coord("X"), Some((2, 3)));
  }

  #[test]
  fn unsolvable_cycle() {
    let mut m = machine("X is +1,+1 from A\nA is +1,+1 from X");
    assert_eq!(m.coord("X"), None);
  }
}

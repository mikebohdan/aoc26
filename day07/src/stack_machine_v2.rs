use std::collections::{HashMap, HashSet};

use crate::coordinates::{Coordinates, Position};

pub struct StackMachine<'a> {
  mem:     HashMap<&'a str, Node<'a>>,
  stack:   Vec<Instruction<'a>>,
  data:    Vec<(i64, i64)>,
  visited: HashSet<&'a str>,
}

enum Node<'a> {
  Val(i64, i64),
  Instructions(Vec<Instruction<'a>>),
}

#[derive(Clone, Copy)]
enum Instruction<'a> {
  Store(&'a str, usize),
  Adjust(&'a str, i64, i64),
  Average(&'a str, &'a str),
}

impl<'a> Default for Node<'a> {
  fn default() -> Self { Self::Instructions(Vec::new()) }
}

impl<'a> Node<'a> {
  fn adjust_position(&mut self, position: Position<'a>) {
    let instruction = match position {
      Position::Exact(x, y) => {
        self.store(x, y);
        return;
      }
      Position::Relative(dx, dy, name) => Instruction::Adjust(name, dx, dy),
      Position::Between(a, b) => Instruction::Average(a, b),
    };
    if let Self::Instructions(instructions) = self {
      instructions.push(instruction);
    }
  }

  fn store(&mut self, x: i64, y: i64) {
    if let Self::Val(..) = self {
      return;
    }
    *self = Self::Val(x, y);
  }
}

impl<'a> StackMachine<'a> {
  pub fn new(coordinates: Vec<Coordinates<'a>>) -> Self {
    let mut mem: HashMap<&str, Node<'_>> = HashMap::new();

    for coord in coordinates {
      mem.entry(coord.name).or_default().adjust_position(coord.position);
    }

    Self {
      mem,
      stack: Vec::new(),
      data: Vec::new(),
      visited: HashSet::new(),
    }
  }

  pub fn coord(&mut self, location: &'a str) -> Option<(i64, i64)> {
    self.load(location);

    while let Some(cmd) = self.stack.pop() {
      match cmd {
        Instruction::Store(name, ..) => {
          let (x, y) = self.data.pop()?;
          self.mem.get_mut(name).expect("Unknown location.").store(x, y);
        }
        Instruction::Adjust(..) => todo!(),
        Instruction::Average(..) => todo!(),
      }
    }

    if let Node::Val(x, y) = self.mem.get(location)? {
      Some((*x, *y))
    } else {
      None
    }
  }

  fn load(&mut self, location: &'a str) -> bool {
    match self.mem.get(location) {
      Some(&Node::Val(x, y)) => self.data.push((x, y)),
      Some(Node::Instructions(_)) => {
        if !self.visited.insert(location) {
          return false;
        }
        self.stack.push(Instruction::Store(location, 0));
      }
      None => panic!("Unknown location: {location}"),
    }
    true
  }
}

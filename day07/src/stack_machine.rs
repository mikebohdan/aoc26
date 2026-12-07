use std::collections::HashMap;

use crate::coordinates::{Coordinates, Position};

type Memory<'a> = HashMap<&'a str, Position<'a>>;

enum Instruction<'a> {
  Read(&'a str),
  Adjust(i64, i64),
  MidPoint,
}

pub struct StackMachine<'a> {
  mem: Memory<'a>,
}

impl<'a> StackMachine<'a> {
  pub fn new(coordinates: Vec<Coordinates<'a>>) -> Self {
    Self {
      mem: HashMap::from_iter(coordinates.into_iter().map(From::from)),
    }
  }

  pub fn coord(&self, location: &str) -> Option<(i64, i64)> {
    use Instruction::*;

    let mut instructions = Vec::from([Instruction::Read(location)]);
    let mut data = Vec::new();

    while let Some(instruction) = instructions.pop() {
      match instruction {
        Read(name) => {
          let position = self.mem.get(name)?;
          eval_position(position, &mut instructions, &mut data);
        }
        Adjust(dx, dy) => {
          let (x, y) = data.last_mut()?;
          *x += dx;
          *y += dy;
        }
        MidPoint => {
          let (xa, ya) = data.pop()?;
          let (xb, yb) = data.last_mut()?;
          *xb = (*xb + xa) / 2;
          *yb = (*yb + ya) / 2;
        }
      }
    }
    data.pop()
  }
}

fn eval_position<'p, 'i>(position: &Position<'p>, instructions: &mut Vec<Instruction<'i>>, data: &mut Vec<(i64, i64)>)
where
  'p: 'i,
{
  match position {
    Position::Exact(x, y) => {
      data.push((*x, *y));
    }
    Position::Relative(dx, dy, sign1) => {
      instructions.push(Instruction::Adjust(*dx, *dy));
      instructions.push(Instruction::Read(sign1));
    }
    Position::Between(a, b) => {
      instructions.push(Instruction::MidPoint);
      instructions.push(Instruction::Read(a));
      instructions.push(Instruction::Read(b));
    }
  }
}

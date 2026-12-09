use std::ffi::NulError;
use std::fmt;
use std::str::FromStr;

use crate::junction::Junction;
use crate::printable::Printable;

#[derive(Default)]
pub struct Mainboard {
  inner: Vec<Vec<Junction>>,
  rows: usize,
  cols: usize,
}

impl Mainboard {
  pub fn reconstruct(&mut self) {
    for i in 0..self.rows {
      for j in 0..self.cols {
        if self.inner[i][j].is_damaged() {
          self.reconstruct_dfs(i, j);
        }
      }
    }
  }

  fn new(board: Vec<Vec<Junction>>) -> Self {
    let rows = board.len();
    let cols = board[0].len();

    Self {
      inner: board,
      rows,
      cols,
    }
  }

  fn reconstruct_dfs(&mut self, i: usize, j: usize) {
    let mut q = vec![(i, j)];
    let mut next = Vec::with_capacity(4);

    while let Some((i, j)) = q.pop() {
      next.clear();

      let above = self.get_above(i, j, &mut next).unwrap_or_default();
      let below = self.get_below(i, j, &mut next).unwrap_or_default();
      let left = self.get_left(i, j, &mut next).unwrap_or_default();
      let right = self.get_right(i, j, &mut next).unwrap_or_default();

      let node = &mut self.inner[i][j];

      if node.deduce_from_neighbors(above, below, left, right) {
        q.append(&mut next);
      }
    }
  }

  #[inline]
  fn get_above(&self, i: usize, j: usize, next: &mut Vec<(usize, usize)>) -> Option<Junction> {
    let i = i.checked_sub(1)?;
    let val = self.inner.get(i)?.get(j)?;
    next.push((i, j));
    Some(*val)
  }

  #[inline]
  fn get_below(&self, i: usize, j: usize, next: &mut Vec<(usize, usize)>) -> Option<Junction> {
    let i = i + 1;
    let val = self.inner.get(i)?.get(j)?;
    next.push((i, j));
    Some(*val)
  }

  #[inline]
  fn get_left(&self, i: usize, j: usize, next: &mut Vec<(usize, usize)>) -> Option<Junction> {
    let j = j.checked_sub(1)?;
    let val = self.inner.get(i)?.get(j)?;
    next.push((i, j));
    Some(*val)
  }

  #[inline]
  fn get_right(&self, i: usize, j: usize, next: &mut Vec<(usize, usize)>) -> Option<Junction> {
    let j = j + 1;
    let val = self.inner.get(i)?.get(j)?;
    next.push((i, j));
    Some(*val)
  }
}

impl Printable for Mainboard {
  fn print_cost(&self) -> usize {
    self
      .inner
      .iter()
      .enumerate()
      .flat_map(|(i, row)| {
        row
          .iter()
          .enumerate()
          .map(move |(j, t)| t.print_cost() * (1 + i + 1000 * j))
      })
      .sum()
  }
}

impl FromStr for Mainboard {
  type Err = NulError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Ok(Mainboard::new(
      s.lines()
        .filter(|s| !s.is_empty())
        .map(|line| line.bytes().map(Junction::from).collect())
        .collect(),
    ))
  }
}

impl fmt::Display for Mainboard {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    for row in &self.inner {
      for j in row {
        write!(f, "{}", j.to_char())?;
      }
      writeln!(f)?;
    }
    Ok(())
  }
}

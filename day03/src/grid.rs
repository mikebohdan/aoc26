use std::collections::{HashMap, HashSet};

type Point = (usize, usize);

#[derive(Default)]
pub struct Grid {
  diagonals: HashMap<i128, HashSet<Point>>,
}

impl Grid {
  pub fn insert(&mut self, i: usize, j: usize) {
    let d = Self::diagonal(i, j);
    self.diagonals.entry(d).or_default().insert((i, j));
  }

  pub fn get_squares(&self, i: usize, j: usize) -> u64 {
    let Some(diagonal) = self.diagonals.get(&Self::diagonal(i, j)) else {
      return 0;
    };
    let mut n = 0;

    for &(i1, j1) in diagonal {
      if self.contains(i1, j) && self.contains(i, j1) {
        n += 1;
      }
    }

    n
  }

  #[inline]
  fn contains(&self, i: usize, j: usize) -> bool {
    let d = Self::diagonal(i, j);
    let Some(diagonal) = self.diagonals.get(&d) else {
      return false;
    };

    diagonal.contains(&(i, j))
  }

  #[inline]
  fn diagonal(i: usize, j: usize) -> i128 { i as i128 - j as i128 }
}

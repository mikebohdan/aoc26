use std::collections::VecDeque;

use crate::bitset::{self, Bitset};

#[derive(Default)]
pub struct Map {
  inner:  Vec<u64>,
  row:    usize,
  start:  usize,
  finish: usize,
}

impl Map {
  pub fn parse(input: Vec<Vec<u8>>) -> Option<Self> {
    let col = input.len();
    let row = input.first()?.len();

    if row == 0 {
      return None;
    }

    let mut inner = vec![0; col * row];
    let mut start = 0;
    let mut finish = 0;

    #[allow(clippy::needless_range_loop)]
    for i in 0..col {
      for j in 0..row {
        let pos = i * row + j;

        inner[pos] = match input[i][j] {
          b'@' => {
            start = pos;
            u64::MAX
          }
          b'S' => {
            finish = pos;
            u64::MAX
          }
          b'.' => u64::MAX,
          _ => 0,
        };
      }
    }

    Some(Self {
      inner,
      start,
      finish,
      row,
    })
  }

  #[inline]
  pub fn optimal_path(&mut self) -> u64 {
    let steps = match bitset::calc_size(self.inner.len()) {
      0..=1 => self.calc_path::<1>(),
      2..=4 => self.calc_path::<4>(),
      5..=8 => self.calc_path::<8>(),
      9..=16 => self.calc_path::<16>(),
      17..=32 => self.calc_path::<32>(),
      33..=64 => self.calc_path::<64>(),
      _ => unreachable!("Map size is too big."),
    };

    steps.expect("Shelter is unreachable.")
  }

  fn calc_path<const N: usize>(&self) -> Option<u64> {
    let mut seen = Bitset::<N>::new();
    let mut q = VecDeque::from([(self.start, 0)]);

    seen.insert(self.start);

    while let Some((pos, steps)) = q.pop_front() {
      if pos == self.finish {
        return Some(steps);
      }

      for next in self.get_next(pos) {
        if self.inner[next] != 0 && seen.insert(next) {
          q.push_back((next, steps + 1));
        }
      }
    }

    None
  }

  #[inline]
  fn get_next(&self, pos: usize) -> impl Iterator<Item = usize> {
    let w = self.row;
    let n = self.inner.len();
    let x = pos % w;

    [
      (pos >= w).then(|| pos - w),    // Above
      (x > 0).then(|| pos - 1),       // Left
      (x + 1 < w).then(|| pos + 1),   // Right
      (pos + w < n).then(|| pos + w), // Below
    ]
    .into_iter()
    .flatten()
  }
}

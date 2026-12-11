use std::collections::VecDeque;

use crate::bitset::{self, Bitset};

pub type Pos = (usize, usize);

#[derive(Default)]
pub struct Map {
  inner:            Vec<Vec<u8>>,
  row:              usize,
  pub(super) start: Pos,
}

impl Map {
  pub fn parse(input: Vec<Vec<u8>>) -> Option<Self> {
    let row = input.first()?.len();

    if row == 0 {
      return None;
    }

    let start = input
      .iter()
      .enumerate()
      .find_map(|(i, row)| row.iter().position(|&v| v == b'@').map(|j| (i, j)))?;

    Some(Self {
      inner: input,
      start,
      row,
    })
  }

  #[inline]
  pub(super) fn is_crystal(&self, (i, j): Pos) -> bool { self.inner[i][j] == b'#' }

  #[inline]
  pub(super) fn is_shelter(&self, (i, j): Pos) -> bool { self.inner[i][j] == b'S' }

  #[inline]
  pub fn optimal_path(&self) -> u64 {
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

    seen.insert(self.as_linear_pos(self.start));

    while let Some((pos, steps)) = q.pop_front() {
      if self.is_shelter(pos) {
        return Some(steps);
      }

      for next in self.get_next(pos) {
        if !self.is_crystal(next) && seen.insert(self.as_linear_pos(next)) {
          q.push_back((next, steps + 1));
        }
      }
    }

    None
  }

  pub(super) fn distances(&self) -> Vec<u64> {
    let mut dist = vec![u64::MAX; self.len()];
    let mut q = VecDeque::new();

    for (i, line) in self.inner.iter().enumerate() {
      for j in (0..line.len()).filter(|&j| line[j] == b'S') {
        let pos = self.as_linear_pos((i, j));

        dist[pos] = 0;
        q.push_back(pos);
      }
    }

    while let Some(pos) = q.pop_front() {
      for next in self.get_next(self.to_pos(pos)).filter(|&next| !self.is_crystal(next)) {
        let next = self.as_linear_pos(next);

        if dist[next] == u64::MAX {
          dist[next] = dist[pos] + 1;
          q.push_back(next);
        }
      }
    }

    dist
  }

  #[inline]
  pub fn len(&self) -> usize { self.row * self.inner.len() }

  #[inline]
  pub(super) fn get_next(&self, (i, j): Pos) -> impl Iterator<Item = Pos> {
    let h = self.inner.len();
    let w = self.row;

    [
      (i > 0).then(|| (i - 1, j)),     // Above
      (j > 0).then(|| (i, j - 1)),     // Left
      (j + 1 < w).then(|| (i, j + 1)), // Right
      (i + 1 < h).then(|| (i + 1, j)), // Below
    ]
    .into_iter()
    .flatten()
  }

  #[inline]
  pub(super) fn step(&self, pos: usize, (di, dj): (isize, isize)) -> usize {
    let (i, j) = self.to_pos(pos);

    i.checked_add_signed(di)
      .zip(j.checked_add_signed(dj))
      .filter(|&(ni, nj)| ni < self.inner.len() && nj < self.row && !self.is_crystal((ni, nj)))
      .map_or(pos, |next| self.as_linear_pos(next))
  }

  #[inline]
  pub(super) fn to_pos(&self, pos: usize) -> Pos { (pos / self.row, pos % self.row) }

  #[inline]
  pub(super) fn as_linear_pos(&self, (i, j): Pos) -> usize { self.row * i + j }
}

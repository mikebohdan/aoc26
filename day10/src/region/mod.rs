use std::collections::HashMap;

use crate::region::map::Map;

mod map;

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, -1), (0, 1), (1, 0)];

#[derive(Default)]
pub struct Region {
  maps: Vec<Map>,
}

impl Region {
  pub fn parse<'i, I>(input: I) -> Option<Self>
  where
    I: Iterator<Item = &'i str>,
  {
    let rows = Self::trim_borders(input)?;
    let cols = Self::transpose(&rows)?;

    let maps = cols
      .split(|col| col.iter().all(|&c| c == b'#'))
      .filter(|part| !part.is_empty())
      .map(|part| Map::parse(part.to_vec()))
      .collect::<Option<Vec<_>>>()?;

    if maps.is_empty() {
      return None;
    }

    Some(Self { maps })
  }

  pub fn calc_total_instruction_len(&mut self) -> u64 { self.maps.iter().map(Map::optimal_path).sum() }

  fn trim_borders<'i, I>(input: I) -> Option<Vec<&'i [u8]>>
  where
    I: Iterator<Item = &'i str>,
  {
    let lines = input.collect::<Vec<_>>();

    if lines.len() < 3 {
      return None;
    }

    lines[1..lines.len() - 1]
      .iter()
      .map(|line| {
        let bytes = line.as_bytes();

        bytes.get(1..bytes.len().checked_sub(1)?)
      })
      .collect()
  }

  fn transpose(rows: &[&[u8]]) -> Option<Vec<Vec<u8>>> {
    let width = rows.first()?.len();

    if rows.iter().any(|row| row.len() != width) {
      return None;
    }

    Some((0..width).map(|x| rows.iter().map(|row| row[x]).collect()).collect())
  }

  pub fn optimal_path_broadcast(&self) -> u64 {
    let dists = self.maps.iter().map(Map::distances).collect::<Vec<_>>();
    let pos = self.maps.iter().map(|m| m.as_linear_pos(m.start)).collect::<Vec<_>>();
    let mut bound = Self::estimate(&dists, &pos);

    loop {
      match self.search(&dists, &pos, 0, bound, &mut HashMap::new()) {
        Ok(steps) => return steps,
        Err(next) if next != u64::MAX => bound = next,
        Err(_) => panic!("Shelters are unreachable."),
      }
    }
  }

  fn search(
    &self,
    dists: &[Vec<u64>],
    pos: &[usize],
    steps: u64,
    bound: u64,
    seen: &mut HashMap<Vec<usize>, u64>,
  ) -> Result<u64, u64> {
    let estimate = Self::estimate(dists, pos);
    let cost = steps.saturating_add(estimate);

    if cost > bound {
      return Err(cost);
    }

    if estimate == 0 {
      return Ok(steps);
    }

    if seen.get(pos).is_some_and(|&best| best <= steps) {
      return Err(u64::MAX);
    }

    seen.insert(pos.to_vec(), steps);

    let mut next_bound = u64::MAX;

    for dir in DIRECTIONS {
      let next = pos
        .iter()
        .zip(&self.maps)
        .map(|(&p, m)| m.step(p, dir))
        .collect::<Vec<_>>();

      if next == pos {
        continue;
      }

      match self.search(dists, &next, steps + 1, bound, seen) {
        Ok(found) => return Ok(found),
        Err(cost) => next_bound = next_bound.min(cost),
      }
    }

    Err(next_bound)
  }

  #[inline]
  fn estimate(dists: &[Vec<u64>], pos: &[usize]) -> u64 {
    pos.iter().zip(dists).map(|(&p, d)| d[p]).max().unwrap_or(0)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn transpose_non_square() {
    let rows: [&[u8]; 2] = [b"abc", b"def"];

    assert_eq!(
      Region::transpose(&rows),
      Some(vec![b"ad".to_vec(), b"be".to_vec(), b"cf".to_vec()])
    );
  }

  #[test]
  fn transpose_tall() {
    let rows: [&[u8]; 3] = [b"a", b"b", b"c"];

    assert_eq!(Region::transpose(&rows), Some(vec![b"abc".to_vec()]));
  }

  #[test]
  fn transpose_ragged() {
    let rows: [&[u8]; 2] = [b"ab", b"c"];

    assert_eq!(Region::transpose(&rows), None);
  }
}

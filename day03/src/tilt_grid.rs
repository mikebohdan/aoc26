#[derive(Default)]
struct BitLine(Vec<u64>);

impl BitLine {
  fn set(&mut self, bit: usize) {
    let w = bit / 64;
    if w >= self.0.len() {
      self.0.resize(w + 1, 0);
    }
    self.0[w] |= 1 << (bit % 64);
  }

  #[inline]
  fn word(&self, w: isize) -> u64 {
    usize::try_from(w)
      .ok()
      .and_then(|w| self.0.get(w))
      .copied()
      .unwrap_or(0)
  }

  #[inline]
  fn word_at(&self, bit: isize) -> u64 {
    let (q, b) = (bit.div_euclid(64), bit.rem_euclid(64));
    let lo = self.word(q);
    if b == 0 {
      lo
    } else {
      (lo >> b) | (self.word(q + 1) << (64 - b))
    }
  }
}

#[derive(Default)]
struct Lines {
  non_neg: Vec<BitLine>,
  neg:     Vec<BitLine>,
}

impl Lines {
  fn get(&self, key: isize) -> Option<&BitLine> {
    if key >= 0 {
      self.non_neg.get(key as usize)
    } else {
      self.neg.get((-key - 1) as usize)
    }
  }

  fn get_mut(&mut self, key: isize) -> &mut BitLine {
    let (v, k) = if key >= 0 {
      (&mut self.non_neg, key as usize)
    } else {
      (&mut self.neg, (-key - 1) as usize)
    };
    if k >= v.len() {
      v.resize_with(k + 1, BitLine::default);
    }
    &mut v[k]
  }
}

#[derive(Default)]
pub struct TiltGrid {
  rows:  [Lines; 2],
  diags: Lines,
  antis: Lines,
}

impl TiltGrid {
  pub fn insert(&mut self, i: usize, j: usize) {
    self.rows[j % 2].get_mut(i as isize).set(j / 2);
    self.diags.get_mut(i as isize - j as isize).set(i);
    self.antis.get_mut((i + j) as isize).set(j);
  }

  //      0 1 2 3 4 5 6 7
  //   0  . . Q . . . . .
  //   1  . . . . . R . .
  //   2  . . . . . . . .
  //   3  . S . . . . . .
  //   4  . . . . P . . .
  //
  //   P  current tree (i, j), here (4, 4)
  //   Q  (i - di, j - di + 2t)  → along row i - di, step 2
  //   R  (i - di + t, j + t)    ↘ along a diagonal
  //   S  (i - t, j - di + t)    ↗ along an anti-diagonal
  //
  //   shown: di = 4, t = 1; t runs over 0..di
  pub fn get_squares(&self, i: usize, j: usize) -> u64 {
    let (i, j) = (i as isize, j as isize);
    let mut n = 0;

    for di in 1..=i {
      let i1 = i - di;
      let q_col = j - di;
      let Some(q) = self.rows[q_col.rem_euclid(2) as usize].get(i1) else {
        continue
      };
      let q_bit = q_col.div_euclid(2);
      let Some(r) = self.diags.get(i1 - j) else { continue };
      let Some(s) = self.antis.get(i + j - di) else { continue };

      for off in (0..di).step_by(64) {
        let mut hits = q.word_at(q_bit + off) & r.word_at(i1 + off) & s.word_at(q_col + off);
        if di - off < 64 {
          hits &= (1 << (di - off)) - 1;
        }
        n += u64::from(hits.count_ones());
      }
    }

    n
  }
}

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::*;

  fn trees(input: &str) -> Vec<(usize, usize)> {
    input
      .lines()
      .filter(|l| !l.is_empty())
      .enumerate()
      .flat_map(|(i, l)| {
        l.bytes()
          .enumerate()
          .filter(|&(_, b)| b == b'#')
          .map(move |(j, _)| (i, j))
      })
      .collect()
  }

  fn count(input: &str) -> u64 {
    let mut grid = TiltGrid::default();
    let mut n = 0;
    for (i, j) in trees(input) {
      n += grid.get_squares(i, j);
      grid.insert(i, j);
    }
    n
  }

  fn brute_force(input: &str) -> u64 {
    let trees: Vec<(i64, i64)> = trees(input).into_iter().map(|(i, j)| (i as i64, j as i64)).collect();
    let set: HashSet<_> = trees.iter().copied().collect();
    let mut all = 0;
    for (x, &(i, j)) in trees.iter().enumerate() {
      for &(i1, j1) in &trees[x + 1..] {
        let (di, dj) = (i - i1, j - j1);
        if (di + dj) % 2 != 0 {
          continue;
        }
        let r = ((i + i1 - dj) / 2, (j + j1 + di) / 2);
        let s = ((i + i1 + dj) / 2, (j + j1 - di) / 2);
        if set.contains(&r) && set.contains(&s) {
          all += 1;
        }
      }
    }
    all / 2
  }

  fn random_map(seed: u64, rows: usize, cols: usize, density: u64) -> String {
    let mut x = seed;
    let mut map = String::new();
    for _ in 0..rows {
      for _ in 0..cols {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        map.push(if (x >> 33) % 100 < density { '#' } else { '.' });
      }
      map.push('\n');
    }
    map
  }

  #[test]
  fn word_at_offsets() {
    let mut line = BitLine::default();
    for bit in [0, 3, 63, 64, 100, 130] {
      line.set(bit);
    }
    assert_eq!(line.word_at(0), 1 | 1 << 3 | 1 << 63);
    assert_eq!(line.word_at(3), 1 | 1 << 60 | 1 << 61);
    assert_eq!(line.word_at(64), 1 | 1 << 36);
    assert_eq!(line.word_at(-2), 1 << 2 | 1 << 5);
    assert_eq!(line.word_at(-64), 0);
    assert_eq!(line.word_at(-70), 0);
    assert_eq!(line.word_at(130), 1);
    assert_eq!(line.word_at(131), 0);
  }

  #[test]
  fn matches_brute_force() {
    for (seed, rows, cols) in [
      (1, 7, 7),
      (2, 12, 30),
      (3, 30, 12),
      (4, 20, 64),
      (5, 20, 65),
      (6, 25, 140),
      (7, 140, 30),
    ] {
      for density in [10, 40, 90] {
        let map = random_map(seed * 100 + density, rows, cols, density);
        assert_eq!(count(&map), brute_force(&map), "{rows}x{cols} @{density}%");
      }
    }
  }

  #[test]
  fn ragged_and_degenerate_maps() {
    for map in ["", "\n", "#", "##\n", "#\n#\n", "..\n..", "#\n.#\n..#\n...#\n"] {
      assert_eq!(count(map), brute_force(map), "{map:?}");
    }
    let ragged = "..#\n#.......#\n\n..#...#\n....#\n";
    assert_eq!(count(ragged), brute_force(ragged));
  }
}

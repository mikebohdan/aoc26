use std::collections::BTreeSet;
use std::ffi::NulError;
use std::fmt;
use std::str::FromStr;

use crate::junction::{Dir, Junction};
use crate::printable::Printable;

struct Undo {
  mark:  usize,
  added: Vec<(usize, usize)>,
}

/// Search state: the cells still to decide, and which cells are already
/// joined by a chain of traces (union-find with rollback, no compression).
struct Search {
  total:    usize,
  left:     usize,
  frontier: BTreeSet<(usize, usize)>,
  parent:   Vec<usize>,
  size:     Vec<usize>,
  history:  Vec<usize>,
}

impl Search {
  fn new(board: &Mainboard) -> Self {
    let cells = board.inner.iter().flatten();

    Self {
      total:    cells.clone().filter(|j| !j.is_obstruction()).count(),
      left:     cells.filter(|j| j.is_damaged()).count(),
      frontier: BTreeSet::new(),
      parent:   (0..board.rows * board.cols).collect(),
      size:     vec![1; board.rows * board.cols],
      history:  Vec::new(),
    }
  }

  /// Joins two chains. Closing a chain on itself is only allowed once it
  /// holds every trace on the board.
  fn join(&mut self, a: usize, b: usize) -> bool {
    let (mut ra, mut rb) = (self.find(a), self.find(b));

    if ra == rb {
      return self.size[ra] == self.total;
    }

    if self.size[ra] < self.size[rb] {
      std::mem::swap(&mut ra, &mut rb);
    }

    self.parent[rb] = ra;
    self.size[ra] += self.size[rb];
    self.history.push(rb);

    true
  }

  fn rollback(&mut self, mark: usize) {
    while self.history.len() > mark {
      let child = self.history.pop().unwrap();
      let root = self.parent[child];

      self.size[root] -= self.size[child];
      self.parent[child] = child;
    }
  }

  fn is_single_loop(&self, board: &Mainboard) -> bool {
    let first = (0..board.rows * board.cols).find(|&k| !board.inner[k / board.cols][k % board.cols].is_obstruction());

    first.is_some_and(|k| self.size[self.find(k)] == self.total)
  }

  fn find(&self, mut x: usize) -> usize {
    while self.parent[x] != x {
      x = self.parent[x];
    }

    x
  }
}

#[derive(Default)]
pub struct Mainboard {
  inner: Vec<Vec<Junction>>,
  rows:  usize,
  cols:  usize,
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

  pub fn close_loop(&mut self) -> bool {
    self.reconstruct();

    let mut search = Search::new(self);

    if search.total == 0 || !self.link_fixed(&mut search) {
      return false;
    }

    self.seed_frontier(&mut search);
    self.solve(&mut search)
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

  /// Joins the traces that are already fixed; fails if one of them points at
  /// a wall or at a trace that does not point back.
  fn link_fixed(&self, search: &mut Search) -> bool {
    for i in 0..self.rows {
      for j in 0..self.cols {
        let cell = self.inner[i][j];

        if cell.is_obstruction() || cell.is_damaged() {
          continue;
        }

        for d in Dir::ALL.into_iter().filter(|&d| cell.connects(d)) {
          let Some(n) = self.step((i, j), d) else {
            return false;
          };
          let other = self.inner[n.0][n.1];

          if other.is_damaged() {
            continue;
          }

          if !other.connects(d.opposite()) {
            return false;
          }

          if matches!(d, Dir::Down | Dir::Right) && !search.join(self.index((i, j)), self.index(n)) {
            return false;
          }
        }
      }
    }

    true
  }

  /// The damaged cells that already have an end pointing at them. With
  /// nothing fixed at all, any cell can start the loop.
  fn seed_frontier(&self, search: &mut Search) {
    for i in 0..self.rows {
      for j in 0..self.cols {
        if self.inner[i][j].is_damaged() && self.has_input((i, j)) {
          search.frontier.insert((i, j));
        }
      }
    }

    if search.frontier.is_empty() {
      let first = (0..self.rows)
        .flat_map(|i| (0..self.cols).map(move |j| (i, j)))
        .find(|&(i, j)| self.inner[i][j].is_damaged());

      search.frontier.extend(first);
    }
  }

  fn solve(&mut self, search: &mut Search) -> bool {
    if search.left == 0 {
      return search.is_single_loop(self);
    }

    let Some((cell, options)) = self.most_constrained(search) else {
      return false;
    };

    for shape in options {
      let Some(undo) = self.apply(cell, shape, search) else {
        continue;
      };

      if self.solve(search) {
        return true;
      }

      self.revert(cell, undo, search);
    }

    false
  }

  /// The frontier cell with the fewest shapes left, or `None` if the
  /// frontier is empty or one of its cells has no shape at all.
  fn most_constrained(&self, search: &Search) -> Option<((usize, usize), Vec<Junction>)> {
    let mut best: Option<((usize, usize), Vec<Junction>)> = None;

    for &cell in &search.frontier {
      let options = self.candidates(cell);

      if options.is_empty() {
        return None;
      }

      if best.as_ref().is_none_or(|(_, b)| options.len() < b.len()) {
        let forced = options.len() == 1;

        best = Some((cell, options));

        if forced {
          break;
        }
      }
    }

    best
  }

  fn apply(&mut self, cell: (usize, usize), shape: Junction, search: &mut Search) -> Option<Undo> {
    let mut undo = Undo {
      mark:  search.history.len(),
      added: Vec::new(),
    };

    self.inner[cell.0][cell.1] = shape;
    search.left -= 1;
    search.frontier.remove(&cell);

    let mut closed_early = false;

    for d in Dir::ALL.into_iter().filter(|&d| shape.connects(d)) {
      let n = self.step(cell, d).expect("shape was checked against the border");

      if self.inner[n.0][n.1].is_damaged() {
        if search.frontier.insert(n) {
          undo.added.push(n);
        }
      } else if !search.join(self.index(cell), self.index(n)) {
        closed_early = true;
        break;
      }
    }

    if closed_early || !self.neighbors_solvable(cell) {
      self.revert(cell, undo, search);
      return None;
    }

    Some(undo)
  }

  fn revert(&mut self, cell: (usize, usize), undo: Undo, search: &mut Search) {
    search.rollback(undo.mark);

    for n in undo.added {
      search.frontier.remove(&n);
    }

    self.inner[cell.0][cell.1] = Junction::from(b'.');
    search.left += 1;
    search.frontier.insert(cell);
  }

  fn neighbors_solvable(&self, cell: (usize, usize)) -> bool {
    Dir::ALL
      .into_iter()
      .filter_map(|d| self.step(cell, d))
      .filter(|&(i, j)| self.inner[i][j].is_damaged())
      .all(|n| !self.candidates(n).is_empty())
  }

  fn candidates(&self, cell: (usize, usize)) -> Vec<Junction> {
    let mut shapes = Vec::with_capacity(6);

    for (x, &a) in Dir::ALL.iter().enumerate() {
      for &b in &Dir::ALL[x + 1..] {
        let shape = Junction::from_dirs(a, b);

        if Dir::ALL.iter().all(|&d| self.side_ok(cell, d, shape.connects(d))) {
          shapes.push(shape);
        }
      }
    }

    shapes
  }

  fn side_ok(&self, cell: (usize, usize), dir: Dir, uses: bool) -> bool {
    match self.step(cell, dir) {
      None => !uses,
      Some((i, j)) => {
        let other = self.inner[i][j];

        other.is_damaged() || other.connects(dir.opposite()) == uses
      }
    }
  }

  fn has_input(&self, cell: (usize, usize)) -> bool {
    Dir::ALL.into_iter().any(|d| {
      self
        .step(cell, d)
        .is_some_and(|(i, j)| self.inner[i][j].connects(d.opposite()))
    })
  }

  #[inline]
  fn index(&self, (i, j): (usize, usize)) -> usize { i * self.cols + j }

  fn step(&self, (i, j): (usize, usize), dir: Dir) -> Option<(usize, usize)> {
    let (i, j) = match dir {
      Dir::Up => (i.checked_sub(1)?, j),
      Dir::Down => (i + 1, j),
      Dir::Left => (i, j.checked_sub(1)?),
      Dir::Right => (i, j + 1),
    };

    (i < self.rows && j < self.cols).then_some((i, j))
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

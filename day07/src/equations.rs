//! Treats every line as a linear equation and solves them all together, so a
//! location can be found even when no chain of known locations leads to it.

use std::collections::HashMap;

use crate::coordinates::{Coordinates, Position};

/// Coefficients and constants smaller than this are rounding noise.
const EPSILON: f64 = 1e-9;

/// `point + Σ coefficient * location`
#[derive(Default)]
struct Expr<'a> {
  point: (f64, f64),
  terms: HashMap<&'a str, f64>,
}

impl<'a> Expr<'a> {
  fn add_term(&mut self, name: &'a str, coefficient: f64) {
    let sum = self.terms.entry(name).or_default();
    *sum += coefficient;
    if sum.abs() < EPSILON {
      self.terms.remove(name);
    }
  }

  fn add_scaled(&mut self, other: &Expr<'a>, factor: f64) {
    self.point.0 += factor * other.point.0;
    self.point.1 += factor * other.point.1;
    for (&name, &coefficient) in &other.terms {
      self.add_term(name, factor * coefficient);
    }
  }

  /// The line as an expression that equals zero.
  fn equation(coordinates: &Coordinates<'a>) -> Self {
    let mut expr = Self::default();
    expr.add_term(coordinates.name, 1.0);
    match coordinates.position {
      Position::Exact(x, y) => expr.point = (-x as f64, -y as f64),
      Position::Relative(dx, dy, from) => {
        expr.point = (-dx as f64, -dy as f64);
        expr.add_term(from, -1.0);
      }
      Position::Between(a, b) => {
        expr.add_term(a, -0.5);
        expr.add_term(b, -0.5);
      }
    }
    expr
  }
}

/// Gaussian elimination, one line at a time. Returns `None` if the lines
/// contradict each other or don't pin `location` to whole coordinates.
pub fn solve(coordinates: &[Coordinates], location: &str) -> Option<(i64, i64)> {
  // Each solved location, written only in terms of still unsolved ones.
  let mut solved: HashMap<&str, Expr> = HashMap::new();

  for line in coordinates {
    let mut equation = Expr::default();
    let original = Expr::equation(line);
    equation.point = original.point;
    for (name, coefficient) in original.terms {
      match solved.get(name) {
        Some(expr) => equation.add_scaled(expr, coefficient),
        None => equation.add_term(name, coefficient),
      }
    }

    // The largest coefficient keeps the rounding error low.
    let Some((&pivot, &coefficient)) = equation.terms.iter().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) else {
      let (x, y) = equation.point;
      if x.abs() > EPSILON || y.abs() > EPSILON {
        return None;
      }
      continue;
    };
    equation.terms.remove(pivot);
    let mut value = Expr::default();
    value.add_scaled(&equation, -1.0 / coefficient);

    for expr in solved.values_mut() {
      if let Some(factor) = expr.terms.remove(pivot) {
        expr.add_scaled(&value, factor);
      }
    }
    solved.insert(pivot, value);
  }

  let Expr { point: (x, y), terms } = solved.get(location)?;
  let whole = |v: f64| (v - v.round()).abs() < 1e-6;
  (terms.is_empty() && whole(*x) && whole(*y)).then(|| (x.round() as i64, y.round() as i64))
}

#[cfg(test)]
mod test {
  use super::*;

  fn run(input: &str, location: &str) -> Option<(i64, i64)> {
    let coordinates: Vec<_> = input.lines().map(|l| Coordinates::parse(l).unwrap()).collect();
    solve(&coordinates, location)
  }

  #[test]
  fn solves_cycle() {
    // X = A + 2 and A = (X + B) / 2, so X = B + 4.
    assert_eq!(
      run("X is +2,+2 from A\nA is between X and B\nB is at 1,3", "X"),
      Some((5, 7))
    );
  }

  #[test]
  fn uses_lines_backwards() {
    // X has no line of its own.
    assert_eq!(run("A is between X and B\nA is at 5,5\nB is at 2,1", "X"), Some((8, 9)));
  }

  #[test]
  fn underdetermined_location() {
    assert_eq!(run("X is +1,+1 from A", "X"), None);
    assert_eq!(run("A is at 1,1", "X"), None);
  }

  #[test]
  fn contradiction() {
    assert_eq!(run("X is at 1,1\nX is at 2,2", "X"), None);
  }
}

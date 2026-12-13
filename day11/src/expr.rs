pub struct Eval {
  acc: i64,
}

impl Eval {
  pub fn new(acc: i64) -> Self { Self { acc } }

  pub fn eval(&mut self, instructions: &[Expr]) -> i64 {
    for i in instructions {
      if let Some(acc) = i.eval(self) {
        self.acc = acc;
      }
    }

    self.acc
  }
}

pub struct Reval {
  acc: Vec<(i64, i64)>,
}

impl Reval {
  pub fn new(init_acc: i64) -> Self {
    Self {
      acc: vec![(init_acc, init_acc)],
    }
  }

  /// The initial accumulator values leading to the final one, as sorted and
  /// disjoint inclusive ranges.
  pub fn reval(&mut self, instructions: &[Expr]) -> &[(i64, i64)] {
    for i in instructions.iter().rev() {
      self.acc = i.reval(&self.acc);
    }

    &self.acc
  }
}

#[derive(PartialEq, Eq, Debug)]
pub enum Expr {
  Cond(Arith, Cond),
  Uncond(Arith),
}

#[derive(PartialEq, Eq, Debug)]
pub enum Cond {
  Gt(Val, Val),
  Lt(Val, Val),
}

#[derive(PartialEq, Eq, Debug)]
pub enum Arith {
  Add(Val, Val),
  Sub(Val, Val),
}

#[derive(PartialEq, Eq, Debug)]
pub enum Val {
  Acc,
  Num(i64),
}

impl Expr {
  pub fn parse(s: &str) -> Option<Self> {
    if let Some((arith, cond)) = s.split_once("if") {
      let arith = Arith::parse(arith.trim())?;
      let cond = Cond::parse(cond.trim())?;

      Some(Self::Cond(arith, cond))
    } else {
      Arith::parse(s.trim()).map(Self::Uncond)
    }
  }

  fn eval(&self, eval: &Eval) -> Option<i64> {
    match self {
      Expr::Cond(arith, cond) if cond.eval(eval) => Some(arith.eval(eval)),
      Expr::Uncond(arith) => Some(arith.eval(eval)),
      _ => None,
    }
  }

  /// All accumulator values before this instruction which leave it holding one
  /// of the values in the inclusive ranges `acc` afterwards.
  fn reval(&self, acc: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let (arith, cond) = match self {
      Expr::Cond(arith, cond) => (arith, Some(cond)),
      Expr::Uncond(arith) => (arith, None),
    };

    // the values for which the instruction runs
    let (min, max) = match cond {
      None => (i64::MIN, i64::MAX),
      Some(Cond::Gt(Val::Acc, Val::Num(n)) | Cond::Lt(Val::Num(n), Val::Acc)) => (n + 1, i64::MAX),
      Some(Cond::Lt(Val::Acc, Val::Num(n)) | Cond::Gt(Val::Num(n), Val::Acc)) => (i64::MIN, n - 1),
      _ => unreachable!(),
    };

    let mut ranges = Vec::with_capacity(2 * acc.len());
    for &(lo, hi) in acc {
      let (from, to) = match *arith {
        Arith::Add(Val::Acc, Val::Num(n)) | Arith::Add(Val::Num(n), Val::Acc) => (lo - n, hi - n),
        Arith::Sub(Val::Acc, Val::Num(n)) => (lo + n, hi + n),
        Arith::Sub(Val::Num(n), Val::Acc) => (n - hi, n - lo),
        _ => unreachable!(),
      };

      // the instruction ran
      if from.max(min) <= to.min(max) {
        ranges.push((from.max(min), to.min(max)));
      }
      // it was skipped, leaving the value as it was
      if lo < min {
        ranges.push((lo, hi.min(min - 1)));
      }
      if hi > max {
        ranges.push((lo.max(max + 1), hi));
      }
    }

    // join overlapping and touching ranges
    ranges.sort_unstable();
    ranges.dedup_by(|next, prev| {
      let joins = next.0 <= prev.1 + 1;
      if joins {
        prev.1 = prev.1.max(next.1);
      }
      joins
    });

    ranges
  }
}

impl Cond {
  fn parse(s: &str) -> Option<Self> {
    match s.split_whitespace().collect::<Vec<&str>>().as_slice() {
      [a, ">", b] => {
        let a = Val::parse(a)?;
        let b = Val::parse(b)?;
        Some(Self::Gt(a, b))
      }
      [a, "<", b] => {
        let a = Val::parse(a)?;
        let b = Val::parse(b)?;
        Some(Self::Lt(a, b))
      }
      _ => None,
    }
  }

  fn eval(&self, eval: &Eval) -> bool {
    match self {
      Cond::Gt(a, b) => a.eval(eval) > b.eval(eval),
      Cond::Lt(a, b) => a.eval(eval) < b.eval(eval),
    }
  }
}

impl Arith {
  fn parse(s: &str) -> Option<Self> {
    match s.split_whitespace().collect::<Vec<&str>>().as_slice() {
      [a, "+", b] => {
        let a = Val::parse(a)?;
        let b = Val::parse(b)?;
        Some(Self::Add(a, b))
      }
      [a, "-", b] => {
        let a = Val::parse(a)?;
        let b = Val::parse(b)?;
        Some(Self::Sub(a, b))
      }
      _ => None,
    }
  }

  fn eval(&self, eval: &Eval) -> i64 {
    match self {
      Arith::Add(a, b) => a.eval(eval) + b.eval(eval),
      Arith::Sub(a, b) => a.eval(eval) - b.eval(eval),
    }
  }
}

impl Val {
  fn parse(s: &str) -> Option<Self> {
    if s == "acc" {
      return Some(Self::Acc);
    }
    Some(Self::Num(s.parse().ok()?))
  }

  fn eval(&self, eval: &Eval) -> i64 {
    match self {
      Val::Acc => eval.acc,
      Val::Num(x) => *x,
    }
  }
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_val_parse() {
    assert_eq!(Val::parse("acc"), Some(Val::Acc));
    assert_eq!(Val::parse("314"), Some(Val::Num(314)));
    assert_eq!(Val::parse("-4517"), Some(Val::Num(-4517)));
    assert_eq!(Val::parse("askjdb"), None);
  }

  #[test]
  fn test_arith_parse() {
    assert_eq!(Arith::parse("acc + 48"), Some(Arith::Add(Val::Acc, Val::Num(48))));
    assert_eq!(Arith::parse("1538 - acc"), Some(Arith::Sub(Val::Num(1538), Val::Acc)));
    assert_eq!(Arith::parse("acc + -8"), Some(Arith::Add(Val::Acc, Val::Num(-8))));
    assert_eq!(Arith::parse("asd"), None);
    assert_eq!(Arith::parse("lacc + -8"), None);
  }

  #[test]
  fn test_cond_parse() {
    assert_eq!(Cond::parse("acc > 48"), Some(Cond::Gt(Val::Acc, Val::Num(48))));
    assert_eq!(Cond::parse("1538 < acc"), Some(Cond::Lt(Val::Num(1538), Val::Acc)));
    assert_eq!(Cond::parse("acc > -8"), Some(Cond::Gt(Val::Acc, Val::Num(-8))));
    assert_eq!(Cond::parse("asd"), None);
    assert_eq!(Cond::parse("lacc > -8"), None);
  }

  #[test]
  fn test_expr_parse() {
    assert_eq!(
      Expr::parse("acc + 48 if acc < 460"),
      Some(Expr::Cond(
        Arith::Add(Val::Acc, Val::Num(48)),
        Cond::Lt(Val::Acc, Val::Num(460)),
      ))
    );
  }

  #[test]
  fn test_expr_reval_matches_brute_force() {
    let exprs = [
      "acc + 7",
      "-7 + acc",
      "acc - 7",
      "7 - acc",
      "acc + 7 if acc < 3",
      "7 - acc if acc > -2",
      "acc - 7 if 4 < acc",
      "acc + -7 if 4 > acc",
    ];
    let targets = [5, -3, 0, 12, -11, 7, 3, 4, -2, 20, -20];

    for expr in exprs.map(|s| Expr::parse(s).unwrap()) {
      for len in 0..=targets.len() {
        let targets = &targets[..len];
        let ranges: Vec<(i64, i64)> = targets.iter().map(|&n| (n, n)).collect();
        let expected: Vec<i64> = (-100..100)
          .filter(|&acc| targets.contains(&expr.eval(&Eval::new(acc)).unwrap_or(acc)))
          .collect();

        let result = expr.reval(&ranges);

        // ranges come out sorted, neither overlapping nor touching
        assert!(
          result.windows(2).all(|w| w[0].1 + 1 < w[1].0),
          "{expr:?} {targets:?} {result:?}"
        );
        let actual: Vec<i64> = result.iter().flat_map(|&(lo, hi)| lo..=hi).collect();
        assert_eq!(actual, expected, "{expr:?} {targets:?}");
      }
    }
  }
}

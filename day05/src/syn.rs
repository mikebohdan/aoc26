#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cmd {
  Put(u64),      // [d]
  Mul(u64),      // [*d]
  Div(u64),      // [/d]
  Rpl(u64, u64), // [d->d]
  Oct,           // [oct]
  Bksp,          // [bksp]
}

pub fn parse(s: &str) -> Option<Vec<Cmd>> {
  s.split_inclusive(']')
    .map(|s| parse_cmd(s.strip_prefix('[')?.strip_suffix(']')?))
    .collect()
}

fn parse_cmd(c: &str) -> Option<Cmd> {
  match c {
    "oct" => Some(Cmd::Oct),
    "bksp" => Some(Cmd::Bksp),
    c if let Some(d) = c.strip_prefix('*') => Some(Cmd::Mul(d.parse().ok()?)),
    c if let Some(d) = c.strip_prefix('/') => Some(Cmd::Div(d.parse().ok()?)),
    c if let Some((a, b)) = c.split_once("->") => Some(Cmd::Rpl(a.parse().ok()?, b.parse().ok()?)),
    c => c.parse().ok().map(Cmd::Put),
  }
}

#[cfg(test)]
mod tests {
  use Cmd::*;

  use super::*;

  #[test]
  fn parse_single_commands() {
    assert_eq!(parse("[123]"), Some(vec![Put(123)]));
    assert_eq!(parse("[*2]"), Some(vec![Mul(2)]));
    assert_eq!(parse("[/3]"), Some(vec![Div(3)]));
    assert_eq!(parse("[12->34]"), Some(vec![Rpl(12, 34)]));
    assert_eq!(parse("[oct]"), Some(vec![Oct]));
    assert_eq!(parse("[bksp]"), Some(vec![Bksp]));
  }

  #[test]
  fn parse_multiple_commands() {
    assert_eq!(
      parse("[12][*3][/2][1->9][oct][bksp]"),
      Some(vec![Put(12), Mul(3), Div(2), Rpl(1, 9), Oct, Bksp])
    );
  }

  #[test]
  fn parse_invalid_commands() {
    for s in ["[]", "[foo]", "[*]", "[/]", "[1->]", "[->2]", "[1->2->3]"] {
      assert_eq!(parse(s), None, "input: {s}");
    }
  }

  #[test]
  fn parse_invalid_delimiters() {
    for s in ["[1", "1]", "1", "[1]]", "[[1]", "[1][2", "[1]foo"] {
      assert_eq!(parse(s), None, "input: {s}");
    }
  }

  #[test]
  fn parse_empty_input() { assert_eq!(parse(""), Some(Vec::new())) }
}

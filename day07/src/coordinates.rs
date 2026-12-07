#[derive(PartialEq, PartialOrd, Ord, Eq, Debug)]
pub struct Coordinates<'a> {
  pub name:     &'a str,
  pub position: Position<'a>,
}

impl<'a> Coordinates<'a> {
  pub fn parse(s: &'a str) -> Option<Self> {
    let (name, position) = s.split_once("is")?;
    let position = Position::parse(position.trim())?;

    Some(Self {
      name: name.trim(),
      position,
    })
  }
}

impl<'a> From<Coordinates<'a>> for (&'a str, Position<'a>) {
  fn from(value: Coordinates<'a>) -> Self { (value.name, value.position) }
}

#[derive(PartialEq, PartialOrd, Ord, Eq, Debug)]
pub enum Position<'a> {
  Exact(i64, i64),
  Relative(i64, i64, &'a str),
  Between(&'a str, &'a str),
}

impl<'a> Position<'a> {
  fn parse(s: &'a str) -> Option<Self> {
    match s.split_whitespace().collect::<Vec<&str>>().as_slice() {
      ["at", pos] => {
        let (x, y) = pos.split_once(',')?;
        Some(Self::Exact(x.parse().ok()?, y.parse().ok()?))
      }
      [pos, "from", name] => {
        let (x, y) = pos.split_once(',')?;
        Some(Self::Relative(x.parse().ok()?, y.parse().ok()?, name))
      }
      ["between", a, "and", b] => Some(Self::Between(a, b)),
      _ => None,
    }
  }
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_parse_position() {
    assert_eq!(Position::parse("at 10606,13707"), Some(Position::Exact(10606, 13707)));
    assert_eq!(Position::parse("at 10606,a"), None);
    assert_eq!(
      Position::parse("+17,-161 from A"),
      Some(Position::Relative(17, -161, "A"))
    );
    assert_eq!(Position::parse("+17.1,-161 from A"), None);
    assert_eq!(Position::parse("between F and C"), Some(Position::Between("F", "C")));
    assert_eq!(Position::parse("between F and C tt"), None);
  }

  #[test]
  fn test_parse_coordinates() {
    assert_eq!(
      Coordinates::parse("A is at 10606,13707"),
      Some(Coordinates {
        name:     "A",
        position: Position::Exact(10606, 13707),
      }),
    );
    assert_eq!(Coordinates::parse("A is is at 10606,13707"), None);
    assert_eq!(
      Coordinates::parse("SHOVEL is between F and C"),
      Some(Coordinates {
        name:     "SHOVEL",
        position: Position::Between("F", "C"),
      })
    );
  }
}

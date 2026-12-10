use crate::region::map::Map;

mod map;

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

  pub fn calc_total_instruction_len(&mut self) -> u64 { self.maps.iter_mut().map(Map::optimal_path).sum() }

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

use std::num::NonZero;
use std::path::Path;
use std::thread::ScopedJoinHandle;
use std::{env, fs};

fn part1(input: &str) -> String {
  let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
  let lines: Vec<_> = input.lines().collect();
  let size = lines.len().div_ceil(threads).max(1);

  std::thread::scope(|s| {
    lines
      .chunks(size)
      .map(|chunk| s.spawn(|| chunk.iter().map(|&s| find_pattern_size(s)).sum()))
      .collect::<Vec<ScopedJoinHandle<'_, usize>>>()
      .into_iter()
      .map(|h| h.join().unwrap())
      .sum::<usize>()
      .to_string()
  })
}

fn find_pattern_size(s: &str) -> usize {
  let bytes = s.as_bytes();

  for size in 1..s.len() {
    let mut chunks = bytes.chunks(size);
    let mut pat = chunks.next().unwrap().to_vec();
    let mut found = true;

    for substr in chunks {
      let Some(new_pat) = pattern(pat, substr) else {
        found = false;
        break;
      };

      pat = new_pat;
    }

    if found {
      return size;
    }
  }

  s.len()
}

fn pattern(mut pattern: Vec<u8>, substr: &[u8]) -> Option<Vec<u8>> {
  for (a, b) in substr.iter().zip(pattern.iter_mut()) {
    if a == b || *a == b'?' {
      continue;
    }
    if *b == b'?' {
      *b = *a;
      continue;
    }

    return None;
  }

  Some(pattern)
}

fn part2(input: &str) -> String { find_pattern_size(&input.lines().collect::<Vec<_>>().join("")).to_string() }

/// `cargo run -p day04 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
  let input =
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 4`)", path.display()));
  match env::args().nth(1).as_deref() {
    Some("1") => println!("{}", part1(&input)),
    Some("2") => println!("{}", part2(&input)),
    _ => {
      println!("part 1: {}", part1(&input));
      println!("part 2: {}", part2(&input));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn example_find_pattern_size() {
    assert_eq!(find_pattern_size("rgbrgbrgbr"), 3);
    assert_eq!(find_pattern_size("??b"), 1);
    assert_eq!(find_pattern_size("?rv"), 2);
    assert_eq!(find_pattern_size("o??v???y"), 5);
    assert_eq!(find_pattern_size("??bg?v??"), 4);
    assert_eq!(find_pattern_size("??b?????"), 1);
    assert_eq!(find_pattern_size("???"), 1);
  }

  #[test]
  fn test_pattern() {
    let pat = "rbg".as_bytes().to_vec();
    let subs = "r".as_bytes();
    assert_eq!(pattern(pat.clone(), subs), Some(pat));
  }

  #[test]
  fn example_part1() {
    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
    assert_eq!(part1(EXAMPLE), "16");
  }

  #[test]
  fn example_part2() {
    const EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
    assert_eq!(part2(EXAMPLE), "16");
  }
}

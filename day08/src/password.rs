use std::arch::x86_64::{
  _CMP_GE_OQ,
  _CMP_GT_OQ,
  _CMP_UNORD_Q,
  _mm256_add_pd,
  _mm256_and_pd,
  _mm256_blendv_pd,
  _mm256_cmp_pd,
  _mm256_floor_pd,
  _mm256_movemask_pd,
  _mm256_mul_pd,
  _mm256_set1_pd,
  _mm256_setr_pd,
  _mm256_sqrt_pd,
  _mm256_storeu_pd,
  _mm256_sub_pd,
};
use std::collections::HashMap;

const FLOAT_LIMIT: u64 = 1 << 51;

#[derive(Debug, PartialEq)]
pub struct Input<'a> {
  pub seed: &'a str,
  pub pos:  usize,
  pub len:  usize,
}

impl<'a> From<&'a str> for Input<'a> {
  fn from(raw: &'a str) -> Self {
    let mut lines = raw.lines();
    let mut value = || {
      let line = lines.next().expect("missing input line");
      line.split(':').nth(1).expect("missing ':' in input line").trim()
    };
    let seed = value();
    let pos = value().parse::<usize>().expect("bad password start");
    let len = value().parse::<usize>().expect("bad password length");

    Self { seed, pos, len }
  }
}

fn validate<'a>(input: &Input<'a>) -> (&'a [u8], u64) {
  let seed = input.seed.as_bytes();
  assert!(
    seed.len() >= 2 && seed.is_ascii(),
    "seed must be at least two ASCII characters"
  );
  let start = input.pos.checked_sub(1).expect("password start is one-based") as u64;
  assert!(
    start.checked_add(input.len as u64).is_some(),
    "password range overflows u64"
  );
  (seed, start)
}

pub fn extract(input: &Input) -> String {
  let (seed, start) = validate(input);
  let len = input.len;

  let mut password = vec![0; len];
  let mut done = 0;
  if is_x86_feature_detected!("avx") {
    let safe = FLOAT_LIMIT.saturating_sub(start).min(len as u64) as usize;
    done = safe / 4 * 4;
    unsafe { extract_avx(seed, start, &mut password[..done]) }
  }
  for (i, byte) in password.iter_mut().enumerate().skip(done) {
    *byte = seed[project_exact(start + i as u64, seed.len() as u64) as usize];
  }

  password.into_iter().map(char::from).collect()
}

#[target_feature(enable = "avx")]
fn extract_avx(seed: &[u8], start: u64, password: &mut [u8]) {
  let m = _mm256_set1_pd(seed.len() as f64);
  let half = _mm256_set1_pd(0.5);
  let one = _mm256_set1_pd(1.0);
  let two = _mm256_set1_pd(2.0);
  let eight = _mm256_set1_pd(8.0);
  let triangle = |n| _mm256_mul_pd(_mm256_mul_pd(n, _mm256_sub_pd(n, one)), half);

  let (chunks, _) = password.as_chunks_mut::<4>();
  for (chunk, first) in chunks.iter_mut().zip((start..).step_by(4)) {
    let mut positions = _mm256_setr_pd(first as f64, (first + 1) as f64, (first + 2) as f64, (first + 3) as f64);

    loop {
      let q = _mm256_sub_pd(positions, m);
      let root = _mm256_sqrt_pd(_mm256_add_pd(_mm256_mul_pd(eight, q), one));
      let n = _mm256_floor_pd(_mm256_mul_pd(_mm256_add_pd(root, one), half));
      let high = _mm256_cmp_pd::<_CMP_GT_OQ>(triangle(n), q);
      let n = _mm256_sub_pd(n, _mm256_and_pd(high, one));
      let low = _mm256_cmp_pd::<_CMP_GE_OQ>(q, _mm256_add_pd(triangle(n), n));
      let n = _mm256_add_pd(n, _mm256_and_pd(low, one));
      let offset = _mm256_sub_pd(q, triangle(n));
      let projected = _mm256_sub_pd(_mm256_sub_pd(_mm256_add_pd(n, n), two), offset);

      let mask = _mm256_cmp_pd::<_CMP_UNORD_Q>(projected, projected);
      positions = _mm256_blendv_pd(projected, positions, mask);
      if _mm256_movemask_pd(mask) == 0b1111 {
        break;
      }
    }

    let mut indices = [0.0; 4];
    unsafe { _mm256_storeu_pd(indices.as_mut_ptr(), positions) }
    *chunk = indices.map(|i| seed[i as usize]);
  }
}

fn step(position: u64, m: u64) -> u64 {
  let q = position - m;
  let n = match q.checked_mul(8).and_then(|x| x.checked_add(1)) {
    Some(x) => x.isqrt().div_ceil(2),
    None => (8 * u128::from(q) + 1).isqrt().div_ceil(2) as u64,
  };
  let offset = q - (u128::from(n) * u128::from(n - 1) / 2) as u64;
  2 * n - 2 - offset
}

pub fn project_exact(mut position: u64, m: u64) -> u64 {
  while position >= m {
    position = step(position, m);
  }
  position
}

#[allow(dead_code)]
fn project_memo(position: u64, m: u64, memo: &mut HashMap<u64, u64>) -> u64 {
  if position < m {
    return position;
  }
  let next = step(position, m);
  if next < m {
    return next;
  }
  if let Some(&index) = memo.get(&next) {
    return index;
  }
  let index = project_memo(next, m, memo);
  memo.insert(next, index);
  index
}

#[allow(dead_code)]
pub fn extract_memo(input: &Input) -> String {
  let (seed, start) = validate(input);
  let mut memo = HashMap::new();

  (0..input.len as u64)
    .map(|i| char::from(seed[project_memo(start + i, seed.len() as u64, &mut memo) as usize]))
    .collect()
}

#[allow(dead_code)]
const SLOTS: usize = 256;

#[allow(dead_code)]
fn project_cached2(position: u64, m: u64, cache: &mut [(u64, u64); SLOTS]) -> u64 {
  if position < m {
    return position;
  }
  let next = step(position, m);
  if next < m {
    return next;
  }
  let slot = next as usize % SLOTS;
  if cache[slot].0 == next {
    return cache[slot].1;
  }
  let index = project_cached2(next, m, cache);
  cache[slot] = (next, index);
  index
}

#[allow(dead_code)]
pub fn extract_cached2(input: &Input) -> String {
  let (seed, start) = validate(input);
  let mut cache = [(u64::MAX, 0); SLOTS];

  (0..input.len as u64)
    .map(|i| char::from(seed[project_cached2(start + i, seed.len() as u64, &mut cache) as usize]))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  const SEED: &str = "abcdefghijklmnopqrstuvwxyz";

  fn input(seed: &str, start: u64, len: usize) -> Input<'_> {
    Input {
      seed,
      pos: start as usize + 1,
      len,
    }
  }

  fn simd(seed: &str, start: u64, len: usize) -> String { extract(&input(seed, start, len)) }

  fn memo(seed: &str, start: u64, len: usize) -> String { extract_memo(&input(seed, start, len)) }

  fn cached2(seed: &str, start: u64, len: usize) -> String { extract_cached2(&input(seed, start, len)) }

  fn naive(seed: &str, start: usize, len: usize) -> String {
    let mut s = seed.as_bytes().to_vec();
    let mut n = 1;
    while s.len() < start + len {
      for i in (n - 1..2 * n - 1).rev() {
        s.push(s[i]);
      }
      n += 1;
    }
    String::from_utf8(s[start..start + len].to_vec()).unwrap()
  }

  fn exact(seed: &str, start: u64, len: usize) -> String {
    (0..len as u64)
      .map(|i| char::from(seed.as_bytes()[project_exact(start + i, seed.len() as u64) as usize]))
      .collect()
  }

  fn boundary(seed: &str, n: u64) -> u64 { seed.len() as u64 + n * (n - 1) / 2 }

  #[test]
  fn matches_naive_over_many_triangular_boundaries() {
    assert_eq!(simd("ab", 0, 200_000), naive("ab", 0, 200_000));
    assert_eq!(simd("abc", 0, 200_000), naive("abc", 0, 200_000));
    assert_eq!(simd("abcde", 0, 200_000), naive("abcde", 0, 200_000));
    assert_eq!(simd(SEED, 0, 200_000), naive(SEED, 0, 200_000));
  }

  #[test]
  fn matches_naive_for_every_remainder_and_lane_alignment() {
    assert_eq!(simd("abcde", 59, 0), "");
    assert_eq!(simd("abcde", 59, 1), naive("abcde", 59, 1));
    assert_eq!(simd("abcde", 59, 2), naive("abcde", 59, 2));
    assert_eq!(simd("abcde", 59, 3), naive("abcde", 59, 3));
    assert_eq!(simd("abcde", 59, 4), naive("abcde", 59, 4));
    assert_eq!(simd("abcde", 59, 5), naive("abcde", 59, 5));
    assert_eq!(simd("abcde", 2, 7), naive("abcde", 2, 7));
    assert_eq!(simd(SEED, 24, 4), naive(SEED, 24, 4));
  }

  #[test]
  fn matches_exact_at_large_triangular_boundaries() {
    let a = boundary(SEED, 1 << 20) - 6;
    let b = boundary(SEED, 1 << 25) - 6;
    let c = boundary(SEED, 67_108_864) - 6;
    assert_eq!(simd(SEED, a, 13), exact(SEED, a, 13));
    assert_eq!(simd(SEED, b, 13), exact(SEED, b, 13));
    assert_eq!(simd(SEED, c, 13), exact(SEED, c, 13));
  }

  #[test]
  fn handles_positions_beyond_the_float_range() {
    let edge = (1 << 51) - 6;
    let max = u64::MAX - 13;
    assert_eq!(simd(SEED, edge, 13), exact(SEED, edge, 13));
    assert_eq!(simd(SEED, max, 13), exact(SEED, max, 13));
  }

  #[test]
  fn exact_projection_follows_the_step_definition() {
    assert_eq!(project_exact(5, 5), 0);
    assert_eq!(project_exact(6, 5), 2);
    assert_eq!(project_exact(7, 5), 1);
    assert_eq!(project_exact(4, 5), 4);
  }

  #[test]
  fn memo_matches_naive() {
    assert_eq!(memo("ab", 0, 200_000), naive("ab", 0, 200_000));
    assert_eq!(memo("abcde", 0, 200_000), naive("abcde", 0, 200_000));
    assert_eq!(memo(SEED, 0, 200_000), naive(SEED, 0, 200_000));
    assert_eq!(memo("abcde", 59, 0), "");
    assert_eq!(memo("abcde", 59, 8), naive("abcde", 59, 8));
  }

  #[test]
  fn memo_matches_exact_at_large_positions() {
    let a = boundary(SEED, 1 << 25) - 6;
    let wide = (1 << 61) - 6;
    let max = u64::MAX - 13;
    assert_eq!(memo(SEED, a, 5000), exact(SEED, a, 5000));
    assert_eq!(memo(SEED, wide, 13), exact(SEED, wide, 13));
    assert_eq!(memo(SEED, max, 13), exact(SEED, max, 13));
  }

  #[test]
  fn parses_raw_input() {
    assert_eq!(
      Input::from("Seed: abcde\nPassword start: 60\nPassword length: 8\n"),
      Input {
        seed: "abcde",
        pos:  60,
        len:  8,
      }
    );
    assert_eq!(
      Input::from("Seed:  abcdefgh \r\nPassword start:1234\r\nPassword length: 16"),
      Input {
        seed: "abcdefgh",
        pos:  1234,
        len:  16,
      }
    );
  }

  #[test]
  fn cached2_matches_naive() {
    assert_eq!(cached2("ab", 0, 200_000), naive("ab", 0, 200_000));
    assert_eq!(cached2("abcde", 0, 200_000), naive("abcde", 0, 200_000));
    assert_eq!(cached2(SEED, 0, 200_000), naive(SEED, 0, 200_000));
    assert_eq!(cached2("abcde", 59, 0), "");
    assert_eq!(cached2("abcde", 59, 8), naive("abcde", 59, 8));
  }

  #[test]
  fn cached2_matches_exact_at_large_positions() {
    let a = boundary(SEED, 1 << 25) - 6;
    let max = u64::MAX - 5000;
    assert_eq!(cached2(SEED, a, 5000), exact(SEED, a, 5000));
    assert_eq!(cached2(SEED, max, 5000), exact(SEED, max, 5000));
  }
}

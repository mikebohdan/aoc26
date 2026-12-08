use day08::password::{Input, extract, extract_cached2, extract_memo, project_exact};
use divan::black_box;

const SEED: &str = "abcdefgh";

const CASES: [(u64, usize); 7] = [
  (1_233, 16),
  (100_000_000_001_233, 16),
  (0, 100_000),
  (1 << 30, 100_000),
  (1 << 50, 16),
  (1 << 50, 100_000),
  (1 << 62, 100_000),
];

fn main() { divan::main(); }

fn input(start: u64, len: usize) -> Input<'static> {
  Input {
    seed: SEED,
    pos: start as usize + 1,
    len,
  }
}

#[divan::bench(args = CASES)]
fn simd((start, len): (u64, usize)) -> String { extract(black_box(&input(start, len))) }

#[divan::bench(args = CASES)]
fn memo((start, len): (u64, usize)) -> String { extract_memo(black_box(&input(start, len))) }

#[divan::bench(args = CASES)]
fn cached2((start, len): (u64, usize)) -> String { extract_cached2(black_box(&input(start, len))) }

#[divan::bench(args = CASES)]
fn scalar((start, len): (u64, usize)) -> String {
  let seed = black_box(SEED).as_bytes();
  let start = black_box(start);
  (0..black_box(len) as u64)
    .map(|i| char::from(seed[project_exact(start + i, seed.len() as u64) as usize]))
    .collect()
}

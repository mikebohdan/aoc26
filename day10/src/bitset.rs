const WORD_SIZE: usize = 64;

#[derive(Clone, Copy)]
pub struct Bitset<const N: usize> {
  inner: [u64; N],
}

impl<const N: usize> Bitset<N> {
  pub fn new() -> Self { Self { inner: [0; N] } }

  pub fn insert(&mut self, pos: usize) -> bool {
    if pos >= N * WORD_SIZE {
      return false;
    }

    let n = pos / WORD_SIZE;
    let r = pos % WORD_SIZE;

    let mask = 1 << r;
    let word = &mut self.inner[n];

    let inserted = *word & mask == 0;
    *word |= mask;

    inserted
  }
}

#[inline]
pub fn calc_size(desired_capacity: usize) -> usize { desired_capacity.div_ceil(WORD_SIZE) }

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new_is_empty() {
    let set = Bitset::<4>::new();

    assert_eq!(set.inner, [0; 4]);
  }

  #[test]
  fn insert_new_bit() {
    let mut set = Bitset::<1>::new();

    assert!(set.insert(5));
    assert_eq!(set.inner[0], 1 << 5);
  }

  #[test]
  fn insert_duplicate() {
    let mut set = Bitset::<1>::new();

    assert!(set.insert(5));
    assert!(!set.insert(5));
    assert_eq!(set.inner[0], 1 << 5);
  }

  #[test]
  fn insert_multiple_bits() {
    let mut set = Bitset::<1>::new();

    assert!(set.insert(0));
    assert!(set.insert(2));
    assert!(set.insert(4));

    assert_eq!(set.inner[0], 0b10101);
  }

  #[test]
  fn insert_word_boundaries() {
    let mut set = Bitset::<3>::new();

    assert!(set.insert(63));
    assert!(set.insert(64));
    assert!(set.insert(127));
    assert!(set.insert(128));

    assert_eq!(set.inner, [1u64 << 63, (1u64 << 63) | 1, 1]);
  }

  #[test]
  fn insert_last_bit() {
    let mut set = Bitset::<2>::new();

    assert!(set.insert(127));
    assert_eq!(set.inner, [0, 1u64 << 63]);
  }

  #[test]
  fn insert_out_of_bounds() {
    let mut set = Bitset::<2>::new();

    assert!(!set.insert(128));
    assert!(!set.insert(129));
    assert!(!set.insert(usize::MAX));

    assert_eq!(set.inner, [0; 2]);
  }

  #[test]
  fn zero_capacity() {
    let mut set = Bitset::<0>::new();

    assert!(!set.insert(0));
    assert!(!set.insert(usize::MAX));
  }

  #[test]
  fn insert_all_bits() {
    let mut set = Bitset::<70>::new();

    for pos in 0..70 * WORD_SIZE {
      assert!(set.insert(pos));
    }

    assert_eq!(set.inner, [u64::MAX; 70]);

    for pos in 0..70 * WORD_SIZE {
      assert!(!set.insert(pos));
    }

    assert_eq!(set.inner, [u64::MAX; 70]);
  }

  #[test]
  fn copy_is_independent() {
    let mut a = Bitset::<2>::new();

    assert!(a.insert(0));

    let mut b = a;

    assert!(b.insert(64));

    assert_eq!(a.inner, [1, 0]);
    assert_eq!(b.inner, [1, 1]);
  }

  #[test]
  fn compare_against_hashset() {
    use std::collections::HashSet;

    let mut set = Bitset::<70>::new();
    let mut reference = HashSet::new();

    for i in 0..10_000 {
      let pos = (i * 7919) % 5000;

      let expected = pos < 70 * WORD_SIZE && reference.insert(pos);

      assert_eq!(set.insert(pos), expected, "pos={pos}");
    }
  }
}

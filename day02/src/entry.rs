use std::{
    arch::x86_64::{
        __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_set1_epi8,
    },
    ops::Sub,
};

const COLORS: [u8; 6] = [b'r', b'o', b'y', b'g', b'b', b'v'];

/// Counts each color in whole 32-byte chunks of `program` (any tail is ignored).
///
/// # Safety
/// The CPU must support AVX2.
#[target_feature(enable = "avx2")]
unsafe fn count_chunks_avx2(program: &[u8]) -> [i32; 6] {
    let targets: [__m256i; 6] = COLORS.map(|c| _mm256_set1_epi8(c as i8));
    let mut counts = [0; 6];

    for chunk in program.chunks_exact(32) {
        // SAFETY: `chunk` is exactly 32 bytes; the load is unaligned.
        let data = unsafe { _mm256_loadu_si256(chunk.as_ptr().cast()) };

        for (target, count) in targets.into_iter().zip(counts.iter_mut()) {
            let mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(data, target)) as u32;
            *count += mask.count_ones() as i32;
        }
    }

    counts
}

fn count_scalar(program: &[u8], counts: &mut [i32; 6]) {
    for b in program {
        if let Some(idx) = COLORS.iter().position(|c| c == b) {
            counts[idx] += 1;
        }
    }
}

#[derive(Default, Debug)]
pub struct Entries {
    pub red: i32,
    pub orange: i32,
    pub yellow: i32,
    pub green: i32,
    pub blue: i32,
    pub violet: i32,
}

#[derive(Clone, Copy)]
enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Waypoint {
    fn calc_distance(&self, other: &Self, count: i32) -> i32 {
        let distance = *other - *self;
        (count - 1) * 6 + distance
    }
}

impl Sub for Waypoint {
    type Output = i32;

    /// Clockwise distance travelled from `rhs` to `self`, always in `1..=6`
    /// (same waypoint is a full lap), mirroring `distance` in `main.rs`.
    fn sub(self, rhs: Self) -> Self::Output {
        let d = self as i32 - rhs as i32;
        if d <= 0 { d + 6 } else { d }
    }
}

impl Entries {
    pub fn max_distance(&self) -> i32 {
        let mut distance = 0;
        let mut current = Waypoint::Red;

        for waypoint in [
            Waypoint::Red,
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
        ] {
            let entries = self.get(waypoint);
            if entries > 0 {
                distance += current.calc_distance(&waypoint, entries);
                current = waypoint;
            }
        }

        distance
    }

    fn get(&self, waypoint: Waypoint) -> i32 {
        match waypoint {
            Waypoint::Red => self.red,
            Waypoint::Orange => self.orange,
            Waypoint::Yellow => self.yellow,
            Waypoint::Green => self.green,
            Waypoint::Blue => self.blue,
            Waypoint::Violet => self.violet,
        }
    }
}

impl From<&str> for Entries {
    fn from(value: &str) -> Self {
        let program = value.as_bytes();
        let split = program.len() / 32 * 32;
        let (head, tail) = program.split_at(split);

        let mut counts = [0; 6];
        if is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 support was just verified at runtime.
            counts = unsafe { count_chunks_avx2(head) };
        } else {
            count_scalar(head, &mut counts);
        }
        count_scalar(tail, &mut counts);

        Entries::from(counts)
    }
}

impl From<[i32; 6]> for Entries {
    fn from(value: [i32; 6]) -> Self {
        let [red, orange, yellow, green, blue, violet] = value;

        Entries {
            red,
            orange,
            yellow,
            green,
            blue,
            violet,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_match_naive_across_chunk_boundaries() {
        let letters = b"roygbv";
        for len in [0, 1, 31, 32, 33, 64, 100, 1003] {
            let s: String = (0..len)
                .map(|i| letters[(i * 7 + i / 5) % 6] as char)
                .collect();
            let e = Entries::from(s.as_str());
            let n = |c| s.bytes().filter(|&b| b == c).count() as i32;
            assert_eq!(
                (e.red, e.orange, e.yellow, e.green, e.blue, e.violet),
                (n(b'r'), n(b'o'), n(b'y'), n(b'g'), n(b'b'), n(b'v')),
                "len {len}"
            );
        }
    }

    #[test]
    fn max_distance_examples() {
        for (program, expected) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(Entries::from(program).max_distance(), expected, "{program}");
        }
    }

    #[test]
    fn scalar_matches_avx2() {
        let s: String = (0..200).map(|i| COLORS[(i * 5 + i / 3) % 6] as char).collect();
        let mut scalar = [0; 6];
        count_scalar(s.as_bytes(), &mut scalar);
        if is_x86_feature_detected!("avx2") {
            let head = &s.as_bytes()[..192];
            let mut simd = unsafe { count_chunks_avx2(head) };
            count_scalar(&s.as_bytes()[192..], &mut simd);
            assert_eq!(simd, scalar);
        }
    }
}

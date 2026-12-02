use std::{
    arch::x86_64::{_mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_set1_epi8},
    ops::Sub,
};

unsafe fn count_entries(program: &[u8], waypoint: u8) -> i32 {
    unsafe {
        let target = _mm256_set1_epi8(waypoint as i8);
        let mut count = 0;
        let mut chunks = program.chunks_exact(32);

        for chunk in &mut chunks {
            let data = _mm256_loadu_si256(chunk.as_ptr().cast());

            let matches = _mm256_cmpeq_epi8(data, target);
            let mask = _mm256_movemask_epi8(matches) as u32;

            count += mask.count_ones() as i32;
        }

        count
            + chunks
                .remainder()
                .iter()
                .filter(|&&b| b == waypoint)
                .count() as i32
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
            if let entries = self.get(waypoint)
                && entries > 0
            {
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

        std::thread::scope(|s| {
            let red = s.spawn(move || unsafe { count_entries(program, b'r') });
            let orange = s.spawn(move || unsafe { count_entries(program, b'o') });
            let yellow = s.spawn(move || unsafe { count_entries(program, b'y') });
            let green = s.spawn(move || unsafe { count_entries(program, b'g') });
            let blue = s.spawn(move || unsafe { count_entries(program, b'b') });
            let violet = s.spawn(move || unsafe { count_entries(program, b'v') });

            Self {
                red: red.join().unwrap(),
                orange: orange.join().unwrap(),
                yellow: yellow.join().unwrap(),
                green: green.join().unwrap(),
                blue: blue.join().unwrap(),
                violet: violet.join().unwrap(),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_match_naive_across_chunk_boundaries() {
        let letters = b"roygbv";
        for len in [0, 1, 31, 32, 33, 64, 100, 1003] {
            let s: String = (0..len).map(|i| letters[(i * 7 + i / 5) % 6] as char).collect();
            let e = Entries::from(s.as_str());
            let n = |c| s.bytes().filter(|&b| b == c).count() as i32;
            assert_eq!(
                (e.red, e.orange, e.yellow, e.green, e.blue, e.violet),
                (n(b'r'), n(b'o'), n(b'y'), n(b'g'), n(b'b'), n(b'v')),
                "len {len}"
            );
        }
    }
}

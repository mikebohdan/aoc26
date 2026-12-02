use std::{cmp::Reverse, collections::HashMap, env, fs, path::Path};

/// Counts each ID (blank lines ignored) and returns `(id, count)` pairs
/// sorted by descending count; ties are broken by ascending ID so the
/// result is deterministic.
fn counts(input: &str) -> Vec<(u64, usize)> {
    let mut map: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id = line
            .parse()
            .unwrap_or_else(|e| panic!("invalid id {line:?}: {e}"));
        *map.entry(id).or_default() += 1;
    }
    let mut v: Vec<_> = map.into_iter().collect();
    v.sort_unstable_by_key(|&(id, n)| (Reverse(n), id));
    v
}

/// Multiplies the first three IDs, panicking on too few IDs or overflow.
fn product3<'a>(ids: impl Iterator<Item = &'a (u64, usize)>) -> String {
    let ids: Vec<u64> = ids.take(3).map(|&(id, _)| id).collect();
    assert!(ids.len() == 3, "need at least 3 distinct ids, got {}", ids.len());
    ids.into_iter()
        .try_fold(1u64, u64::checked_mul)
        .expect("product overflows u64")
        .to_string()
}

fn part1(input: &str) -> String {
    product3(counts(input).iter())
}

fn part2(input: &str) -> String {
    product3(counts(input).iter().rev())
}

/// `cargo run -p day01 -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e} (run `just input 1`)", path.display()));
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

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), "193050");
    }

    #[test]
    fn blank_lines_ignored() {
        let input = format!("\n{EXAMPLE}\n\n");
        assert_eq!(part1(&input), "186276");
        assert_eq!(part2(&input), "193050");
    }

    #[test]
    fn ties_are_deterministic() {
        // 1, 2, 3, 4 all appear once: top = smallest ids, bottom = largest ids.
        assert_eq!(part1("4\n3\n2\n1\n"), "6");
        assert_eq!(part2("4\n3\n2\n1\n"), "24");
    }

    #[test]
    #[should_panic(expected = "at least 3 distinct")]
    fn too_few_ids() {
        part1("1\n2\n2\n");
    }

    #[test]
    #[should_panic(expected = "overflows")]
    fn overflow_detected() {
        let big = u64::MAX;
        part1(&format!("{}\n{}\n{big}\n", big - 1, big - 2));
    }
}

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, hash_map::Entry},
    env, fs,
    path::Path,
};

struct Item<'a> {
    id: &'a str,
    num: usize,
}

impl<'a> Item<'a> {
    fn new(id: &'a str, num: usize) -> Self {
        Self { id, num }
    }
}

impl<'a> From<(&'a str, usize)> for Item<'a> {
    fn from(value: (&'a str, usize)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl<'a> PartialEq for Item<'a> {
    fn eq(&self, other: &Self) -> bool {
        self.num == other.num
    }
}

impl<'a> Eq for Item<'a> {}

impl<'a> PartialOrd for Item<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<'a> Ord for Item<'a> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.num.cmp(&other.num)
    }
}

fn part1(input: &str) -> String {
    let mut idx = HashMap::new();
    for num in input.lines() {
        match idx.entry(num) {
            Entry::Occupied(occupied_entry) => {
                *occupied_entry.into_mut() += 1;
            }
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(1);
            }
        }
    }
    let mut queue = BinaryHeap::from_iter(idx.into_iter().map(Item::from));
    let mut num: u64 = 1;
    let mut picked = 0;

    while picked < 3
        && let Some(item) = queue.pop()
    {
        num *= item.id.parse::<u64>().unwrap();
        picked += 1;
    }
    num.to_string()
}

fn part2(input: &str) -> String {
    let mut idx = HashMap::new();
    for id in input.lines().filter(|s| !s.is_empty()) {
        match idx.entry(id) {
            Entry::Occupied(occupied_entry) => {
                *occupied_entry.into_mut() += 1;
            }
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert_entry(1);
            }
        }
    }
    let mut heap = BinaryHeap::from_iter(idx.into_iter().map(Item::from).map(Reverse));
    let mut least_common: Vec<u64> = Vec::with_capacity(3);
    while least_common.len() < 3
        && let Some(Reverse(item)) = heap.pop()
    {
        least_common.push(item.id.parse::<u64>().unwrap());
    }
    least_common.iter().product::<u64>().to_string()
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
}

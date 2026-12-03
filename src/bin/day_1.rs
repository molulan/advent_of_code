use std::collections::{BTreeSet, HashMap};

fn part_1_and_2(ids: &str) -> (i32, i32) {
    let mut count: HashMap<i32, i32> = HashMap::new();
    for id in ids.split_whitespace() {
        let id: i32 = id.parse().unwrap();
        *count.entry(id).or_insert(0) += 1;
    }

    let mut heap: BTreeSet<(i32, i32)> = count.into_iter().map(|(id, c)| (c, id)).collect();

    let mut most_common = 1;
    let mut least_common = 1;
    for _ in 0..3 {
        let (_, max) = heap.pop_last().unwrap();
        most_common *= max;
        let (_, min) = heap.pop_first().unwrap();
        least_common *= min;
    }

    return (most_common, least_common);
}
// Cleaner approach for both parts in one (should split them though now)
fn _both_parts(ids: &str) -> (i32, i32) {
    let mut count: HashMap<i32, i32> = HashMap::new();
    for id in ids.split_whitespace() {
        let id: i32 = id.parse().unwrap();
        *count.entry(id).or_insert(0) += 1;
    }

    let ordered_by_count: BTreeSet<(i32, i32)> = count.into_iter().map(|(id, c)| (c, id)).collect();

    let most_common = ordered_by_count.iter().take(3).map(|&(_, id)| id).product();
    let least_common = ordered_by_count
        .iter()
        .rev()
        .take(3)
        .map(|&(_, id)| id)
        .product();

    (most_common, least_common)
}

fn main() {
    let input = "57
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
    76";

    let (most_common, least_common) = part_1_and_2(input);
    println!("Part 1: {most_common}");
    println!("Part 2: {least_common}");
}

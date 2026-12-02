use std::collections::HashMap;

fn main() {
    const PUZZLE_INPUT: &str = include_str!("../input/puzzle1.txt");
    let combined_id = find_combined_id(PUZZLE_INPUT);

    println!("The three most common ids multiply to {}", combined_id)
}

fn find_combined_id(input: &str) -> i32 {
    let numbers: Vec<i32> = input
    .lines()
    .map(|line| line.trim().parse::<i32>().expect("Couldnt convert to int"))
    .collect();

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for num in numbers {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<(i32, usize)> = counts.into_iter().collect();

    sorted_counts = sort_low(sorted_counts);
    sorted_counts.truncate(3);

    let combined_id: i32 = sorted_counts
    .iter()
    .map(|(num, _count)| num)
    .product();

    combined_id
}

fn sort_high(ids: Vec<(i32, usize)>) -> Vec<(i32, usize)> {
    let mut sorted_ids = ids;
    sorted_ids.sort_by(|a, b| b.1.cmp(&a.1));
    sorted_ids
}

fn sort_low(ids: Vec<(i32, usize)>) -> Vec<(i32, usize)> {
    let mut sorted_ids = ids;
    sorted_ids.sort_by(|a, b| a.1.cmp(&b.1));
    sorted_ids
}
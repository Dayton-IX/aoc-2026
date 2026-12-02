use serde::Deserialize;
use std::collections::HashMap;
use std::{fs, u32};

#[derive(Deserialize)]
struct Input {
    ids: Vec<u32>,
}

#[derive(Debug)]
struct PuzzleResult {
    top3_mult: u32,
    bottom3_mult: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("list.json")?;
    let input: Input = serde_json::from_str(&contents)?;

    let mut counts: HashMap<u32, usize> = HashMap::new();
    for id in &input.ids {
        *counts.entry(*id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&u32, &usize)> = counts.iter().collect();
    let mut puzzle_result = PuzzleResult {
        top3_mult: 0,
        bottom3_mult: 0,
    };

    // part one: highest first
    pairs.sort_unstable_by_key(|&(_, &count)| std::cmp::Reverse(count));

    puzzle_result.top3_mult = pairs.iter().take(3).map(|(num, _)| **num).product::<u32>();

    // part two: lowest first
    pairs.sort_unstable_by_key(|&(_, &count)| count);

    puzzle_result.bottom3_mult = pairs.iter().take(3).map(|(num, _)| **num).product::<u32>();

    print!("{:?}", puzzle_result);

    Ok(())
}

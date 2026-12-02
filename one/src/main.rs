use serde::Deserialize;
use std::collections::HashMap;
use std::fs;

#[derive(Deserialize)]
struct Input {
    ids: Vec<u32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("list.json")?;
    let input: Input = serde_json::from_str(&contents)?;

    let mut counts: HashMap<u32, usize> = HashMap::new();
    for id in &input.ids {
        *counts.entry(*id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&u32, &usize)> = counts.iter().collect();
    // part one: highest first
    pairs.sort_unstable_by_key(|&(_, &count)| std::cmp::Reverse(count));

    for (num, count) in pairs.iter().take(3) {
        println!("{num} -> {count}")
    }

    // part two: lowest first
    pairs.sort_unstable_by_key(|&(_, &count)| count);

    for (num, count) in pairs.iter().take(3) {
        println!("{num} -> {count}")
    }

    Ok(())
}

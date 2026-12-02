use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct Input {
    ids: Vec<u32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("list.json")?;
    let input: Input = serde_json::from_str(&contents)?;

    for id in &input.ids {
        println!("{}", id)
    }

    Ok(())
}

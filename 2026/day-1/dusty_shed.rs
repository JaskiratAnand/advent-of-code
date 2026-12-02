use std::{cmp::Reverse, collections::HashMap, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let ids: Vec<u32> = include_str!("input.txt")
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;

    let mut freq_map: HashMap<u32, usize> = HashMap::new();
    for &id in &ids {
        *freq_map.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u32, usize)> = freq_map.into_iter().collect();
    pairs.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));

    let product_3_most: u32 = pairs.iter().take(3).map(|(id, _)| id).product();
    let product_3_least: u32 = pairs.iter().rev().take(3).map(|(id, _)| id).product();

    println!("{}", product_3_most);
    println!("{}", product_3_least);

    Ok(())
}

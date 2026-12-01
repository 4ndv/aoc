use std::{collections::HashMap, fs};

fn main() {
    let mut ids: Vec<u32> = fs::read_to_string("input.txt")
        .unwrap()
        .trim_ascii()
        .split("\n")
        .map(|x| x.parse::<u32>().unwrap())
        .collect();

    let mut counts: HashMap<u32, u8> = HashMap::new();

    for x in ids.iter() {
        if let Some(c) = counts.get_mut(x) {
            *c += 1;
        } else {
            counts.insert(*x, 1);
        }
    }

    ids.sort();
    ids.dedup();
    ids.sort_by(|a, b| counts[b].cmp(&counts[a]));

    println!("{}", ids.iter().take(3).fold(1, |acc, v| acc * v));
    println!("{}", ids.iter().rev().take(3).fold(1, |acc, v| acc * v));
}

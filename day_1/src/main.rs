use std::fs::File;
use std::io::{BufRead, BufReader};
use std::env::args_os;
use std::collections::HashMap;

fn main() {
    let mut ids = HashMap::new();
    let input_file = args_os()
        .skip(1)
        .next()
        .expect("No file path specified");

    let file = File::open(input_file).expect("Failed to open file");

    let reader = BufReader::new(file);

    for line in reader.lines().map(|maybe_line| maybe_line.expect("Failed to read line")) {
        if let Ok(id) = line.parse::<usize>() {
            if let Some(count) = ids.get_mut(&id) {
                *count += 1;
            }
            else {
                ids.insert(id, 1);
            }
        }
    }

    // Sort
    let mut ids = ids.into_iter().collect::<Vec<_>>();
    ids.sort_by_key(|(_, count)| *count);

    println!("{}", ids.iter().rev().take(3).map(|(id, _)| *id).fold(1, |acc, id| acc * id));
    println!("{}", ids.iter().take(3).map(|(id, _)| *id).fold(1, |acc, id| acc * id));
}

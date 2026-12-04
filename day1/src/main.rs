use std::collections::HashMap;
// Find 3 most common numbers in list and multiply
use std::fs::File;
use std::io::{BufRead, BufReader};


fn main() {
    let file = File::open("src/puzzle_input_1.txt").expect("Failed to read file.");

    let reader = BufReader::new(file);

    let mut frequency: HashMap<i32, u16> = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line.expect("Failed to read Line.").parse().unwrap();

        // Either incremements the key by 1 or creates a new key pair with starting value 1
        frequency.entry(num).and_modify(|s| *s += 1).or_insert(1);
    }

    let mut sorted: Vec<(&i32, &u16)> = frequency.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    println!("Most Common IDs:");
    println!("1st: {}, {}", sorted[0].0, sorted[0].1);
    println!("2nd: {}, {}", sorted[1].0, sorted[1].1);
    println!("3rd: {}, {}", sorted[2].0, sorted[2].1);
    println!("Product: {}", sorted[0].0 * sorted[1].0 * sorted[2].0);

    sorted.reverse();

    println!("Least Common IDs:");
    println!("1st: {}, {}", sorted[0].0, sorted[0].1);
    println!("2nd: {}, {}", sorted[1].0, sorted[1].1);
    println!("3rd: {}, {}", sorted[2].0, sorted[2].1);
    println!("Product: {}", sorted[0].0 * sorted[1].0 * sorted[2].0);
}

use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("src/puzzle_input_1.txt").expect("Failed to read file.");
    let reader = BufReader::new(file);
    let mut map: Vec<Vec<char>> = Vec::new();

    for line in reader.lines() {
        let row = line.expect("Failed to read line.").chars().collect();
        map.push(row);
    }

    println!("Part 1:");
    part1(&map);
    println!("Part 2:");
    part2(&map);
}

fn part1(map: &[Vec<char>]) {
    let width = map[0].len();
    let height = map.len();
    let tree_char = '#';
    let mut square_count: i32 = 0;

    // Loop through every square size possible
    for square_size in 1..width.min(height) {
        for i in 0..width - square_size {
            for j in 0..height - square_size {
                let top_left = map[j][i];
                let top_right = map[j][i + square_size];
                let bottom_left = map[j + square_size][i];
                let bottom_right = map[j + square_size][i + square_size];

                if top_left == tree_char && top_right == tree_char && bottom_left == tree_char && bottom_right == tree_char {
                    square_count += 1;
                }
            }
        }
    }

    println!("{}", square_count);
}

fn part2(map: &Vec<Vec<char>>) {
    let width = map[0].len();
    let height = map.len();
    let tree_char = '#';
    let mut square_count: i32 = 0;

    // Loop through every square size possible
    for square_size in 1..width.min(height) {
        for i in 0..width - square_size {
            for j in 0..height - square_size {
                let top_left = map[j][i];
                let top_right = map[j][i + square_size];
                let bottom_left = map[j + square_size][i];
                let bottom_right = map[j + square_size][i + square_size];

                if top_left == tree_char && top_right == tree_char && bottom_left == tree_char && bottom_right == tree_char {
                    square_count += 1;
                }
            }
        }
    }

    println!("{}", square_count);
}
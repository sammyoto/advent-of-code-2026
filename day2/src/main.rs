use std::fs;
use std::collections::HashMap;

fn main() {
    println!("Part 1:");
    part1(None);
    println!("Part 2:");
    part2();
}

fn part1(instruction: Option<String>) {
    let mut robot_map = HashMap::new();
    robot_map.insert('r', 0);
    robot_map.insert('o', 1);
    robot_map.insert('y', 2);
    robot_map.insert('g', 3);
    robot_map.insert('b', 4);
    robot_map.insert('v', 5);

    let mut map_pointer: char = 'r';
    let mut total_distance: i32 = 0;
    let mut instructions: String;

    if instruction.is_none() {
        instructions = fs::read_to_string("src/puzzle_input_1.txt").expect("Read instructions.");
    } else {
        instructions = instruction.unwrap();
    }

    for c in instructions.chars() {
        let curr_index: &i32 = robot_map.get(&map_pointer).unwrap();
        let new_index: &i32 = robot_map.get(&c).unwrap();

        if curr_index < new_index {
            total_distance += new_index - curr_index;
        } else if curr_index >= new_index {
            total_distance += 6 - (curr_index - new_index);
        }

        map_pointer = c;
    }

    println!("Total Distance: {}", total_distance);
}

fn part2() {
    let mut robot_distance_map = HashMap::new();
    robot_distance_map.insert('r', ['r', 'v', 'b', 'g', 'y', 'o']);
    robot_distance_map.insert('o', ['o', 'r', 'v', 'b', 'g', 'y']);
    robot_distance_map.insert('y', ['y', 'o', 'r', 'v', 'b', 'g']);
    robot_distance_map.insert('g', ['g', 'y', 'o', 'r', 'v', 'b']);
    robot_distance_map.insert('b', ['b', 'g', 'y', 'o', 'r', 'v']);
    robot_distance_map.insert('v', ['v', 'b', 'g', 'y', 'o', 'r']);

    let mut instructions: Vec<char> = fs::read_to_string("src/puzzle_input_1.txt").expect("Read instructions.").chars().collect();

    // Sort instructions to get most distance
    for i in 0..instructions.len() {
        let distance_map = robot_distance_map.get(&'r').unwrap();
        let next_char = instructions[i];

        for char in distance_map {
            if &next_char == char {
                break;
            }

            // Finds at what index the next best char is at
            let next_best = instructions.iter()
                .enumerate()
                .skip(i + 1)
                .find(|&(_, ch)| ch == char)
                .map(|(index, _)| index);

            if let Some(j) = next_best {
                instructions.swap(i, j);
                break;
            }
        }
    }

    let final_instructions: String = instructions.into_iter().collect();

    part1(Some(final_instructions));
}
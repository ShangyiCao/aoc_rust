use itertools::Itertools;
use std::env;
use std::fs;
use std::println;

fn color_idx(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("bad color {c}"),
    }
}

fn march(instruction: i64, result: &mut i64) {
    *result += distance(instruction, *result);
}

fn distance(instruction: i64, result: i64) -> i64 {
    let dist: i64;
    if instruction > result.rem_euclid(6) {
        dist = instruction - result.rem_euclid(6);
    } else {
        dist = instruction + 6 - result.rem_euclid(6);
    }
    dist
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided.");
    let input = fs::read_to_string(file_name).expect("Failed to read file");
    let mut instructions: Vec<i64> = input.chars().map(|c| color_idx(c)).collect();

    let mut result_1: i64 = 0;
    for &instruction in &instructions {
        march(instruction, &mut result_1);
    }
    println!("{result_1}");

    let mut result_2: i64 = 0;
    while !(instructions.is_empty()) {
        let p_instruction = instructions
            .iter()
            .position_max_by_key(|&&i| distance(i, result_2))
            .unwrap();
        march(instructions[p_instruction], &mut result_2);
        instructions.remove(p_instruction);
    }
    println!("{result_2}");
}

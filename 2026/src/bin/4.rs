use itertools::Itertools;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::println;

fn all_blocks_match(s: &str, n: usize) -> bool {
    (0..n).all(|i| {
        s.bytes()
            .skip(i)
            .step_by(n)
            .filter(|&c| c != b'?')
            .all_equal()
    })
}

fn number_of_instructions(s: &str) -> usize {
    let count = s
        .chars()
        .filter(|&c| c != '?')
        .collect::<HashSet<_>>()
        .len();
    for n in count.max(1)..s.len() {
        if all_blocks_match(&s, n) {
            return n;
        }
    }
    s.len()
}
fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();
    let mut result_1: usize = 0;
    for line in &lines {
        result_1 += number_of_instructions(&line);
    }
    println!("{result_1}");

    let big_line = lines.concat();
    println!("{}", number_of_instructions(&big_line));
}

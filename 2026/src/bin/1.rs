use itertools::Itertools;
use std::env;
use std::fs;

fn main() {
    let file_name = env::args().nth(1).expect("provide input filename");
    let input = fs::read_to_string(file_name).expect("failed to read input file");
    let nums: Vec<i64> = input
        .split_whitespace()
        .map(|l| l.parse().unwrap())
        .collect();
    let counts = nums.iter().counts();
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, c)| std::cmp::Reverse(c));

    let mut result_1 = 1;
    for (n, _) in sorted.iter().take(3) {
        result_1 *= *n;
    }
    println!("{result_1}");

    let mut result_2 = 1;
    for (n, _) in sorted.iter().rev().take(3) {
        result_2 *= *n;
    }
    println!("{result_2}");
}

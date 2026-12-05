use core::panic;
use itertools::{Itertools, repeat_n};
use std::collections::{HashSet, VecDeque};
use std::env;
use std::fs;
use std::println;

fn apply(button: &str, display: &i64) -> i64 {
    if let Ok(value) = button.parse::<i64>() {
        if *display == 0 {
            return value;
        } else {
            return format!("{}{}", display, value).parse::<i64>().unwrap();
        }
    }
    if button.starts_with('*') {
        let value = button.strip_prefix("*").unwrap().parse::<i64>().unwrap();
        return *display * value;
    }
    if button.starts_with('/') {
        let value = button.strip_prefix("/").unwrap().parse::<i64>().unwrap();
        return *display / value;
    }
    if button.contains("->") {
        let o2t: Vec<&str> = button.split("->").collect();
        let origin = o2t[0];
        let target = o2t[1];
        return display
            .to_string()
            .replace(origin, target)
            .parse::<i64>()
            .unwrap();
    }
    if button == "oct" {
        return format!("{:o}", display).parse::<i64>().unwrap();
    }
    if button == "bksp" {
        return *display / 10;
    }
    panic!("Unrecognized button");
}

fn neighbors(start: i64, buttons: &[&str]) -> Vec<i64> {
    let mut result: Vec<i64> = Vec::new();
    for button in buttons {
        let neighbour = apply(button, &start);
        if neighbour < 10000 {
            result.push(neighbour);
        }
    }
    result
}

fn reachable(start: i64, target: i64, buttons: &[&str]) -> bool {
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        if node == target {
            return true;
        }
        for next in neighbors(node, &buttons) {
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    false
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided.");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let buttons: Vec<&str> = file
        .split(' ')
        .map(|s| s.trim_matches(|c| c == '[' || c == ']' || c == '\n'))
        .collect();

    let mut record: HashSet<i64> = HashSet::new();
    for n in 1..=3 {
        for used_buttons in repeat_n(buttons.iter(), n).multi_cartesian_product() {
            let mut display = 0;
            for button in &used_buttons {
                display = apply(&button, &display);
            }
            record.insert(display);
        }
    }

    let result_1: i64 = record.iter().sum();
    println!("{result_1}");

    let result_2: i64 = (0..10000).filter(|&x| reachable(0, x, &buttons)).sum();
    println!("{result_2}");
}

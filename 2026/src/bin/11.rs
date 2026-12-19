use std::env;
use std::fs;
use std::panic;

use itertools::Itertools;

fn condition_satisfied(condition: &str, acc: i64) -> bool {
    if let Some((_, symbol, value)) = condition.split(" ").collect_tuple() {
        match symbol {
            "<" => return acc < value.parse::<i64>().unwrap(),
            ">" => return acc > value.parse::<i64>().unwrap(),
            _ => panic!("Unexpected inequality symbol"),
        };
    } else {
        panic!("Failed to parse condition")
    }
}

fn perform_operation(operation: &str, acc: &mut i64) {
    if let Some((_, _, operand1, operator, operand2)) = operation.split(" ").collect_tuple() {
        match operator {
            "+" => *acc += operand2.parse::<i64>().unwrap(),
            "-" => *acc = operand1.parse::<i64>().unwrap() - *acc,
            _ => panic!("Unexpected operator"),
        };
    } else {
        panic!("Failed to parse operation {operation}")
    }
}

fn main() {
    let filename = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(filename).expect("Unable to read Input file");
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();
    let mut acc = 2026;
    for line in lines {
        if let Some((operation, condition)) = line.split(" if ").collect_tuple() {
            if condition_satisfied(condition, acc) {
                perform_operation(operation, &mut acc);
            }
        } else {
            perform_operation(line, &mut acc);
        }
    }
    println!("{acc}");
}

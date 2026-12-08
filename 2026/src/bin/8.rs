use std::env;
use std::error::Error;
use std::{fs, println};

use z3::DeclKind::SeqLength;

fn ln(n: usize, l0: usize) -> usize {
    l0 + (1..=n).sum::<usize>()
}

fn find_step(id: usize, l0: usize) -> usize {
    let mut l = l0;
    let mut step = 0;
    while l < id {
        step += 1;
        l += step;
    }
    step
}

fn find_password(seed: &Vec<char>, start: usize, length: usize) {
    let l0 = seed.len();
    let password: String = (start..start + length)
        .map(|i| {
            let mut id = i;
            let mut step = find_step(id, l0);
            while id > l0 {
                id = ln(step, l0) + step - id;
                step = find_step(id, l0);
            }
            return seed[id - 1];
        })
        .collect();
    println!("{password}");
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_name = env::args().nth(1).ok_or("Input file not provided")?;
    let file = fs::read_to_string(file_name)?;
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();

    let seed: Vec<char> = lines[0]
        .split(" ")
        .last()
        .ok_or("Failed to get seed")?
        .trim()
        .chars()
        .collect();
    let start = lines[1]
        .split(" ")
        .last()
        .ok_or("Failed to get start")?
        .trim()
        .parse::<usize>()?;
    let length = lines[2]
        .split(" ")
        .last()
        .ok_or("Failed to get length")?
        .trim()
        .parse::<usize>()?;
    find_password(&seed, start, length);
    find_password(&seed, start + 100000000000000, length);
    Ok(())
}

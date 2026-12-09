use core::panic;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::print;
use std::println;

use itertools::Itertools;

fn in_domain(grid: &[Vec<char>], i: i32, j: i32) -> bool {
    let nx = grid[0].len() as i32;
    let ny = grid.len() as i32;
    i >= 0 && i < nx && j >= 0 && j < ny
}

fn left_open(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(&grid, i as i32 - 1, j as i32) {
        return ['F', 'L', '-'].contains(&grid[j][i - 1]);
    }
    false
}
fn left_closed(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(grid, i as i32 - 1, j as i32) {
        if grid[j][i - 1] == '.' {
            return false;
        }
    }
    !left_open(grid, i, j)
}

fn right_open(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(&grid, i as i32 + 1, j as i32) {
        return ['7', 'J', '-'].contains(&grid[j][i + 1]);
    }
    false
}
fn right_closed(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(grid, i as i32 + 1, j as i32) {
        if grid[j][i + 1] == '.' {
            return false;
        }
    }
    !right_open(grid, i, j)
}

fn up_open(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(&grid, i as i32, j as i32 - 1) {
        return ['7', 'F', '|'].contains(&grid[j - 1][i]);
    }
    false
}
fn up_closed(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(grid, i as i32, j as i32 - 1) {
        if grid[j - 1][i] == '.' {
            return false;
        }
    }
    !up_open(grid, i, j)
}

fn down_open(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(&grid, i as i32, j as i32 + 1) {
        return ['J', 'L', '|'].contains(&grid[j + 1][i]);
    }
    false
}
fn down_closed(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if in_domain(grid, i as i32, j as i32 + 1) {
        if grid[j + 1][i] == '.' {
            return false;
        }
    }
    !down_open(grid, i, j)
}

fn find_openings(grid: &[Vec<char>], i: usize, j: usize) -> HashSet<char> {
    let mut openings = HashSet::new();
    if left_open(&grid, i, j) {
        openings.insert('l');
    }
    if right_open(&grid, i, j) {
        openings.insert('r');
    }
    if up_open(&grid, i, j) {
        openings.insert('u');
    }
    if down_open(&grid, i, j) {
        openings.insert('d');
    }
    openings
}

fn find_closings(grid: &[Vec<char>], i: usize, j: usize) -> HashSet<char> {
    let mut closings = HashSet::new();
    if left_closed(&grid, i, j) {
        closings.insert('l');
    }
    if right_closed(&grid, i, j) {
        closings.insert('r');
    }
    if up_closed(&grid, i, j) {
        closings.insert('u');
    }
    if down_closed(&grid, i, j) {
        closings.insert('d');
    }
    closings
}

fn openings2trace(o: (&char, &char)) -> char {
    match o {
        ('l', 'u') => 'J',
        ('l', 'r') => '-',
        ('d', 'l') => '7',
        ('r', 'u') => 'L',
        ('d', 'u') => '|',
        ('d', 'r') => 'F',
        _ => panic!("Unknown"),
    }
}

fn closings2trace(c: (&char, &char)) -> char {
    match c {
        ('l', 'u') => 'F',
        ('l', 'r') => '|',
        ('d', 'l') => 'L',
        ('r', 'u') => '7',
        ('d', 'u') => '-',
        ('d', 'r') => 'J',
        _ => panic!("Unknown {c:?}"),
    }
}

fn trace2time(t: &char) -> i64 {
    match t {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '#' => 0,
        '.' => 0,
        _ => panic!("Unknown trace {t}"),
    }
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();
    let mut grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();

    let nx = grid[0].len();
    let ny = grid.len();
    let mut rescan = true;
    while rescan {
        rescan = false;
        for j in 0..ny {
            for i in 0..nx {
                if grid[j][i] == '.' {
                    let openings = find_openings(&grid, i, j);
                    if openings.len() == 2 {
                        let o: (&char, &char) = openings.iter().sorted().collect_tuple().unwrap();
                        grid[j][i] = openings2trace(o);
                        rescan = true;
                    }
                    let closings = find_closings(&grid, i, j);
                    if closings.len() == 2 {
                        let c: (&char, &char) = closings.iter().sorted().collect_tuple().unwrap();
                        grid[j][i] = closings2trace(c);
                        rescan = true;
                    }
                }
            }
        }
    }

    let mut result_1: i64 = 0;
    for j in 0..ny {
        for i in 0..nx {
            let position_factor = (1 + j + i * 1000) as i64;
            result_1 += trace2time(&grid[j][i]) * position_factor;
        }
    }
    println!("{result_1}");
}

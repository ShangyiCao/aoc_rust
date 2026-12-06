use std::collections::HashSet;
use std::collections::VecDeque;
use std::env;
use std::fs;
extern crate good_lp;

fn bfs(goal: Vec<i32>, buttons: &[Vec<i32>]) -> i32 {
    let mut queue = VecDeque::<(usize, Vec<i32>, i32)>::new();
    for id in 0..buttons.len() {
        queue.push_back((id, vec![0; goal.len()], 0));
    }
    let mut visited = HashSet::<(usize, Vec<i32>)>::new();
    while !queue.is_empty() {
        let (id, current, mut count) = queue.pop_front().unwrap();
        if visited.contains(&(id, current.clone())) {
            continue;
        }
        visited.insert((id, current.clone()));
        let new_current: Vec<i32> = current
            .iter()
            .zip(buttons[id].iter())
            .map(|(x, y)| (x + y) % 2)
            .collect();
        count = count + 1;
        if new_current == goal {
            return count;
        }
        for j in 0..buttons.len() {
            queue.push_back((j, new_current.clone(), count));
        }
    }
    0
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provides");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let mut sum1: i32 = 0;
    for line in file.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let goal_str = parts[0];
        let goal: Vec<i32> = goal_str[1..goal_str.len() - 1]
            .chars()
            .map(|c| if c == '#' { 1 } else { 0 })
            .collect();
        let mut buttons = Vec::<Vec<i32>>::new();
        for button_str in &parts[1..parts.len() - 1] {
            let mut button: Vec<i32> = vec![0; goal.len()];
            for num_str in button_str[1..button_str.len() - 1].split(',') {
                button[num_str.parse::<usize>().unwrap()] = 1;
            }
            buttons.push(button);
        }
        sum1 += bfs(goal, &buttons);
    }
    println!("{sum1}");
}

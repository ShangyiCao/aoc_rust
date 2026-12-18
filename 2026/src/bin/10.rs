use core::panic;
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::println;

fn split_region(region: &[Vec<char>]) -> Vec<(usize, usize)> {
    let nx = region[0].len();
    let ny = region.len();
    let mut barriers = Vec::from([0]);
    for i in 1..nx - 1 {
        let mut is_barrier = true;
        for j in 0..ny {
            if region[j][i] != '#' {
                is_barrier = false;
                break;
            }
        }
        if is_barrier {
            barriers.push(i);
        }
    }
    barriers.push(nx - 1);
    let mut splits = Vec::new();
    for n in 0..barriers.len() - 1 {
        let left = barriers[n] + 1;
        let right = barriers[n + 1] - 1;
        splits.push((left, right));
    }
    splits
}

fn bfs(
    graph: &[Vec<Vec<(i64, i64)>>],
    (is, js): (usize, usize),
    (ie, je): (usize, usize),
) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = vec![vec![false; graph[0].len()]; graph.len()];
    visited[js][is] = true;
    queue.push_back(((is, js), 0));
    while !queue.is_empty() {
        let ((i, j), step) = queue.pop_front().unwrap();
        if (i, j) == (ie, je) {
            return step;
        }
        for (di, dj) in &graph[j][i] {
            let (ii, jj) = ((i as i64 + di) as usize, (j as i64 + dj) as usize);
            if !queue.contains(&((ii, jj), step + 1)) {
                visited[jj][ii] = true;
                queue.push_back(((ii, jj), step + 1));
            }
        }
    }
    panic!("Robot cannot reache shelter")
}

fn solve(region: &[Vec<char>]) -> usize {
    let ny = region.len();
    let subregions = split_region(region);
    subregions
        .into_iter()
        .map(|(left, right)| {
            let mut graph: Vec<Vec<Vec<(i64, i64)>>> =
                vec![vec![Vec::new(); right - left + 1]; ny - 2];
            let mut robot: (usize, usize) = (0, 0);
            let mut shelter: (usize, usize) = (0, 0);
            for j in 1..ny - 1 {
                for i in left..=right {
                    graph[j - 1][i - left] = vec![(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .into_iter()
                        .filter(|(di, dj)| {
                            region[(j as i64 + dj) as usize][(i as i64 + di) as usize] != '#'
                        })
                        .collect();
                    if region[j][i] == '@' {
                        robot = (i - left, j - 1);
                    }
                    if region[j][i] == 'S' {
                        shelter = (i - left, j - 1);
                    }
                }
            }
            bfs(&graph, robot, shelter)
        })
        .sum::<usize>()
}
fn main() {
    let filename = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(filename).expect("Unable to read input file");
    let regions: Vec<Vec<Vec<char>>> = file
        .split("\n\n")
        .into_iter()
        .map(|r| {
            let lines: Vec<&str> = r.lines().filter(|l| !l.is_empty()).collect();
            lines.into_iter().map(|l| l.chars().collect()).collect()
        })
        .collect();
    println!("{}", regions.iter().map(|r| solve(r)).product::<usize>());
}

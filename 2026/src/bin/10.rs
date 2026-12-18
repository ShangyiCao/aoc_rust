use core::panic;
use pathfinding::prelude::astar;
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::println;
use std::vec;

fn split_region(region: &[Vec<char>]) -> Vec<(usize, usize)> {
    let nx = region[0].len();
    let ny = region.len();
    let barriers: Vec<usize> = (0..nx)
        .filter(|&i| (0..ny).all(|j| region[j][i] == '#'))
        .collect();
    let mut subregions = Vec::new();
    for n in 0..barriers.len() - 1 {
        let left = barriers[n] + 1;
        let right = barriers[n + 1] - 1;
        subregions.push((left, right));
    }
    subregions
}

fn bfs(
    graph: &[Vec<Vec<(i64, i64)>>],
    (is, js): (usize, usize),
    (ie, je): (usize, usize),
) -> usize {
    let nx = graph[0].len();
    let ny = graph.len();
    let mut queue = VecDeque::new();
    let mut visited = vec![vec![false; nx]; ny];
    visited[js][is] = true;
    queue.push_back(((is, js), 0));
    while let Some(((i, j), step)) = queue.pop_front() {
        if (i, j) == (ie, je) {
            return step;
        }
        for (di, dj) in &graph[j][i] {
            let (ii, jj) = ((i as i64 + di) as usize, (j as i64 + dj) as usize);
            if !visited[jj][ii] {
                visited[jj][ii] = true;
                queue.push_back(((ii, jj), step + 1));
            }
        }
    }
    panic!("Robot cannot reach shelter")
}

fn bfs_dist(graph: &[Vec<Vec<(i64, i64)>>], (is, js): (usize, usize)) -> Vec<Vec<usize>> {
    let nx = graph[0].len();
    let ny = graph.len();
    let mut dist = vec![vec![usize::MAX; nx]; ny]; // usize::MAX = not reached
    let mut queue = VecDeque::new();
    dist[js][is] = 0;
    queue.push_back((is, js));
    while let Some((i, j)) = queue.pop_front() {
        for (di, dj) in &graph[j][i] {
            let (ii, jj) = ((i as i64 + di) as usize, (j as i64 + dj) as usize);
            if dist[jj][ii] == usize::MAX {
                dist[jj][ii] = dist[j][i] + 1;
                queue.push_back((ii, jj));
            }
        }
    }
    dist
}

fn get(
    region: &[Vec<char>],
) -> (
    Vec<(usize, usize)>,
    Vec<(usize, usize)>,
    Vec<Vec<Vec<(i64, i64)>>>,
) {
    let nx = region[0].len();
    let ny = region.len();
    let subregions = split_region(region);
    let find = |c: char, left: usize, right: usize| {
        let mut found = (0, 0);
        for j in 1..ny - 1 {
            for i in left..=right {
                if region[j][i] == c {
                    found = (i, j)
                }
            }
        }
        found
    };
    let robots: Vec<(usize, usize)> = subregions
        .iter()
        .map(|&(left, right)| find('@', left, right))
        .collect();

    let shelters: Vec<(usize, usize)> = subregions
        .iter()
        .map(|&(left, right)| find('S', left, right))
        .collect();

    let mut graph: Vec<Vec<Vec<(i64, i64)>>> = vec![vec![Vec::new(); nx]; ny];
    for j in 1..ny - 1 {
        for i in 1..nx - 1 {
            graph[j][i] = vec![(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .filter(|(di, dj)| {
                    region[(j as i64 + dj) as usize][(i as i64 + di) as usize] != '#'
                })
                .collect();
        }
    }
    (robots, shelters, graph)
}

fn part2(region: &[Vec<char>]) -> usize {
    let (robots, shelters, graph) = get(region);
    let dist: Vec<Vec<Vec<usize>>> = shelters.iter().map(|&s| bfs_dist(&graph, s)).collect();
    let result = astar(
        &robots,
        // successors: walkable neighbors, each costing 1
        |locations: &Vec<(usize, usize)>| {
            {
                [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().map(|d| {
                    let next = locations
                        .iter()
                        .map(|&(i, j)| {
                            if graph[j][i].contains(&d) {
                                ((i as i64 + d.0) as usize, (j as i64 + d.1) as usize)
                            } else {
                                (i, j)
                            }
                        })
                        .collect();
                    (next, 1)
                })
            }
            .collect::<Vec<_>>()
        },
        // heuristic
        |locations: &Vec<(usize, usize)>| {
            locations
                .iter()
                .enumerate()
                .map(|(r, &(i, j))| dist[r][j][i])
                .max()
                .unwrap()
        },
        // success: reached the goal
        |p: &Vec<(usize, usize)>| *p == shelters,
    );
    result.unwrap().1
}

fn part1(region: &[Vec<char>]) -> usize {
    let (robots, shelters, graph) = get(region);
    robots
        .iter()
        .zip(shelters)
        .map(|(&r, s)| bfs(&graph, r, s))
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
    println!("{}", regions.iter().map(|r| part1(r)).product::<usize>());
    println!("{}", regions.iter().map(|r| part2(r)).product::<usize>());
}

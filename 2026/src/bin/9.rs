use core::panic;
use itertools::Itertools;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::println;

fn trace2openings(trace: &char) -> Option<((i64, i64), (i64, i64))> {
    match trace {
        '|' => Some(((0, -1), (0, 1))),
        '-' => Some(((-1, 0), (1, 0))),
        '7' => Some(((-1, 0), (0, 1))),
        'J' => Some(((-1, 0), (0, -1))),
        'L' => Some(((0, -1), (1, 0))),
        'F' => Some(((0, 1), (1, 0))),
        _ => None,
    }
}

fn openings2trace(openings: ((i64, i64), (i64, i64))) -> char {
    match openings {
        ((0, -1), (0, 1)) => '|',
        ((-1, 0), (1, 0)) => '-',
        ((-1, 0), (0, 1)) => '7',
        ((-1, 0), (0, -1)) => 'J',
        ((0, -1), (1, 0)) => 'L',
        ((0, 1), (1, 0)) => 'F',
        _ => panic!("Unknown openings {openings:?}"),
    }
}

fn trace_time(trace: &char) -> i64 {
    match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn force_fill(grid: &mut [Vec<char>]) -> Option<HashSet<(usize, usize)>> {
    let nx = grid[0].len();
    let ny = grid.len();
    let mut changed_cells = HashSet::new();
    let mut rescan = true;
    while rescan {
        rescan = false;
        for j in 0..ny {
            for i in 0..nx {
                if grid[j][i] == '.' {
                    let openings = find_openings(&grid, (i, j));
                    if openings.len() > 2 {
                        return None;
                    }
                    if openings.len() == 2 {
                        let o: ((i64, i64), (i64, i64)) =
                            openings.into_iter().sorted().collect_tuple().unwrap();
                        grid[j][i] = openings2trace(o);
                        changed_cells.insert((i, j));
                        rescan = true;
                        continue;
                    }
                    let closings = find_closings(&grid, (i, j));
                    if closings.len() > 2 {
                        return None;
                    }
                    if closings.len() == 2 {
                        let o: ((i64, i64), (i64, i64)) = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                            .into_iter()
                            .filter(|d| !closings.contains(d))
                            .sorted()
                            .collect_tuple()
                            .unwrap();
                        grid[j][i] = openings2trace(o);
                        changed_cells.insert((i, j));
                        rescan = true;
                    }
                }
            }
        }
    }
    Some(changed_cells)
}

fn calculate_time(grid: &[Vec<char>]) -> i64 {
    let nx = grid[0].len();
    let ny = grid.len();
    let mut result = 0;
    for j in 0..ny {
        for i in 0..nx {
            let position_factor = (1 + j + i * 1000) as i64;
            result += trace_time(&grid[j][i]) * position_factor;
        }
    }
    result
}

fn in_domain(grid: &[Vec<char>], i: i64, j: i64) -> bool {
    let nx = grid[0].len() as i64;
    let ny = grid.len() as i64;
    i >= 0 && i < nx && j >= 0 && j < ny
}

fn find_openings(grid: &[Vec<char>], (i, j): (usize, usize)) -> Vec<(i64, i64)> {
    let mut openings = Vec::new();
    for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        if in_domain(grid, i as i64 + di, j as i64 + dj) {
            let trace = grid[(j as i64 + dj) as usize][(i as i64 + di) as usize];
            let Some((o1, o2)) = trace2openings(&trace) else {
                continue;
            };
            if (-di, -dj) == o1 || (-di, -dj) == o2 {
                openings.push((di, dj));
            }
        }
    }
    openings
}

fn find_closings(grid: &[Vec<char>], (i, j): (usize, usize)) -> Vec<(i64, i64)> {
    let mut closings = Vec::new();
    for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        if in_domain(grid, i as i64 + di, j as i64 + dj) {
            let trace = grid[(j as i64 + dj) as usize][(i as i64 + di) as usize];
            if trace == '.' {
                continue;
            }
            if trace == '#' {
                closings.push((di, dj));
                continue;
            }
            let Some((o1, o2)) = trace2openings(&trace) else {
                panic!("Unexpected trace {trace}");
            };
            if (-di, -dj) != o1 && (-di, -dj) != o2 {
                closings.push((di, dj));
            }
        } else {
            closings.push((di, dj));
        }
    }
    closings
}

fn find_possible_traces(grid: &[Vec<char>], (i, j): (usize, usize)) -> Vec<char> {
    let required = find_openings(grid, (i, j));
    let closings = find_closings(grid, (i, j));
    let possible_openings: Vec<(i64, i64)> = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .into_iter()
        .filter(|&o| !closings.contains(&o))
        .collect();
    let possible_traces: Vec<char> = possible_openings
        .into_iter()
        .sorted()
        .combinations(2)
        .filter(|os| required.iter().all(|r| os.contains(r)))
        .map(|os| openings2trace(os.into_iter().collect_tuple().unwrap()))
        .collect();
    possible_traces
}

fn find_loop(grid: &[Vec<char>], (i0, j0): (usize, usize)) -> Option<usize> {
    let start = (i0, j0);
    let (mut i, mut j) = (i0, j0);
    let (mut di, mut dj) = (0, 0);
    let mut step = 0;
    while let Some(((di1, dj1), (di2, dj2))) = trace2openings(&grid[j][i]) {
        if (di, dj) == (0, 0) {
            (di, dj) = (di1, dj1);
        } else {
            (di, dj) = if (di, dj) == (-di1, -dj1) {
                (di2, dj2)
            } else {
                (di1, dj1)
            };
        }
        (i, j) = ((i as i64 + di) as usize, (j as i64 + dj) as usize);
        step = step + 1;
        if (i, j) == start {
            return Some(step);
        }
    }
    None
}

fn find_candidates(grid: &[Vec<char>]) -> Option<((usize, usize), Vec<char>)> {
    if grid.iter().flatten().filter(|&&c| c == '.').count() == 0 {
        return None;
    }
    let mut n_trace = usize::MAX;
    let (mut i0, mut j0) = (0, 0);
    let mut traces: Vec<char> = Vec::new();
    let nx = grid[0].len();
    let ny = grid.len();
    for j in 0..ny {
        for i in 0..nx {
            if grid[j][i] != '.' {
                continue;
            }
            let possible_traces = find_possible_traces(grid, (i, j));
            if possible_traces.len() < n_trace {
                n_trace = possible_traces.len();
                (i0, j0) = (i, j);
                traces = possible_traces;
            }
        }
    }
    Some(((i0, j0), traces))
}

fn solve(grid: &mut [Vec<char>], total: usize) -> Option<i64> {
    if let Some(changed_cells) = force_fill(grid) {
        for (i, j) in changed_cells {
            if let Some(loop_len) = find_loop(grid, (i, j)) {
                if loop_len == total {
                    return Some(calculate_time(grid));
                } else {
                    return None;
                }
            }
        }
    } else {
        return None;
    }

    if let Some(((i, j), traces)) = find_candidates(grid) {
        let grid_old = grid.to_vec();
        for trace in traces {
            grid[j][i] = trace;
            if let Some(t) = solve(grid, total) {
                return Some(t);
            }
            grid.clone_from_slice(&grid_old);
        }
    }
    None
}
fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();
    let mut grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();

    force_fill(&mut grid);
    println!("{}", calculate_time(&grid));

    let total = grid.iter().flatten().filter(|&&c| c != '#').count();
    if let Some(t) = solve(&mut grid, total) {
        println!("{t}");
    }
}

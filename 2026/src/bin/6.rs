use itertools::{Itertools, all};
use pathfinding::prelude::bfs;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::{env, println};
use z3::Solver;
use z3::ast::Int;

fn is_square(p0: (i64, i64), p1: (i64, i64), p2: (i64, i64), p3: (i64, i64), side: i64) -> bool {
    let (x0, y0) = p0;
    let (x1, y1) = p1;
    let (x2, y2) = p2;
    let (x3, y3) = p3;
    let xs = HashSet::from([x0, x1, x2, x3]);
    let ys = HashSet::from([y0, y1, y2, y3]);
    if xs.len() == 2 && ys.len() == 2 {
        return (xs.iter().max().unwrap() - xs.iter().min().unwrap() + 1 == side)
            && (ys.iter().max().unwrap() - ys.iter().min().unwrap() + 1 == side);
    }
    false
}

fn abs(e: Int) -> Int {
    e.lt(0).ite(&-&e, &e)
}

fn find_candidates(
    origin: &str,
    graph: &HashMap<&str, Vec<&str>>,
    refs: &Vec<(&str, (i64, i64))>,
) -> Vec<(i64, i64)> {
    let x = Int::new_const("x");
    let y = Int::new_const("y");
    let solver = Solver::new();
    for (node, (x0, y0)) in refs {
        let dist = bfs(
            &origin,
            |n| graph.get(n).cloned().unwrap_or_default(),
            |n| *n == *node,
        )
        .unwrap()
        .len() as i64
            - 1;
        solver.assert((abs(&x - *x0) + abs(&y - *y0)).eq(dist));
    }
    solver
        .into_solutions([x, y], true)
        .map(|[x, y]| (x.as_i64().unwrap(), y.as_i64().unwrap()))
        .collect()
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let lines: Vec<&str> = file.lines().filter(|&l| !l.is_empty()).collect();
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in lines {
        let pair: Vec<&str> = line.split("-").collect();
        let node = pair[0];
        let neighbours = pair[1].split(",");
        for neighbour in neighbours {
            graph.entry(node).or_default().push(neighbour);
            graph.entry(neighbour).or_default().push(node);
        }
    }

    let mut corners: Vec<&str> = Vec::new();
    let mut boundaries: HashSet<&str> = HashSet::new();
    let mut interiors: Vec<&str> = Vec::new();
    for (node, neighbours) in &graph {
        if neighbours.len() == 2 {
            corners.push(*node);
        }
        if neighbours.len() == 3 {
            boundaries.insert(node);
        }
        if neighbours.len() == 4 {
            interiors.push(*node);
        }
    }

    // Part 1
    let center = interiors
        .into_iter()
        .find(|&interior| {
            corners
                .iter()
                .map(|&corner| {
                    bfs(
                        &interior,
                        |n| graph.get(n).cloned().unwrap_or_default(),
                        |n| *n == corner,
                    )
                    .unwrap()
                    .len()
                })
                .all_equal()
        })
        .unwrap();
    println!("{center}");

    // Part 2
    let mut refs = vec![("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
    let corners_candidates: Vec<Vec<(i64, i64)>> = corners
        .iter()
        .map(|corner| find_candidates(corner, &graph, &refs))
        .collect();
    let valid_corners: Vec<Vec<(i64, i64)>> = corners_candidates
        .into_iter()
        .multi_cartesian_product()
        .filter(|c| is_square(c[0], c[1], c[2], c[3], graph.len().isqrt() as i64))
        .collect();
    assert!(valid_corners.len() == 1);
    for (node, coord) in corners.iter().zip(&valid_corners[0]) {
        refs.push((node, *coord));
    }
    let candidates = find_candidates("2026", &graph, &refs);
    println!("{candidates:?}");
}

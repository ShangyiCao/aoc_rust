use itertools::Itertools;
use std::env;
use std::format;
use std::fs;
use std::println;
use z3::ast::Real;
use z3::{SatResult, Solver};

fn find_solution(node: &str, solver: &Solver) {
    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();
            let x = Real::new_const(format!("{node}_x"));
            let y = Real::new_const(format!("{node}_y"));
            let (x_val, _) = model.eval(&x, true).unwrap().as_rational().unwrap();
            let (y_val, _) = model.eval(&y, true).unwrap().as_rational().unwrap();
            println!("{x_val},{y_val}");
        }
        SatResult::Unsat => println!("no solution"),
        SatResult::Unknown => println!("z3 gave up"),
    }
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();
    let solver = Solver::new();

    for line in lines {
        if line.contains(" is at ") {
            let (node, coord_str): (&str, &str) = line.split(" is at ").collect_tuple().unwrap();
            let (x0, y0): (i64, i64) = coord_str
                .split(",")
                .map(|s| s.parse::<i64>().unwrap())
                .collect_tuple()
                .unwrap();
            let x = Real::new_const(format!("{node}_x"));
            let y = Real::new_const(format!("{node}_y"));
            solver.assert(x.eq(Real::from_rational(x0, 1)));
            solver.assert(y.eq(Real::from_rational(y0, 1)));
        }
        if line.contains("from") {
            let (n1, _, coord_str, _, n2): (&str, &str, &str, &str, &str) =
                line.split(" ").collect_tuple().unwrap();
            let (dx, dy): (i64, i64) = coord_str
                .split(",")
                .map(|s| s.parse::<i64>().unwrap())
                .collect_tuple()
                .unwrap();
            let x1 = Real::new_const(format!("{n1}_x"));
            let y1 = Real::new_const(format!("{n1}_y"));
            let x2 = Real::new_const(format! {"{n2}_x"});
            let y2 = Real::new_const(format! {"{n2}_y"});
            solver.assert((x1 - x2).eq(Real::from_rational(dx, 1)));
            solver.assert((y1 - y2).eq(Real::from_rational(dy, 1)));
        }
        if line.contains(" is between ") {
            let (n1, _, _, n2, _, n3) = line.split(" ").collect_tuple().unwrap();
            let x1 = Real::new_const(format!("{n1}_x"));
            let y1 = Real::new_const(format!("{n1}_y"));
            let x2 = Real::new_const(format! {"{n2}_x"});
            let y2 = Real::new_const(format! {"{n2}_y"});
            let x3 = Real::new_const(format! {"{n3}_x"});
            let y3 = Real::new_const(format! {"{n3}_y"});
            solver.assert((x1 * Real::from_rational(2, 1)).eq(x2 + x3));
            solver.assert((y1 * Real::from_rational(2, 1)).eq(y2 + y3));
        }
    }

    // Part 1
    find_solution("SHOVEL", &solver);

    // Part 2
    find_solution("X", &solver);
}

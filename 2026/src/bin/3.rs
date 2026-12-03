use std::env;
use std::fs;
use std::println;

fn in_domain(i: i32, j: i32, nx: i32, ny: i32) -> bool {
    i >= 0 && i < nx && j >= 0 && j < ny
}

fn find_aligned_squares(grid: &[Vec<char>]) -> i64 {
    let nx = grid[0].len();
    let ny = grid.len();
    let mut result: i64 = 0;
    for j in 0..ny {
        for i in 0..nx {
            if grid[j][i] == '#' {
                for k in i + 1..nx {
                    if grid[j][k] == '#' {
                        let l = j + (k - i);
                        if l < ny {
                            if grid[l][i] == '#' && grid[l][k] == '#' {
                                result += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    result
}

fn find_rotated_squares(grid: &[Vec<char>]) -> i64 {
    let nx = grid[0].len();
    let ny = grid.len();
    let mut result: i64 = 0;
    for id0 in 0..nx * ny {
        let j0 = id0 / nx;
        let i0 = id0 % nx;
        if grid[j0][i0] == '#' {
            for id1 in id0 + 1..nx * ny {
                let j1 = id1 / nx;
                let i1 = id1 % nx;
                if grid[j1][i1] == '#' {
                    let dy = j1 as i32 - j0 as i32;

                    // rotate to local coordinate
                    let I0 = i0 as i32 - dy;
                    let J0 = j0 as i32;
                    let I1 = i1 as i32;
                    let J1 = j1 as i32 - dy;

                    // compute square side length
                    let D = I1 - I0;

                    // compute coordinate in local frame
                    let I2 = I0;
                    let J2 = J0 + D;
                    let I3 = I1;
                    let J3 = J1 + D;

                    // rotate back to global coordinate
                    let i2 = I2;
                    let j2 = J2 - dy;
                    let i3 = I3 - dy;
                    let j3 = J3;

                    if in_domain(i2, j2, nx as i32, ny as i32)
                        && in_domain(i3, j3, nx as i32, ny as i32)
                    {
                        if grid[j2 as usize][i2 as usize] == '#'
                            && grid[j3 as usize][i3 as usize] == '#'
                        {
                            result += 1;
                        }
                    }
                }
            }
        }
    }
    result / 2
}

fn main() {
    let file_name = env::args().nth(1).expect("Input file not provided");
    let file = fs::read_to_string(file_name).expect("Failed to read input file");
    let lines: Vec<&str> = file.lines().filter(|l| !l.is_empty()).collect();
    let grid: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();

    println!("{}", find_aligned_squares(&grid));
    println!("{}", find_rotated_squares(&grid));
}

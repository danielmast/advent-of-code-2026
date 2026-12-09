use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let path = "input/day03.txt";

    let mut map: Vec<Vec<char>> = Vec::new();

    if let Ok(lines) = read_lines(path) {
        for line in lines.map_while(Result::ok) {
            map.push(line.chars().collect());
        }
    }

    let answer_part1 = get_squares(&map);
    let answer_part2 = get_diag_squares(&map);

    println!("Answer part 1: {}", answer_part1);
    println!("Answer part 2: {}", answer_part2);
}

fn get_squares(map: &[Vec<char>]) -> i32 {
    let dim = map.len();
    let mut squares = 0;

    for y in 0..dim {
        for x1 in 0..dim - 1 {
            for x2 in x1 + 1..dim {
                if map[y][x1] == '#' && map[y][x2] == '#' {
                    let square_width = x2 - x1;
                    let y2 = y + square_width;
                    if y2 < dim && map[y2][x1] == '#' && map[y2][x2] == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

fn get_diag_squares(map: &[Vec<char>]) -> i32 {
    let dim = map.len();
    let mut squares = 0;

    for y1 in 0..dim {
        for x1 in 0..dim - 1 {
            for y2 in y1..dim {
                for x2 in x1 + 1..dim {
                    if map[y1][x1] == '#' && map[y2][x2] == '#' {
                        let square_width_x = x2 as i32 - x1 as i32; // 3
                        let square_width_y = y2 as i32 - y1 as i32; // 1

                        let y3 = y2 as i32 + square_width_x;
                        let x3 = x2 as i32 - square_width_y;

                        let y4 = y1 as i32 + square_width_x;
                        let x4 = x1 as i32 - square_width_y;

                        if !in_bounds(&[y3, x3, y4, x4], dim) {
                            continue;
                        }

                        if map[y3 as usize][x3 as usize] == '#'
                            && map[y4 as usize][x4 as usize] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

fn in_bounds(points: &[i32], dim: usize) -> bool {
    for p in points {
        if *p < 0 || *p >= dim as i32 {
            return false;
        }
    }
    true
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

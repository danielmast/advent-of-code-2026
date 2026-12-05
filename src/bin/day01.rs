use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let path = "input/day01.txt";

    let mut counts = HashMap::new();

    if let Ok(lines) = read_lines(path) {
        for line in lines.map_while(Result::ok) {
            let id: i32 = line.parse().unwrap();
            let count = counts.entry(id).or_insert(0);
            *count += 1;
        }
    }

    let mut v: Vec<(&i32, &i32)> = counts.iter().collect();
    v.sort_by(|a, b| a.1.cmp(b.1));

    let answer_part1 = v[v.len() - 1].0 * v[v.len() - 2].0 * v[v.len() - 3].0;
    let answer_part2 = v[0].0 * v[1].0 * v[2].0;

    println!("Answer part 1: {}", answer_part1);
    println!("Answer part 2: {}", answer_part2);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

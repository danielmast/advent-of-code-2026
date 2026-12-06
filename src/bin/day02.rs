use std::fs;

fn main() {
    let path = "input/day02.txt";

    let program = fs::read_to_string(path).expect("failed to read file");

    let answer_part1 = get_distance(&program);

    let rewritten = rewrite(&program);
    let answer_part2 = get_distance(&rewritten);

    println!("Answer part 1: {}", answer_part1);
    println!("Answer part 2: {}", answer_part2);
}

fn get_distance(program: &String) -> i32 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current = 0;
    let mut total_distance = 0;

    for (_, next_destination) in program.trim_end().chars().enumerate() {
        let ndi: i32 = waypoints
            .iter()
            .position(|&x| x == next_destination)
            .unwrap() as i32;

        let distance = if ndi > current {
            ndi - current
        } else {
            ndi - current + waypoints.len() as i32
        };
        total_distance += distance;
        current = ndi;
    }

    return total_distance;
}

fn rewrite(program: &String) -> String {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut rewritten = String::new();

    for current in [0, 5, 4, 3, 2, 1] {
        let n = program.chars().filter(|&c| c == waypoints[current]).count();
        let repeated: String = std::iter::repeat(waypoints[current]).take(n).collect();
        rewritten.push_str(&repeated);
    }

    return rewritten;
}

/*
The robot starts at a red waypoint.
The waypoints appear in a repeating pattern of six colors: 
    red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
*/

use std::fs;

fn read_input_file(path: &str) -> Vec<i32> {
    let contents = fs::read_to_string(path).expect("Could not read file");
    let lines: Vec<i32> = contents.lines()
        .map(|line| line.trim().parse().expect("Not a number!"))
        .collect();

    lines
}


fn main() {
    let input = read_input_file("input.txt");
}
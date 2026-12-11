use std::fs;
use std::collections::HashMap;

fn read_input_file(path: &str) -> Vec<i32> {
    let contents = fs::read_to_string(path).expect("Could not read file");
    let lines: Vec<i32> = contents.lines()
        .map(|line| line.trim().parse().expect("Not a number!"))
        .collect();

    lines
}

fn count_occurrences(input: &[i32]) -> HashMap<i32, i32> {
    let mut counts = HashMap::new();
    for &n in input {
        *counts.entry(n).or_insert(0) += 1
    }

    counts
}

fn sort_entries(counts: &HashMap<i32, i32>) -> Vec<(i32, i32)> {
    let mut sorted_entries: Vec<(i32, i32)> = counts
        .iter()
        .map(|(&k, &v)| (k, v))
        .collect();
    sorted_entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    sorted_entries
}

fn task_1(sorted_entries: &Vec<(i32, i32)>) -> i32 {
    let product: i32 = sorted_entries
        .iter()
        .take(3)
        .map(|&(key, _)| key)
        .product();

    product
}

fn task_2(sorted_entries: &Vec<(i32, i32)>) -> i32 {
    let product: i32 = sorted_entries
        .iter()
        .rev()
        .take(3)
        .map(|&(key, _)| key)
        .product();

    product
    
}

fn main() {
    let input = read_input_file("input.txt");
    let counts = count_occurrences(&input);
    let sorted_entries = sort_entries(&counts);

    let answer_1 = task_1(&sorted_entries);
    println!("{}", answer_1);

    let answer_2 = task_2(&sorted_entries);
    println!("{}", answer_2);
}

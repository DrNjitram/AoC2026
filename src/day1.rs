use std::collections::HashMap;

fn count_occurences(v: &[i64], reverse: bool) -> Vec<(i64, usize)> {
    let mut counts= HashMap::new();
    for &x in v {
        *counts.entry(x).or_insert(0) += 1;
    }
    let mut result: Vec<(i64, usize)> = counts.into_iter().collect();
    if reverse {result.sort_unstable_by(|a, b| a.1.cmp(&b.1));}
    else { result.sort_unstable_by(|a, b| b.1.cmp(&a.1)); }

    result
}


#[aoc(day1, part1)]
fn part1(input: &str) -> i64 {
    let vals: Vec<i64> = input.lines().map(|x| x.parse().unwrap()).collect();
    let mut occurences: Vec<(i64, usize)> = count_occurences(&vals, false);
    occurences.truncate(3);
    occurences.iter().map(|x| x.0).fold(1, |acc, x| acc * x)
}

#[aoc(day1, part2)]
fn part2(input: &str) -> i64 {
    let vals: Vec<i64> = input.lines().map(|x| x.parse().unwrap()).collect();
    let mut occurences: Vec<(i64, usize)> = count_occurences(&vals, true);
    occurences.truncate(3);
    occurences.iter().map(|x| x.0).fold(1, |acc, x| acc * x)
}
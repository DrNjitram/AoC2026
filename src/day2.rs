fn get_distance(input: &str) -> i64 {
    let cycle = 6;

    let line_int: Vec<i64> = ("r".to_owned()+input).chars().map(|c|
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }).collect();

    line_int.windows(2).map(|v| (v[1] - v[0] - 1).rem_euclid(cycle) + 1 ).sum()
}

#[aoc(day2, part1)]
fn part1(input: &str) -> i64 {
    get_distance(input)
}

#[aoc(day2, part2)]
fn part2(input: &str) -> i64 {
    let r = input.chars().filter(|&c| c == 'r').count();
    let o = input.chars().filter(|&c| c == 'o').count();
    let y = input.chars().filter(|&c| c == 'y').count();
    let g = input.chars().filter(|&c| c == 'g').count();
    let b = input.chars().filter(|&c| c == 'b').count();
    let v = input.chars().filter(|&c| c == 'v').count();
    let alt_string = "r".repeat(r) + &"v".repeat(v) + &"b".repeat(b) + &"g".repeat(g) + &"y".repeat(y) + &"o".repeat(o);
    get_distance(&alt_string)
}

#[test]
fn part1_test_examples() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
}

#[test]
fn part2_test_examples() {
    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
}

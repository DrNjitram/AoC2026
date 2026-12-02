fn get_distance(input: &str) -> i64 {
    let cycle = 6;
    let line_int: Vec<i64> = input.chars().map(|c|
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }).collect();


    let mut pos = 0;
    let mut dist = 0;
    for (i, val) in line_int.iter().enumerate() {
        if (i > 0) && (line_int[i] == line_int[i - 1]){
            dist += cycle;

        } else {
            if pos < *val {
                dist += *val - pos;
            } else {
                dist += cycle - pos + *val;
            }
            pos = *val;
        }
    }
    dist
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


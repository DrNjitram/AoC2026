fn get_instructions(barcode: &str) -> u64 {
    println!("barcode: {}", barcode);
    for instruction_length in 1..= barcode.len() {
        let padded_len = barcode.len().div_ceil(instruction_length) * instruction_length;
        let padded_barcode = barcode.to_owned() + (&"?".repeat(padded_len - barcode.len()));
        let chars = padded_barcode.as_bytes().chunks(instruction_length).collect::<Vec<_>>();
        let mut succes = true;
        for i in 0..instruction_length {
            let non_q_chars = chars.iter().map(|chunk| chunk[i]).filter(|&b| b != "?".as_bytes()[0]).collect::<Vec<_>>();
            if non_q_chars.len() < 2 || non_q_chars.windows(2).all(|w| w[0] == w[1]) {
                continue;
            }
            succes = false;
            break;
        }
        if succes {
            return instruction_length as u64;
        }
    }
    unreachable!()
}

#[aoc(day4, part1)]
fn part1(input: &str) -> u64 {
    input.lines().map(|line| get_instructions(line)).sum()
}

#[aoc(day4, part2)]
fn part2(input: &str) -> u64 {
    get_instructions(&input.lines().collect::<Vec<_>>().join(""))
}

#[test]
fn test_part1() {
    assert_eq!(part1("rgbrgbrgbr"), 3);
    assert_eq!(part1("?rv"), 2);
    assert_eq!(part1("o??v???y"), 5);
    assert_eq!(part1("??bg?v??"), 4);
    assert_eq!(part1("??b?????"), 1);
    assert_eq!(part1("???"), 1);
}

#[test]
fn test_part2() {
    assert_eq!(part1("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"), 16);

}








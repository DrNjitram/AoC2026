#[aoc(day3, part1)]
fn part1(input: &str) -> i64 {
    let mut squares = 0;
    let lines = input.lines().collect::<Vec<&str>>();
    let len = lines.len();
    // input.iter().flat_map(|line| {
    //     let pos: Vec<usize> = line.iter().enumerate().filter(|(_, c)| *c == '#').map(|(i, _)| i).collect();
    //     let gaps = pos.windows(2).map(|w| w[1] - w[0]).collect();
    // })
    
    for (j, line) in lines.iter().enumerate() {
        for (i1, c) in line.chars().enumerate() {
            if c == '#' {
                for (i2, c2) in line[i1+1..].chars().enumerate() {
                    if c2 == '#' && 1+j + i2 < len {
                        let matching_line: Vec<_> = lines[1 + j + i2].chars().collect();
                        if matching_line[i1] == '#' && matching_line[1 + i1 + i2] == '#' {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

#[aoc(day3, part2)]
fn part2(input: &str) -> i64 {
    let mut squares = 0;
    let lines = input.lines().collect::<Vec<&str>>();
    let len = lines.len();


    for (j, line) in lines.iter().enumerate() {
        for (i1, c) in line.chars().enumerate() {
            if c == '#' {
                for (j2, line2) in lines[j..].iter().enumerate() {
                    let matching_indices = line2.chars().skip(i1+1).enumerate().filter(|(i2, c2)| *c2 == '#' && 1 + j + j2 + i2 < len && len >= i1 + 1 && i1 >= j2).map(|(i2, _)| i2).collect::<Vec<usize>>();
                    for i2 in matching_indices {
                        let matching_line1 = lines[1 + j + i2];
                        let matching_line2= lines[1 + j + j2 + i2];
                        if matching_line1.chars().nth(i1 - j2) == Option::from('#') && matching_line2.chars().nth(1+i1+i2-j2) == Option::from('#') {
                            squares += 1;
                        }
                    }

                }
            }
        }
    }

    squares
}

#[test]
fn test_part1() {
    assert_eq!(part1("#...#
.....
.....
.....
#...#"), 1);
    assert_eq!(part1(".#..#
.....
.....
.#..#
....."), 1);

    assert_eq!(part1(".....
.....
.##..
.##..
....."), 1);
    assert_eq!(part1("#.###
.##.#
##.##
.#.#.
.##.#"), 1);
    assert_eq!(part1("#...#..
.......
..#...#
.......
#...#..
.......
..#...#"), 2);
    assert_eq!(part1("#.#.#
.....
#.#.#
.....
#.#.#"), 5);
    assert_eq!(part1("#####
#####
#####
#####
#####"), 30);
}

#[test]
fn test_part2() {
    assert_eq!(part2("..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."), 6);
    assert_eq!(part2(".#...
....#
.....
#....
...#."), 1);
    assert_eq!(part2("#...#
.....
.....
.....
#...#"), 1);
    assert_eq!(part2("..#..
.....
#...#
.....
..#.."), 1);
    assert_eq!(part2("....#..
.......
#......
.......
......#
.......
..#...."), 1);

    assert_eq!(part2("#######
#######
#######
#######
#######
#######
#######"), 196);
}
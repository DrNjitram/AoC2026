#[aoc(day3, part1)]
fn part1(input: &str) -> i64 {
    let grid: Vec<_> = input.lines().map(str::as_bytes).collect();
    let n = grid.len();

    let mut squares = 0;

    for y in 0..n {
        for x in 0..n {
            if grid[y][x] == b'#' {
                for d in 1..n - y.max(x) {
                    if grid[y][x + d] == b'#'
                        && grid[y + d][x] == b'#'
                        && grid[y + d][x + d] == b'#' {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

#[aoc(day3, part2)]
fn part2(input: &str) -> i64 {
    let grid: Vec<_> = input.lines().map(str::as_bytes).collect();
    let n = grid.len();

    let mut squares = 0;
    for y in 0..n {
        for x in 0..n {
            if grid[y][x] == b'#' {
                for a in 0..=x {
                    let b_max = (n-x).min(n.saturating_sub(y+a));
                    for b in 1..b_max {
                        if grid[y + a][x + b] == b'#'
                            && grid[y + b][x - a] == b'#'
                            && grid[y + a + b][x + b - a] == b'#' {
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
advent_of_code::solution!(3);

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    None
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_ONE_EXAMPLES: [(&str, u64); 10] = [
        (
            "#...#
.....
.....
.....
#...#
",
            1,
        ),
        (
            ".#..#
.....
.....
.#..#
.....
",
            1,
        ),
        (
            ".....
.....
.##..
.##..
.....
",
            1,
        ),
        (
            "#.###
.##.#
##.##
.#.#.
.##.#
",
            1,
        ),
        (
            "#..#
.##.
.##.
#..#
",
            2,
        ),
        (
            "#...#
.....
..#.#
.....
#.#.#
",
            2,
        ),
        (
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
            2,
        ),
        (
            ".##..
.##.#
.....
#.##.
..##.
",
            2,
        ),
        (
            "#.#.#
.....
#.#.#
.....
#.#.#
",
            5,
        ),
        (
            "#####
#####
#####
#####
#####
",
            30,
        ),
    ];

    fn test_part_one_ex(n: usize) {
        let (input, expected) = PART_ONE_EXAMPLES[n];
        let result = part_one(input);
        assert_eq!(result, Some(expected));
    }

    #[test]
    fn test_part_one_ex0() {
        test_part_one_ex(0);
    }
    #[test]
    fn test_part_one_ex1() {
        test_part_one_ex(1);
    }
    #[test]
    fn test_part_one_ex2() {
        test_part_one_ex(2);
    }
    #[test]
    fn test_part_one_ex3() {
        test_part_one_ex(3);
    }
    #[test]
    fn test_part_one_ex4() {
        test_part_one_ex(4);
    }

    #[test]
    fn test_part_one_ex5() {
        test_part_one_ex(5);
    }

    #[test]
    fn test_part_one_ex6() {
        test_part_one_ex(6);
    }

    #[test]
    fn test_part_one_ex7() {
        test_part_one_ex(7);
    }

    #[test]
    fn test_part_one_ex8() {
        test_part_one_ex(8);
    }

    #[test]
    fn test_part_one_ex9() {
        test_part_one_ex(9);
    }

    #[test]
    fn test_part_one_ex10() {
        test_part_one_ex(10);
    }

    // #[test]
    // fn test_part_two() {
    //     let result = part_two(&advent_of_code::template::read_file("examples", DAY));
    //     assert_eq!(result, None);
    // }
}

#![allow(clippy::missing_panics_doc)]
advent_of_code::solution!(3);

// use std::collections::{BTreeSet};

#[derive(Debug)]
enum Spot {
    Gnd,
    Tree,
}

impl Spot {
    pub fn is_tree(&self) -> bool {
        match self {
            Gnd => false,
            Tree => true,
        }
    }
}

use std::collections::HashSet;

use Spot::{Gnd, Tree};

impl TryFrom<char> for Spot {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Gnd),
            '#' => Ok(Tree),
            _ => Err(()),
        }
    }
}

// #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
// struct Coord(usize, usize);

#[must_use]
pub fn part_one_mk0(input: &str) -> Option<u64> {
    let len_row: usize = input.find('\n').expect("input should have a newline");
    let len_col: usize = input.len() / len_row - 1;
    let map: Vec<Vec<Spot>> = input
        .lines()
        .map(|l| {
            l.chars()
                .map(Spot::try_from)
                .map(|x| x.expect("chars should be Spots"))
                .collect()
        })
        .collect();
    // Unfortunately rolling this all up into a nice iterator expression is slower :(
    let mut num_squares: usize = 0;
    for (i, row) in map.iter().enumerate() {
        for (j, _) in row.iter().enumerate().filter(|(_, s)| s.is_tree()) {
            // ok so we have a tree
            // look for potential corners for a square
            // are we closer to the right edge or the bottom edge?
            let max_sq_len = std::cmp::min(len_row - j, len_col - i);
            num_squares += (1..max_sq_len)
                .filter(|sq_len| {
                    row[j + sq_len].is_tree()
                        && map[i + sq_len][j].is_tree()
                        && map[i + sq_len][j + sq_len].is_tree()
                })
                .count();
        }
    }
    num_squares.try_into().ok()
}

// I liked this one better conceptually but its actually sizably slower
#[must_use]
pub fn part_one_mki(input: &str) -> Option<u64> {
    let len_row: usize = input.find('\n').expect("input should have a newline");
    let len_col: usize = input.len() / len_row - 1;
    // println!("{input}");
    // println!("{len_row} x {len_col}");
    let tree_coords: HashSet<(usize, usize)> = input
        .lines()
        .enumerate()
        .flat_map(|(row, l)| l.chars().enumerate().map(move |(col, c)| (row, col, c)))
        .filter(|(_, _, s)| *s == '#')
        .map(|(row, col, _)| (row, col))
        .collect();
    /* What do I want to do
    For each Tree, find all the trees after it on the same row and check if there's a square there.
    */
    let num_squares: usize = tree_coords
        .iter()
        .map(|&(i, j)| {
            // Iterate through possible lengths of squares
            // Are we closer to the right edge or the bottom edge?
            let max_sq_len = std::cmp::min(len_row - j, len_col - i);
            (1..max_sq_len)
                .filter(|sq_len| {
                    tree_coords.contains(&(i + sq_len, j))
                        && tree_coords.contains(&(i, j + sq_len))
                        && tree_coords.contains(&(i + sq_len, j + sq_len))
                })
                .count()
        })
        .sum();
    num_squares.try_into().ok()
    // None
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    part_one_mk0(input)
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
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(270));
    }

    // #[test]
    // fn test_part_two() {
    //     let result = part_two(&advent_of_code::template::read_file("examples", DAY));
    //     assert_eq!(result, None);
    // }
}

advent_of_code::solution!(2);

#[derive(PartialEq, Eq, Clone, Copy, Debug, Hash)]
#[repr(u8)]
enum Color {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

use Color::{B, G, O, R, V, Y};

impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => R,
            'o' => O,
            'y' => Y,
            'g' => G,
            'b' => B,
            'v' => V,
            x => Err(x)?,
        })
    }
}

impl From<Color> for u8 {
    fn from(value: Color) -> Self {
        value as u8
    }
}

impl Color {
    const ALL: [Color; 6] = [R, O, Y, G, B, V];
    // const ALL_REV: [Color; 6] = [V, B, G, Y, O, R];
    fn steps_till(self, next: Self) -> u8 {
        let (n0, n1) = (self as u8, next as u8);
        match n0.cmp(&n1) {
            std::cmp::Ordering::Less => n1 - n0,
            _ => 6 - (n0 - n1), // std::cmp::Ordering::Equal => 6,
                                // std::cmp::Ordering::Greater => 6 - (n0 - n1),
        }
    }
}

fn parse_input(input: &str) -> impl Iterator<Item = Color> {
    input
        .trim_end()
        .chars()
        .map(Color::try_from)
        .map(|x| x.expect("Program char should be valid color"))
}

/// Solve part one.
///
/// # Panics
///
/// Panics if the input chars are not in {'r','o','y','g','b','v'},
/// or if (somehow) the cycle of ROYGBV eventually does not contain an instruction of the program.
#[allow(dead_code)]
fn part_one_naive(input: &str) -> Option<u64> {
    let program = parse_input(input);
    let mut waypoints = Color::ALL.into_iter().cycle();
    waypoints.next(); // Take a first step (because if we start with R we need to go to the next one)
    let dist: usize = program.fold(0, |n, c| {
        n + waypoints
            .position(|x| x == c)
            .expect("Next color should exist")
            + 1
    });
    dist.try_into().ok()
}

fn total_dist(program: impl Iterator<Item = Color>) -> usize {
    program
        .fold((0, R), |(n, curr), target| {
            (n + curr.steps_till(target) as usize, target)
        })
        .0
}

fn part_one_mkii(input: &str) -> Option<u64> {
    total_dist(parse_input(input)).try_into().ok()
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    part_one_mkii(input)
}

#[must_use]
pub fn part_two_mki(input: &str) -> Option<u64> {
    let program = parse_input(input);
    let mut freqs: [usize; 6] = [0; 6];
    for c in program {
        freqs[c as u8 as usize] += 1;
    }
    let new_program = [R, V, B, G, Y, O]
        .into_iter()
        .flat_map(|c| std::iter::repeat_n(c, freqs[c as u8 as usize]));
    (total_dist(new_program)).try_into().ok()
}

// Actually seems to be about the same speed as mki, but feels cleverer
#[must_use]
pub fn part_two_mkii(input: &str) -> Option<u64> {
    let program = parse_input(input);
    let mut freqs: [usize; 6] = [0; 6];
    for c in program {
        freqs[c as u8 as usize] += 1;
    }
    let total_dist: usize = [R, V, B, G, Y, O]
        .into_iter()
        .map(|c| (c, freqs[c as u8 as usize]))
        .filter(|&(_, n)| n != 0)
        .fold((0, R), |(n, curr), (c, freq_c)| {
            (n + curr.steps_till(c) as usize + 6 * (freq_c - 1), c)
        })
        .0;
    total_dist.try_into().ok()
}

// Again not that much faster (we're bottlenecked by frequency counting), but feels even more clever :)
#[must_use]
pub fn part_two_mkiii(input: &str) -> Option<u64> {
    let program = parse_input(input);
    let mut freqs: [usize; 6] = [0; 6];
    let mut len_program: usize = 0;
    for c in program {
        freqs[c as u8 as usize] += 1;
        len_program += 1;
    }
    let last: Color = [R, V, B, G, Y, O]
        .into_iter()
        .rfind(|&n| freqs[n as u8 as usize] != 0)?;
    let total_dist: usize = 6 * len_program - (6 - (last as u8) as usize);
    total_dist.try_into().ok()
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    part_two_mkiii(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_obbvb() {
        let result = part_one("obbvb");
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_roygbv() {
        let result = part_one("roygbv");
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_vbgyor() {
        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_vvvvvv() {
        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(3692));
    }

    #[test]
    fn test_part_two_rybryb() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_vrvbvg() {
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_groovyyoyo() {
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_roygbvroygbvroygbv() {
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(6079));
    }
}

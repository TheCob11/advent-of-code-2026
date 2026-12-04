advent_of_code::solution!(2);

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
#[repr(u8)]
enum Color {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

use Color::{R, O, Y, G, B, V};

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
    // WIP
    fn steps_till(self, next: Self) -> u8 {
        let (n0, n1) = (self as u8, next as u8);
        // n1.checked_sub(n0).unwrap_or(default)
        match n0.cmp(&n1) {
            std::cmp::Ordering::Less => n1 - n0,
            std::cmp::Ordering::Equal => 6,
            std::cmp::Ordering::Greater => unimplemented!(),
        }
    }
}

/// Solve part one.
///
/// # Panics
///
/// Panics if the input chars are not in {'r','o','y','g','b','v'},
/// or if (somehow) the cycle of ROYGBV eventually does not contain an instruction of the program.
#[allow(dead_code)]
fn part_one_naive(input: &str) -> Option<u64> {
    let program = input.trim_end()
        .chars()
        .map(Color::try_from)
        .map(|x| x.expect("Program char should be valid color"));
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

// WIP
fn part_one_mkii(input: &str) -> Option<u64> {
    let program = input.trim_end()
        .chars()
        .map(Color::try_from)
        .map(|x| x.expect("Program char should be valid color"));
    let dist: usize = program.fold((0, O), |(n, curr), target| {
        (n + curr.steps_till(target) as usize + 1, target)
    }).0;
    dist.try_into().ok()
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    part_one_naive(input)
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    None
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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

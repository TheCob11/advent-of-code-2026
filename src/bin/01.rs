use std::collections::{BinaryHeap, HashMap};

advent_of_code::solution!(1);

// todo make this more functional :3
// also todo make this smarter since my smarter solution wasn't working earlier lol
fn get_freq_vec_sorted(input: &str) -> Vec<(u32, usize)> {
    // Parse the input
    let ids = input
        .lines()
        .map(str::parse::<u32>)
        .map(|x| x.expect("All lines should be integers"));
    let mut freqs: HashMap<u32, usize> = HashMap::new();
    // Top values (id, count)
    // let mut tops: [Option<(u32, usize)>; 3] = [None; _];
    // let (mut id_1st, mut id_2nd, mut id_3rd) = (None, None, None);
    for id in ids {
        let freq = freqs.entry(id).or_insert(0);
        *freq += 1;
        // if id_1st.is_none_or(|x| freqs[x] < *freq) {
        //     id_1st.insert(&id);
        // } else if id_2nd.is_none_or(|x| freqs[x] < *freq) {
        //     id_2nd.insert(&id);
        // } else if id_3rd.is_none_or(|x| freqs[x] < *freq) {
        //     id_3rd.insert(&id);
        // }  
        // for top in tops.iter_mut() {
        //     if top.is_none_or(|(_, top_freq)| top_freq <= *freq) {
        //         _ = top.insert((id, *freq));
        //         break;
        //     }
        // }
    }
    
    // println!("{:?}", freqs);
    // println!("{:?}", tops);
    let mut freqs_vec = freqs.into_iter().collect::<Vec<(u32, usize)>>();
    freqs_vec.sort_by_key(|(_, freq)| *freq);
    freqs_vec
}

pub fn part_one(input: &str) -> Option<u64> {
    let freqs = get_freq_vec_sorted(input);
    let num_ids = freqs.len();
    return Some((freqs[num_ids - 1].0 * freqs[num_ids - 2].0 * freqs[num_ids - 3].0) as u64);
}

// #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
// struct IdFreq {
//     freq: usize,
//     id: u32,
// }

// pub fn part_one(input: &str) -> Option<u64> {
//     // Parse the input
//     let ids = input
//         .lines()
//         .map(str::parse::<u32>)
//         .map(|x| x.expect("All lines should be integers"));
//     let mut freqs: BinaryHeap<IdFreq> = BinaryHeap::new();
//     for id in ids {
        
//     };
//     return None
// }

pub fn part_two(input: &str) -> Option<u64> {
    let freqs = get_freq_vec_sorted(input);
    return Some((freqs[0].0 * freqs[1].0 * freqs[2].0) as u64);
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_one_answer_one() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_matches!(result, Some(x) if x < 748613312);
    }

    #[test]
    fn test_part_one_answer_two() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_matches!(result, Some(x) if x < 669464768);
    }

    #[test]
    fn test_part_one_answer_three() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_matches!(result, Some(x) if x != 175572696);
    }

    #[test]
    fn test_part_one_answer_four() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(329571312));
    }


    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

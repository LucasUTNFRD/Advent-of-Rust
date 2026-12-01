// Day 01

use std::{cmp::Reverse, collections::BinaryHeap};

type Input = Vec<u16>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

const K: usize = 3;
pub fn part_1(input: &Input) -> usize {
    let mut three_digit_freq_map = [0usize; 1000];
    input
        .iter()
        .for_each(|&id| three_digit_freq_map[id as usize] += 1);

    let mut min_heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::with_capacity(K + 1);

    for (id, &count) in three_digit_freq_map.iter().enumerate() {
        min_heap.push(Reverse((count, id)));
        if min_heap.len() > K {
            min_heap.pop();
        }
    }

    min_heap.iter().map(|Reverse((_, id))| id).product()
}

pub fn part_2(input: &Input) -> usize {
    let mut three_digit_freq_map = [0usize; 1000];
    input
        .iter()
        .for_each(|&id| three_digit_freq_map[id as usize] += 1);

    let mut min_heap: BinaryHeap<(usize, usize)> = BinaryHeap::with_capacity(K + 1);

    for (id, &count) in three_digit_freq_map
        .iter()
        .enumerate()
        .filter(|(_id, count)| **count > 0)
    {
        min_heap.push((count, id));
        if min_heap.len() > K {
            min_heap.pop();
        }
    }

    min_heap.iter().map(|(_, id)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_1() {
        let input = parse(EXAMPLE);
        assert_eq!(part_1(&input), 186276);
    }

    #[test]
    fn test_part_2() {
        let input = parse(EXAMPLE);
        assert_eq!(part_2(&input), 0);
    }
}

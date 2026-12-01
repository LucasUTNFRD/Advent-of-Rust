// Day 01

use itertools::Itertools;

type Input = Vec<u16>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

const K: usize = 3;
const ID_COUNT: usize = 1000;

fn frequencies(input: &Input) -> impl Iterator<Item = (usize, usize)> {
    let mut counts = [0; ID_COUNT];

    input.iter().for_each(|id| counts[*id as usize] += 1);
    counts
        .into_iter()
        .enumerate()
        .skip(100) // nums go from 100..=999
        .map(|(id, count)| (count, id))
}

pub fn part_1(input: &Input) -> usize {
    frequencies(input).k_largest(K).map(|(_, id)| id).product()
}

pub fn part_2(input: &Input) -> usize {
    frequencies(input)
        .filter(|&(count, _)| count > 0)
        .k_smallest(K)
        .map(|(_, id)| id)
        .product()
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

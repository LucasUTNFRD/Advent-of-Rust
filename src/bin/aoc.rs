use std::{fs::read_to_string, time::Instant};

use aoc_rs::{year2024, year2026};

fn main() {
    let data = read_to_string("inputs/year2026/day01.txt").unwrap();

    let data = year2026::day01::parse(&data);

    let start = Instant::now();
    let solution_part_1 = year2026::day01::part_1(&data);
    let duration = start.elapsed();

    println!(
        "Day 2 - Part 1 solution {}    - elapsed {:#?}",
        solution_part_1, duration
    );

    let start = Instant::now();
    let solution_part_1 = year2026::day01::part_2(&data);
    let duration = start.elapsed();

    println!(
        "Day 2 - Part 1 solution {}    - elapsed {:#?}",
        solution_part_1, duration
    );
}

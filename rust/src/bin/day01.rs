use std::{
    collections::HashMap,
    io::{self, Read},
};

use aoc2026::bench;

fn part1(input: &str) -> u64 {
    run(input, false)
}

fn part2(input: &str) -> u64 {
    run(input, true)
}

fn run(input: &str, desc: bool) -> u64 {
    let mut map: HashMap<u64, u32> = HashMap::new();

    for value in input.lines().map(|line| line.parse().unwrap()) {
        *map.entry(value).or_default() += 1;
    }

    let mut entries: Vec<_> = map.into_iter().collect();

    if desc {
        entries.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    } else {
        entries.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    }

    entries.into_iter().take(3).map(|(k, _)| k).product()
}

fn main() {
    let mut data = String::new();

    io::stdin().read_to_string(&mut data).unwrap();

    let input = data.trim_end();

    match std::env::args().nth(1).as_deref() {
        Some("1") => println!("{}", part1(input)),
        Some("2") => println!("{}", part2(input)),

        Some("bench") => {
            bench(1, input, part1);
            bench(2, input, part2);
        }

        _ => {
            eprintln!("usage: solve 1|2|bench < input.txt");
            std::process::exit(2);
        }
    }
}

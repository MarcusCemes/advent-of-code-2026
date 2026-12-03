use std::io::{self, Read};

use aoc2026::bench;

fn part1(_input: &str) -> u64 {
    0
}

fn part2(_input: &str) -> u64 {
    0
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

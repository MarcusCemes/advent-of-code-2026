use std::io::{self, Read};

use aoc2026::bench;

fn part1(input: &str) -> u64 {
    let mut at = Waypoint::Red;
    let mut total = 0;

    for next in input.chars().map(Waypoint::from) {
        total += at.distance(next);
        at = next;
    }

    total
}

fn part2(input: &str) -> u64 {
    use Waypoint::*;

    let mut counts = [0; Waypoint::ALL.len()];

    for waypoint in input.chars().map(Waypoint::from) {
        counts[waypoint as usize] += 1;
    }

    let mut at = Red;
    let mut total = 0;

    for next in [Red, Violet, Blue, Green, Yellow, Orange] {
        for _ in 0..counts[next as usize] {
            total += at.distance(next);
            at = next;
        }
    }

    total
}

#[derive(Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const COUNT: usize = 6;

    const ALL: [Waypoint; Self::COUNT] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn distance(self, to: Waypoint) -> u64 {
        let n = Self::ALL.len();

        match (to as usize + n - self as usize) % n {
            0 => n as u64,
            d => d as u64,
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!(),
        }
    }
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

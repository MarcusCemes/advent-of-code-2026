use std::{
    collections::HashMap,
    fmt::Display,
    io::{self, Read},
};

fn part1(input: &str) -> impl Display {
    run(input, false)
}

fn part2(input: &str) -> impl Display {
    run(input, true)
}

fn run(input: &str, desc: bool) -> u32 {
    let mut map: HashMap<u32, u32> = HashMap::new();

    for value in input.lines().map(|line| line.parse().unwrap()) {
        *map.entry(value).or_default() += 1;
    }

    let mut entries: Vec<_> = map.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| count);

    if desc {
        entries.reverse();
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
        _ => {
            eprintln!("usage: solve 1|2 < input.txt");
            std::process::exit(2);
        }
    }
}

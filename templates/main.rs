use std::{
    fmt::Display,
    io::{self, Read},
};

fn part1(_input: &str) -> impl Display {
    "TODO"
}

fn part2(_input: &str) -> impl Display {
    "TODO"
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

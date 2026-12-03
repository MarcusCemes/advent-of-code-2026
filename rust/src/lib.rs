use std::{
    hint::black_box,
    time::{Duration, Instant},
};

/// Call one part for about one second.
/// Prints: part number, median nanoseconds, number of calls.
pub fn bench(number: u32, input: &str, part: impl Fn(&str) -> u64) {
    // Warm up.
    if part(input) == 0 {
        println!("{number} TODO");
        return;
    }

    let mut times = Vec::new();
    let start = Instant::now();

    while times.is_empty() || start.elapsed() < Duration::from_secs(1) {
        let t = Instant::now();

        // black_box stops the compiler from skipping the work.
        black_box(part(black_box(input)));
        times.push(t.elapsed());
    }

    times.sort_unstable();

    println!(
        "{number} {} {}",
        times[times.len() / 2].as_nanos(),
        times.len()
    );
}

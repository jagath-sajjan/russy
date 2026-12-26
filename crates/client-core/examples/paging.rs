//! A microbenchmark of the pure index calculation, excluding I/O and rendering.
use std::{hint::black_box, time::Instant};

fn main() {
    let start = Instant::now();
    let mut checksum = 0;
    for i in 0..1_000_000 {
        let page = client_core::page(black_box(500), black_box(i % 500));
        checksum += page.start;
    }
    println!(
        "1,000,000 ranges in {:?} (checksum {checksum})",
        start.elapsed()
    );
}

// Matched parallel hash. argv[1] is the thread count.
fn mix(mut x: u64, n: u64) -> u64 {
    let mut i = 0u64;
    while i < n {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x = x.wrapping_add(i);
        i += 1;
    }
    x
}

fn main() {
    let threads: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let per = 8_000_000u64;
    let start = std::time::Instant::now();
    let mut handles = Vec::new();
    let mut t = 0usize;
    while t < threads {
        let seed = 0x1234_5678_9ABC_DEF0u64 ^ (t as u64).wrapping_mul(0x9E3779B97F4A7C15);
        handles.push(std::thread::spawn(move || mix(seed, per)));
        t += 1;
    }
    let mut checksum = 0u64;
    for handle in handles {
        checksum ^= handle.join().unwrap();
    }
    let ns = start.elapsed().as_nanos();
    println!("{checksum} {ns}");
}

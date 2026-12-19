// Sort and hash deterministic pseudo-random u64s.
const N: usize = 200_000;

fn hash_all(xs: &[u64]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for x in xs {
        h ^= *x;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn main() {
    let mut xs = vec![0u64; N];
    let mut x = 0x123456789abcdef0u64;
    for i in 0..N {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        xs[i] = x;
    }
    let start = std::time::Instant::now();
    xs.sort_unstable();
    let h = hash_all(&xs);
    let ns = start.elapsed().as_nanos();
    println!("{} {} {}", xs[0], h, ns);
}

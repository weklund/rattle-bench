// Same sort and hash as Experiment C, with unchecked indexing in the fill and hash loops.
const N: usize = 200_000;

fn hash_all(xs: &[u64]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    let mut i = 0usize;
    while i < xs.len() {
        h ^= unsafe { *xs.get_unchecked(i) };
        h = h.wrapping_mul(0x100000001b3);
        i += 1;
    }
    h
}

fn main() {
    let mut xs = vec![0u64; N];
    let mut x = 0x123456789abcdef0u64;
    let mut i = 0usize;
    while i < N {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        unsafe {
            *xs.get_unchecked_mut(i) = x;
        }
        i += 1;
    }
    let start = std::time::Instant::now();
    xs.sort_unstable();
    let h = hash_all(&xs);
    let ns = start.elapsed().as_nanos();
    println!("{} {} {}", unsafe { *xs.get_unchecked(0) }, h, ns);
}

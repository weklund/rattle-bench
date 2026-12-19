// Same prefix/search kernel with unchecked indexing.
const N: usize = 1 << 20;

fn prefix(src: &[u64], dst: &mut [u64]) {
    let mut acc = 0u64;
    for i in 0..src.len() {
        unsafe {
            acc = acc.wrapping_add(*src.get_unchecked(i));
            *dst.get_unchecked_mut(i) = acc;
        }
    }
}

fn search(dst: &[u64], key: u64) -> usize {
    let mut lo = 0usize;
    let mut hi = dst.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if unsafe { *dst.get_unchecked(mid) } < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn main() {
    let mut src = vec![0u64; N];
    let mut dst = vec![0u64; N];
    let mut x = 0xC0FFEE01u64;
    for i in 0..N {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        src[i] = (x % 97) + 1;
    }
    let start = std::time::Instant::now();
    prefix(&src, &mut dst);
    let mut hits = 0usize;
    for k in 0..4096u64 {
        hits = hits.wrapping_add(search(&dst, k.wrapping_mul(1234567)));
    }
    let ns = start.elapsed().as_nanos();
    println!("{} {} {}", dst[N - 1], hits, ns);
}

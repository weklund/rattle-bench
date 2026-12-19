// Random pointer chase. Node count is read from argv so the working set can exceed L3.
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let steps: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let mut next = vec![0u32; n];
    let mut order: Vec<u32> = (0..n as u32).collect();
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut i = n;
    while i > 1 {
        i -= 1;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let j = (x as usize) % (i + 1);
        order.swap(i, j);
    }
    let mut k = 0usize;
    while k < n {
        let a = order[k] as usize;
        let b = order[(k + 1) % n] as usize;
        next[a] = b as u32;
        k += 1;
    }
    let start = std::time::Instant::now();
    let mut idx = 0u32;
    let mut s = 0usize;
    while s < steps {
        idx = next[idx as usize];
        s += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{idx} {ns}");
}

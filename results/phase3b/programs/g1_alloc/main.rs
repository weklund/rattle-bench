// Allocation-heavy churn: millions of small Vec allocations.
fn main() {
    let start = std::time::Instant::now();
    let mut checksum = 0u64;
    let mut i = 0u64;
    while i < 4_000_000 {
        let mut v = Vec::with_capacity(4);
        v.push(i);
        v.push(i.wrapping_mul(3));
        v.push(i.wrapping_add(7));
        checksum = checksum.wrapping_add(v[0] ^ v[1] ^ v[2]);
        i += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{checksum} {ns}");
}

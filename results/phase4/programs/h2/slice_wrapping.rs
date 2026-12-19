
const N: usize = 2048;

fn fill(a: &mut [u8], b: &mut [u8]) {
    for i in 0..N {
        a[i] = b'a' + (i % 7) as u8;
        b[i] = b'a' + ((i * 3 + 1) % 7) as u8;
    }
}

fn distance(a: &[u8], b: &[u8]) -> i32 {
    let mut prev = vec![0i32; N + 1];
    let mut cur = vec![0i32; N + 1];
    for j in 0..=N {
        prev[j] = j as i32;
    }
    for i in 1..=N {
        cur[0] = i as i32;
        let ca = a[i - 1];
        for j in 1..=N {
            let cost = if ca == b[j - 1] { 0 } else { 1 };
            let del = prev[j].wrapping_add(1);
            let ins = cur[j - 1].wrapping_add(1);
            let sub = prev[j - 1].wrapping_add(cost);
            let mut best = del;
            if ins < best { best = ins; }
            if sub < best { best = sub; }
            cur[j] = best;
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[N]
}

fn main() {
    let mut a = vec![0u8; N];
    let mut b = vec![0u8; N];
    fill(&mut a, &mut b);
    let start = std::time::Instant::now();
    let d = distance(&a, &b);
    let ns = start.elapsed().as_nanos();
    println!("{d} {ns}");
}

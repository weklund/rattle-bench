// Same matmul with unchecked indexing.
const N: usize = 192;

fn kernel(a: &[f64], b: &[f64], c: &mut [f64]) {
    for i in 0..N {
        for k in 0..N {
            let aik = unsafe { *a.get_unchecked(i * N + k) };
            for j in 0..N {
                unsafe {
                    *c.get_unchecked_mut(i * N + j) += aik * *b.get_unchecked(k * N + j);
                }
            }
        }
    }
}

fn main() {
    let mut a = vec![0.0f64; N * N];
    let mut b = vec![0.0f64; N * N];
    let mut c = vec![0.0f64; N * N];
    for i in 0..N * N {
        a[i] = ((i * 17 + 3) % 100) as f64 / 100.0;
        b[i] = ((i * 29 + 7) % 100) as f64 / 50.0;
    }
    let start = std::time::Instant::now();
    kernel(&a, &b, &mut c);
    let ns = start.elapsed().as_nanos();
    let mut checksum = 0.0f64;
    for v in &c {
        checksum += *v;
    }
    println!("{checksum:.6} {ns}");
}

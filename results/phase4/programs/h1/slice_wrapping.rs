
const N: usize = 256;
const CELLS: usize = N * N;

fn fill(a: &mut [i32], b: &mut [i32]) {
    for i in 0..CELLS {
        a[i] = (i % 256) as i32;
        b[i] = ((i * 3) % 256) as i32;
    }
}

fn checksum(c: &[i32]) -> i64 {
    let mut sum = 0i64;
    for v in c {
        sum += *v as i64;
    }
    sum
}

fn kernel(a: &[i32], b: &[i32], c: &mut [i32]) {
    for i in 0..N {
        for k in 0..N {
            let aik = a[i * N + k];
            for j in 0..N {
                let prod = aik.wrapping_mul(b[k * N + j]);
                c[i * N + j] = c[i * N + j].wrapping_add(prod);
            }
        }
    }
}

fn main() {
    let mut a = vec![0i32; CELLS];
    let mut b = vec![0i32; CELLS];
    let mut c = vec![0i32; CELLS];
    fill(&mut a, &mut b);
    let start = std::time::Instant::now();
    kernel(&a, &b, &mut c);
    let ns = start.elapsed().as_nanos();
    println!("{} {ns}", checksum(&c));
}

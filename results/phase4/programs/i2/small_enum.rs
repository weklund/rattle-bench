// Same table walk, returning a small enum instead of the 256-byte record.
const N: usize = 1024;
const STEPS: usize = 2_000_000;

#[derive(Clone, Copy)]
struct Record {
    tag: u32,
    bytes: [u8; 256],
}

enum Hit {
    Miss,
    Tag(u32),
}

fn lookup(table: &[Record], key: usize) -> Hit {
    Hit::Tag(table[key].tag)
}

fn main() {
    let mut table = vec![Record { tag: 0, bytes: [0u8; 256] }; N];
    for i in 0..N {
        table[i].tag = i as u32;
        for j in 0..256 {
            table[i].bytes[j] = (i + j) as u8;
        }
    }
    let start = std::time::Instant::now();
    let mut checksum = 0u64;
    let mut step = 0usize;
    while step < STEPS {
        match lookup(&table, step % N) {
            Hit::Miss => checksum = checksum.wrapping_add(1),
            Hit::Tag(tag) => checksum = checksum.wrapping_add(tag as u64),
        }
        step += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{checksum} {ns}");
}

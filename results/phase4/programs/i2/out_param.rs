// Same lookup, writing the record through an out-parameter.
const N: usize = 1024;
const STEPS: usize = 2_000_000;

#[derive(Clone, Copy)]
struct Record {
    tag: u32,
    bytes: [u8; 256],
}

fn lookup(table: &[Record], key: usize, out: &mut Record) {
    *out = table[key];
}

fn main() {
    let mut table = vec![Record { tag: 0, bytes: [0u8; 256] }; N];
    for i in 0..N {
        table[i].tag = i as u32;
        for j in 0..256 {
            table[i].bytes[j] = (i + j) as u8;
        }
    }
    let mut rec = Record { tag: 0, bytes: [0u8; 256] };
    let start = std::time::Instant::now();
    let mut checksum = 0u64;
    let mut step = 0usize;
    while step < STEPS {
        lookup(&table, step % N, &mut rec);
        checksum = checksum.wrapping_add(rec.tag as u64);
        checksum = checksum.wrapping_add(rec.bytes[0] as u64);
        checksum = checksum.wrapping_add(rec.bytes[255] as u64);
        checksum = checksum.wrapping_add(rec.bytes[step % 256] as u64);
        step += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{checksum} {ns}");
}

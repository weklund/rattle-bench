#!/usr/bin/env python3
"""Write matched Phase 4 program sources."""

from pathlib import Path

ROOT = Path("/workspace/results/phase4/programs")


def write(rel: str, text: str) -> None:
    path = ROOT / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


H1_BODY = """
const N: usize = 256;
const CELLS: usize = N * N;

fn fill(a: &mut [i32], b: &mut [i32]) {{
    for i in 0..CELLS {{
        a[i] = (i % 256) as i32;
        b[i] = ((i * 3) % 256) as i32;
    }}
}}

fn checksum(c: &[i32]) -> i64 {{
    let mut sum = 0i64;
    for v in c {{
        sum += *v as i64;
    }}
    sum
}}
"""

write(
    "h1/slice_checked.rs",
    H1_BODY
    + """
fn kernel(a: &[i32], b: &[i32], c: &mut [i32]) {
    for i in 0..N {
        for k in 0..N {
            let aik = a[i * N + k];
            for j in 0..N {
                c[i * N + j] += aik * b[k * N + j];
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
""",
)

write(
    "h1/vec_checked.rs",
    H1_BODY
    + """
fn kernel(a: &Vec<i32>, b: &Vec<i32>, c: &mut Vec<i32>) {
    for i in 0..N {
        for k in 0..N {
            let aik = a[i * N + k];
            for j in 0..N {
                c[i * N + j] += aik * b[k * N + j];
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
""",
)

write(
    "h1/slice_wrapping.rs",
    H1_BODY
    + """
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
""",
)

write(
    "h1/native_checked.rt",
    """//! Native i32 256x256 ikj matmul. Inputs stay in 0..255, so the sums do not overflow.
#![targets("x86_64-linux")]

const N: usize = 256;
const CELLS: usize = N * N;

fn kernel(a: &[i32], b: &[i32], c: &mut [i32])
    requires {
        (length a.now ≡ types.CELLS) × (length b.now ≡ types.CELLS) × (length c.old ≡ types.CELLS)
    }
{
    let mut i = 0;
    while i < N {
        let mut k = 0;
        while k < N {
            let aik = a[i * N + k];
            let mut j = 0;
            while j < N {
                c[i * N + j] += aik * b[k * N + j];
                j += 1;
            }
            k += 1;
        }
        i += 1;
    }
}

#[unconfined]
fn main() {
    let mut a = vec![0i32; CELLS];
    let mut b = vec![0i32; CELLS];
    let mut c = vec![0i32; CELLS];
    let mut i = 0;
    while i < CELLS {
        a[i] = (i % 256) as i32;
        b[i] = ((i * 3) % 256) as i32;
        i += 1;
    }
    let start = std::time::Instant::now();
    kernel(&a, &b, &mut c);
    let ns = start.elapsed().as_nanos();
    let mut sum = 0i64;
    i = 0;
    while i < CELLS {
        sum += c[i] as i64;
        i += 1;
    }
    println!("{sum} {ns}");
}
""",
)

write(
    "h1/native_wrapping.rt",
    """//! Native wrapping i32 matmul, same inputs as native_checked.rt.
#![targets("x86_64-linux")]

const N: usize = 256;
const CELLS: usize = N * N;

fn kernel(a: &[i32], b: &[i32], c: &mut [i32]) {
    let mut i = 0;
    while i < N {
        let mut k = 0;
        while k < N {
            let aik = a[i * N + k];
            let mut j = 0;
            while j < N {
                let prod = aik.wrapping_mul(b[k * N + j]);
                c[i * N + j] = c[i * N + j].wrapping_add(prod);
                j += 1;
            }
            k += 1;
        }
        i += 1;
    }
}

#[unconfined]
fn main() {
    let mut a = vec![0i32; CELLS];
    let mut b = vec![0i32; CELLS];
    let mut c = vec![0i32; CELLS];
    let mut i = 0;
    while i < CELLS {
        a[i] = (i % 256) as i32;
        b[i] = ((i * 3) % 256) as i32;
        i += 1;
    }
    let start = std::time::Instant::now();
    kernel(&a, &b, &mut c);
    let ns = start.elapsed().as_nanos();
    let mut sum = 0i64;
    i = 0;
    while i < CELLS {
        sum += c[i] as i64;
        i += 1;
    }
    println!("{sum} {ns}");
}
""",
)

H2_COMMON = """
const N: usize = 2048;

fn fill(a: &mut [u8], b: &mut [u8]) {{
    for i in 0..N {{
        a[i] = b'a' + (i % 7) as u8;
        b[i] = b'a' + ((i * 3 + 1) % 7) as u8;
    }}
}}
"""

write(
    "h2/slice_checked.rs",
    H2_COMMON
    + """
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
            let del = prev[j] + 1;
            let ins = cur[j - 1] + 1;
            let sub = prev[j - 1] + cost;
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
""",
)

write(
    "h2/vec_checked.rs",
    H2_COMMON
    + """
fn distance(a: &Vec<u8>, b: &Vec<u8>) -> i32 {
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
            let del = prev[j] + 1;
            let ins = cur[j - 1] + 1;
            let sub = prev[j - 1] + cost;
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
""",
)

write(
    "h2/slice_wrapping.rs",
    H2_COMMON
    + """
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
""",
)

write(
    "h2/native_checked.rt",
    """//! Two-row Levenshtein distance, 2048 x 2048 ASCII.
#![targets("x86_64-linux")]

const N: usize = 2048;

fn distance(a: &[u8], b: &[u8]) -> i32
    requires { (length a.now ≡ types.N) × (length b.now ≡ types.N) }
{
    let mut prev = vec![0i32; N + 1];
    let mut cur = vec![0i32; N + 1];
    let mut j = 0;
    while j <= N {
        prev[j] = j as i32;
        j += 1;
    }
    let mut i = 1;
    while i <= N {
        cur[0] = i as i32;
        let ca = a[i - 1];
        j = 1;
        while j <= N {
            let cost = if ca == b[j - 1] { 0 } else { 1 };
            let del = prev[j] + 1;
            let ins = cur[j - 1] + 1;
            let sub = prev[j - 1] + cost;
            let mut best = del;
            if ins < best { best = ins; }
            if sub < best { best = sub; }
            cur[j] = best;
            j += 1;
        }
        let mut t = 0;
        while t <= N {
            prev[t] = cur[t];
            t += 1;
        }
        i += 1;
    }
    prev[N]
}

#[unconfined]
fn main() {
    let mut a = vec![0u8; N];
    let mut b = vec![0u8; N];
    let mut i = 0;
    while i < N {
        a[i] = b'a' + (i % 7) as u8;
        b[i] = b'a' + ((i * 3 + 1) % 7) as u8;
        i += 1;
    }
    let start = std::time::Instant::now();
    let d = distance(&a, &b);
    let ns = start.elapsed().as_nanos();
    println!("{d} {ns}");
}
""",
)

write(
    "i1/utf8.rs",
    """// Streaming UTF-8 validation over a generated 32 MiB buffer.
const N: usize = 32 * 1024 * 1024;

fn fill(buf: &mut [u8]) {
    let mut i = 0usize;
    while i < buf.len() {
        let slot = i % 16;
        if slot < 12 {
            buf[i] = b'A' + (i % 26) as u8;
            i += 1;
        } else if slot < 14 {
            if i + 1 < buf.len() {
                buf[i] = 0xC3;
                buf[i + 1] = 0xA9;
                i += 2;
            } else {
                buf[i] = b'Z';
                i += 1;
            }
        } else if i + 2 < buf.len() {
            buf[i] = 0xE2;
            buf[i + 1] = 0x82;
            buf[i + 2] = 0xAC;
            i += 3;
        } else {
            buf[i] = b'Z';
            i += 1;
        }
    }
}

fn validate(buf: &[u8]) -> u64 {
    let mut i = 0usize;
    let mut points = 0u64;
    while i < buf.len() {
        let b = buf[i];
        if b < 0x80 {
            points += 1;
            i += 1;
        } else if b & 0xE0 == 0xC0 {
            if i + 1 >= buf.len() || buf[i + 1] & 0xC0 != 0x80 || b < 0xC2 {
                return u64::MAX;
            }
            points += 1;
            i += 2;
        } else if b & 0xF0 == 0xE0 {
            if i + 2 >= buf.len() || buf[i + 1] & 0xC0 != 0x80 || buf[i + 2] & 0xC0 != 0x80 {
                return u64::MAX;
            }
            points += 1;
            i += 3;
        } else if b & 0xF8 == 0xF0 {
            if i + 3 >= buf.len()
                || buf[i + 1] & 0xC0 != 0x80
                || buf[i + 2] & 0xC0 != 0x80
                || buf[i + 3] & 0xC0 != 0x80
                || b > 0xF4
            {
                return u64::MAX;
            }
            points += 1;
            i += 4;
        } else {
            return u64::MAX;
        }
    }
    points
}

fn main() {
    let mut buf = vec![0u8; N];
    fill(&mut buf);
    let start = std::time::Instant::now();
    let points = validate(&buf);
    let ns = start.elapsed().as_nanos();
    println!("{points} {ns}");
}
""",
)

write(
    "i1/utf8.rt",
    """//! Native UTF-8 validator, same 32 MiB buffer as utf8.rs.
#![targets("x86_64-linux")]

const N: usize = 32 * 1024 * 1024;

fn fill(buf: &mut [u8]) {
    let mut i = 0usize;
    while i < buf.len() {
        let slot = i % 16;
        if slot < 12 {
            buf[i] = b'A' + (i % 26) as u8;
            i += 1;
        } else if slot < 14 {
            if i + 1 < buf.len() {
                buf[i] = 0xC3;
                buf[i + 1] = 0xA9;
                i += 2;
            } else {
                buf[i] = b'Z';
                i += 1;
            }
        } else if i + 2 < buf.len() {
            buf[i] = 0xE2;
            buf[i + 1] = 0x82;
            buf[i + 2] = 0xAC;
            i += 3;
        } else {
            buf[i] = b'Z';
            i += 1;
        }
    }
}

fn validate(buf: &[u8]) -> u64 {
    let mut i = 0usize;
    let mut points = 0u64;
    while i < buf.len() {
        let b = buf[i];
        if b < 0x80 {
            points += 1;
            i += 1;
        } else if b & 0xE0 == 0xC0 {
            if i + 1 >= buf.len() || buf[i + 1] & 0xC0 != 0x80 || b < 0xC2 {
                return u64::MAX;
            }
            points += 1;
            i += 2;
        } else if b & 0xF0 == 0xE0 {
            if i + 2 >= buf.len() || buf[i + 1] & 0xC0 != 0x80 || buf[i + 2] & 0xC0 != 0x80 {
                return u64::MAX;
            }
            points += 1;
            i += 3;
        } else if b & 0xF8 == 0xF0 {
            if i + 3 >= buf.len()
                || buf[i + 1] & 0xC0 != 0x80
                || buf[i + 2] & 0xC0 != 0x80
                || buf[i + 3] & 0xC0 != 0x80
                || b > 0xF4
            {
                return u64::MAX;
            }
            points += 1;
            i += 4;
        } else {
            return u64::MAX;
        }
    }
    points
}

#[unconfined]
fn main() {
    let mut buf = vec![0u8; N];
    fill(&mut buf);
    let start = std::time::Instant::now();
    let points = validate(&buf);
    let ns = start.elapsed().as_nanos();
    println!("{points} {ns}");
}
""",
)

write(
    "i1/prefix.rs",
    Path("/workspace/results/full-suite/programs/runtime/rattle/prefix/main.rs").read_text(),
)
write(
    "i1/prefix.rt",
    Path("/workspace/results/phase3a/programs/d2/prefix/src/main.rt").read_text(),
)

write(
    "i2/by_value.rs",
    """// Hot lookup returning a 256-byte record by value.
const N: usize = 1024;
const STEPS: usize = 2_000_000;

#[derive(Clone, Copy)]
struct Record {
    tag: u32,
    bytes: [u8; 256],
}

fn lookup(table: &[Record], key: usize) -> Record {
    table[key]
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
        let rec = lookup(&table, step % N);
        checksum = checksum.wrapping_add(rec.tag as u64);
        checksum = checksum.wrapping_add(rec.bytes[0] as u64);
        checksum = checksum.wrapping_add(rec.bytes[255] as u64);
        checksum = checksum.wrapping_add(rec.bytes[step % 256] as u64);
        step += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{checksum} {ns}");
}
""",
)

write(
    "i2/out_param.rs",
    """// Same lookup, writing the record through an out-parameter.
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
""",
)

write(
    "i2/small_enum.rs",
    """// Same table walk, returning a small enum instead of the 256-byte record.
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
""",
)

CRC = """
fn crc32(data: &[u8]) -> u32 {{
    let mut crc = 0xffffffffu32;
    for &b in data {{
        crc ^= b as u32;
        for _ in 0..8 {{
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb88320u32 & mask);
        }}
    }}
    !crc
}}

fn main() {{
    let n = 64 * 1024 * 1024;
    let mut buf = vec![0u8; n];
    for i in 0..n {{
        buf[i] = (i * 131 + 17) as u8;
    }}
    let start = std::time::Instant::now();
    let crc = crc32(&buf);
    let ns = start.elapsed().as_nanos();
    println!("{{crc}} {{ns}}");
}}
"""

write("j1/crc32_scalar.rs", CRC)

write(
    "j1/sha256_scalar.rs",
    r'''
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn rotr(x: u32, n: u32) -> u32 {
    (x >> n) | (x << (32 - n))
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut offset = 0;
    while offset < msg.len() {
        let mut w = [0u32; 64];
        for i in 0..16 {
            let b = offset + i * 4;
            w[i] = u32::from_be_bytes([msg[b], msg[b + 1], msg[b + 2], msg[b + 3]]);
        }
        for i in 16..64 {
            let s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
            let s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for i in 0..64 {
            let s1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
        offset += 64;
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

fn main() {
    let n = 32 * 1024 * 1024;
    let mut buf = vec![0u8; n];
    for i in 0..n {
        buf[i] = (i * 131 + 17) as u8;
    }
    let start = std::time::Instant::now();
    let digest = sha256(&buf);
    let ns = start.elapsed().as_nanos();
    let mut hex = String::new();
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    println!("{hex} {ns}");
}
''',
)

print("wrote programs")

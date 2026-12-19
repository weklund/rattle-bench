// Streaming UTF-8 validation over a generated 32 MiB buffer.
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

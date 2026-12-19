fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffffffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb88320u32 & mask);
        }
    }
    !crc
}

fn main() {
    let n = 64 * 1024 * 1024;
    let mut buf = vec![0u8; n];
    for i in 0..n {
        buf[i] = (i * 131 + 17) as u8;
    }
    let start = std::time::Instant::now();
    let crc = crc32(&buf);
    let ns = start.elapsed().as_nanos();
    println!("{crc} {ns}");
}

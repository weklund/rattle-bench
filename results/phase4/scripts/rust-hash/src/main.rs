use sha2::{Digest, Sha256};
use std::env;
use std::time::Instant;

fn fill(n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    for i in 0..n {
        buf[i] = (i * 131 + 17) as u8;
    }
    buf
}

fn main() {
    let mode = env::args().nth(1).expect("crc32 or sha256");
    if mode == "crc32" {
        let buf = fill(64 * 1024 * 1024);
        let start = Instant::now();
        let crc = crc32fast::hash(&buf);
        let ns = start.elapsed().as_nanos();
        println!("{crc} {ns}");
    } else if mode == "sha256" {
        let buf = fill(32 * 1024 * 1024);
        let start = Instant::now();
        let digest = Sha256::digest(&buf);
        let ns = start.elapsed().as_nanos();
        let mut hex = String::new();
        for b in digest {
            hex.push_str(&format!("{b:02x}"));
        }
        println!("{hex} {ns}");
    } else {
        eprintln!("unknown mode");
        std::process::exit(1);
    }
}

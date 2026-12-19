use std::env;
use std::io::{self, Read, Write};
use zlib_rs::{compress_bound, compress_slice, decompress_slice, DeflateConfig, InflateConfig, ReturnCode};

fn main() {
    let mut args = env::args();
    let _ = args.next();
    let mode = args.next().expect("mode");
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).expect("read");
    match mode.as_str() {
        "compress" => {
            let level: i32 = args.next().unwrap_or_else(|| "6".to_string()).parse().unwrap();
            let mut out = vec![0u8; compress_bound(input.len())];
            let (compressed, rc) = compress_slice(&mut out, &input, DeflateConfig::new(level));
            if rc != ReturnCode::Ok {
                eprintln!("compress failed: {rc:?}");
                std::process::exit(1);
            }
            io::stdout().write_all(compressed).expect("write");
        }
        "decompress" => {
            let mut out = vec![0u8; input.len().saturating_mul(8).max(1 << 20)];
            loop {
                let (decoded, rc) = decompress_slice(&mut out, &input, InflateConfig::default());
                match rc {
                    ReturnCode::Ok => {
                        io::stdout().write_all(decoded).expect("write");
                        break;
                    }
                    ReturnCode::BufError => {
                        let new_len = out.len().saturating_mul(2);
                        out.resize(new_len, 0);
                    }
                    other => {
                        eprintln!("decompress failed: {other:?}");
                        std::process::exit(1);
                    }
                }
            }
        }
        other => {
            eprintln!("unknown mode {other}");
            std::process::exit(2);
        }
    }
}

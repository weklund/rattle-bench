//! In-process zlib driver matching Anthropic's CLI:
//! `DRIVER TASK LEVEL [SIZE FILE]..`
//! Prints `nanoseconds length` on stderr and writes the coded bytes to stdout.
//! Codec is selected by argv[0] containing `miniz` or otherwise zlib-rs.

use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::time::Instant;

const ROOM: usize = 1 << 26;

fn codec_name() -> &'static str {
    let arg0 = env::args().next().unwrap_or_default();
    if arg0.contains("miniz") {
        "miniz_oxide"
    } else {
        "zlib-rs"
    }
}

fn compress(codec: &str, level: u8, input: &[u8], output: &mut [u8]) -> usize {
    match codec {
        "miniz_oxide" => {
            let encoded = miniz_oxide::deflate::compress_to_vec_zlib(input, level);
            output[..encoded.len()].copy_from_slice(&encoded);
            encoded.len()
        }
        _ => {
            let (written, rc) = zlib_rs::compress_slice(
                output,
                input,
                zlib_rs::DeflateConfig::new(level as i32),
            );
            if rc != zlib_rs::ReturnCode::Ok {
                eprintln!("zlib-rs compress failed: {rc:?}");
                std::process::exit(1);
            }
            written.len()
        }
    }
}

fn decompress(codec: &str, input: &[u8], output: &mut [u8]) -> usize {
    match codec {
        "miniz_oxide" => {
            let decoded = miniz_oxide::inflate::decompress_to_vec_zlib(input).unwrap_or_else(|e| {
                eprintln!("miniz_oxide decompress failed: {e:?}");
                std::process::exit(1);
            });
            output[..decoded.len()].copy_from_slice(&decoded);
            decoded.len()
        }
        _ => {
            let (written, rc) =
                zlib_rs::decompress_slice(output, input, zlib_rs::InflateConfig::default());
            if rc != zlib_rs::ReturnCode::Ok {
                eprintln!("zlib-rs decompress failed: {rc:?}");
                std::process::exit(1);
            }
            written.len()
        }
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let task = args.next().expect("task");
    let level: u8 = args.next().expect("level").parse().expect("level");
    let codec = codec_name();

    let mut input = Vec::with_capacity(ROOM);
    let mut output = vec![0u8; ROOM];
    // Same warm-page rule as Anthropic's drivers: more than one file means pre-touch.
    if env::args().nth(5).is_some() {
        output.fill(1);
    }

    while let (Some(_size), Some(path)) = (args.next(), args.next()) {
        input.clear();
        File::open(&path)
            .unwrap_or_else(|e| panic!("open {path}: {e}"))
            .read_to_end(&mut input)
            .expect("read");
        let start = Instant::now();
        let written = if task.starts_with("compress") {
            compress(codec, level, &input, &mut output)
        } else {
            decompress(codec, &input, &mut output)
        };
        let nanos = start.elapsed().as_nanos();
        io::stdout().write_all(&output[..written]).expect("write");
        eprintln!("{nanos} {written}");
    }
}

//! logpulse: read a structured log and print a deterministic JSON summary.

mod index;
mod model;
mod parser;

use std::env;
use std::fs;
use std::process;

use index::{aggregate, slowest_service, Aggregator, ServiceIndex};
use parser::{parse_all, StructuredParser};

fn usage() -> ! {
    eprintln!("usage: logpulse LOGFILE");
    process::exit(2);
}

fn main() {
    let mut args = env::args();
    let _program = args.next();
    let path = match args.next() {
        Some(path) if args.next().is_none() => path,
        _ => usage(),
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("read {path}: {error}");
            process::exit(1);
        }
    };
    let parser = StructuredParser;
    let records = match parse_all(&parser, &text) {
        Ok(records) => records,
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    };
    let mut index = ServiceIndex::new();
    aggregate(&mut index, &records, |record| record.latency_ms > 0 || record.status > 0);
    let report = index.report();
    if let Some(slowest) = slowest_service(&report) {
        eprintln!(
            "services={} slowest={} p95={}",
            index.service_count(),
            slowest.service,
            slowest.p95_latency_ms
        );
    }
    print!("{}", report.to_json());
}

//! Typed records, parse failures, and the summary that the report prints.

use std::fmt;

/// Severity of one log line. The order is the order used when levels are listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        match text {
            "DEBUG" => Ok(Level::Debug),
            "INFO" => Ok(Level::Info),
            "WARN" => Ok(Level::Warn),
            "ERROR" => Ok(Level::Error),
            other => Err(ParseError::UnknownLevel(other.to_string())),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }

    pub fn is_error(self) -> bool {
        matches!(self, Level::Error)
    }
}

/// Why a line could not become a record. The line number is filled in by the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingField(&'static str),
    BadTimestamp(String),
    UnknownLevel(String),
    BadLatency(String),
    BadStatus(String),
    UnknownKey(String),
    DuplicateKey(String),
    Line { number: usize, source: Box<ParseError> },
}

impl ParseError {
    pub fn at_line(self, number: usize) -> ParseError {
        ParseError::Line {
            number,
            source: Box::new(self),
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self {
            ParseError::Empty => "empty",
            ParseError::MissingField(_) => "missing_field",
            ParseError::BadTimestamp(_) => "bad_timestamp",
            ParseError::UnknownLevel(_) => "unknown_level",
            ParseError::BadLatency(_) => "bad_latency",
            ParseError::BadStatus(_) => "bad_status",
            ParseError::UnknownKey(_) => "unknown_key",
            ParseError::DuplicateKey(_) => "duplicate_key",
            ParseError::Line { source, .. } => source.kind_name(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty line"),
            ParseError::MissingField(name) => write!(f, "missing field {name}"),
            ParseError::BadTimestamp(text) => write!(f, "bad timestamp {text}"),
            ParseError::UnknownLevel(text) => write!(f, "unknown level {text}"),
            ParseError::BadLatency(text) => write!(f, "bad latency {text}"),
            ParseError::BadStatus(text) => write!(f, "bad status {text}"),
            ParseError::UnknownKey(text) => write!(f, "unknown key {text}"),
            ParseError::DuplicateKey(text) => write!(f, "duplicate key {text}"),
            ParseError::Line { number, source } => write!(f, "line {number}: {source}"),
        }
    }
}

/// One accepted log line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogRecord {
    pub timestamp: String,
    pub level: Level,
    pub service: String,
    pub latency_ms: u32,
    pub status: u16,
    pub message: String,
}

impl LogRecord {
    pub fn is_error(&self) -> bool {
        self.level.is_error() || self.status >= 500
    }
}

/// Per-service aggregate. Latencies stay in insertion order until the report asks for a percentile.
#[derive(Clone, Debug, Default)]
pub struct ServiceStats {
    pub count: u64,
    pub errors: u64,
    pub latency_sum: u64,
    pub latencies: Vec<u32>,
    pub max_latency: u32,
    pub levels: [u64; 4],
}

impl ServiceStats {
    pub fn record(&mut self, record: &LogRecord) {
        self.count += 1;
        if record.is_error() {
            self.errors += 1;
        }
        self.latency_sum += u64::from(record.latency_ms);
        self.latencies.push(record.latency_ms);
        if record.latency_ms > self.max_latency {
            self.max_latency = record.latency_ms;
        }
        let slot = match record.level {
            Level::Debug => 0,
            Level::Info => 1,
            Level::Warn => 2,
            Level::Error => 3,
        };
        self.levels[slot] += 1;
    }

    pub fn error_rate(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.errors as f64 / self.count as f64
        }
    }

    pub fn mean_latency(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.latency_sum as f64 / self.count as f64
        }
    }
}

/// Nearest-rank percentile. `pct` is in 1..=100. An empty slice yields 0.
pub fn percentile(sorted: &[u32], pct: u32) -> u32 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((pct as u64) * (sorted.len() as u64)).div_ceil(100);
    let index = rank.saturating_sub(1) as usize;
    sorted[index.min(sorted.len() - 1)]
}

/// FNV-1a 64-bit checksum over the canonical summary text.
pub fn checksum(text: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// JSON string escape for the small set of characters the generator emits.
pub fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out
}

pub fn level_index(level: Level) -> usize {
    match level {
        Level::Debug => 0,
        Level::Info => 1,
        Level::Warn => 2,
        Level::Error => 3,
    }
}

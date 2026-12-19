//! Line parser for the synthetic structured log.

use crate::model::{Level, LogRecord, ParseError};

/// A parser is anything that can turn one line into a record.
pub trait LineParser {
    fn parse_line(&self, line: &str) -> Result<LogRecord, ParseError>;
}

/// The structured `key=value` parser used by the CLI.
#[derive(Clone, Copy, Debug, Default)]
pub struct StructuredParser;

impl LineParser for StructuredParser {
    fn parse_line(&self, line: &str) -> Result<LogRecord, ParseError> {
        parse_structured(line)
    }
}

/// Parse `TIMESTAMP LEVEL service=NAME latency_ms=N status=N msg=TEXT`.
pub fn parse_structured(line: &str) -> Result<LogRecord, ParseError> {
    let line = line.trim_end_matches(['\n', '\r']);
    if line.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut parts = line.splitn(3, ' ');
    let timestamp = parts.next().ok_or(ParseError::MissingField("timestamp"))?;
    let level_text = parts.next().ok_or(ParseError::MissingField("level"))?;
    let rest = parts.next().ok_or(ParseError::MissingField("fields"))?;
    validate_timestamp(timestamp)?;
    let level = Level::parse(level_text)?;

    let mut service = None;
    let mut latency = None;
    let mut status = None;
    let mut message = None;
    for field in split_fields(rest)? {
        let (key, value) = field.split_once('=').ok_or(ParseError::MissingField("equals"))?;
        match key {
            "service" => set_once(&mut service, value, "service")?,
            "latency_ms" => set_once(&mut latency, value, "latency_ms")?,
            "status" => set_once(&mut status, value, "status")?,
            "msg" => set_once(&mut message, value, "msg")?,
            other => return Err(ParseError::UnknownKey(other.to_string())),
        }
    }

    let service = service.ok_or(ParseError::MissingField("service"))?;
    let latency_text = latency.ok_or(ParseError::MissingField("latency_ms"))?;
    let status_text = status.ok_or(ParseError::MissingField("status"))?;
    let message = message.ok_or(ParseError::MissingField("msg"))?;
    if service.is_empty() || !service.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
        return Err(ParseError::MissingField("service"));
    }
    let latency_ms = parse_latency(latency_text)?;
    let status = parse_status(status_text)?;
    Ok(LogRecord {
        timestamp: timestamp.to_string(),
        level,
        service: service.to_string(),
        latency_ms,
        status,
        message: message.to_string(),
    })
}

fn set_once<'a>(slot: &mut Option<&'a str>, value: &'a str, key: &str) -> Result<(), ParseError> {
    if slot.is_some() {
        return Err(ParseError::DuplicateKey(key.to_string()));
    }
    *slot = Some(value);
    Ok(())
}

/// Fields are separated by spaces, except `msg=` which consumes the rest of the line.
fn split_fields(rest: &str) -> Result<Vec<&str>, ParseError> {
    let mut fields = Vec::new();
    let mut remaining = rest;
    loop {
        if remaining.is_empty() {
            break;
        }
        if let Some(message) = remaining.strip_prefix("msg=") {
            if message.is_empty() {
                return Err(ParseError::MissingField("msg"));
            }
            fields.push(remaining);
            break;
        }
        match remaining.split_once(' ') {
            Some((field, tail)) => {
                if field.is_empty() {
                    return Err(ParseError::MissingField("field"));
                }
                fields.push(field);
                remaining = tail;
            }
            None => {
                fields.push(remaining);
                break;
            }
        }
    }
    if fields.is_empty() {
        return Err(ParseError::MissingField("fields"));
    }
    Ok(fields)
}

fn validate_timestamp(text: &str) -> Result<(), ParseError> {
    let bytes = text.as_bytes();
    if bytes.len() != 19 {
        return Err(ParseError::BadTimestamp(text.to_string()));
    }
    let digit = |index: usize| bytes[index].is_ascii_digit();
    let shape = digit(0)
        && digit(1)
        && digit(2)
        && digit(3)
        && bytes[4] == b'-'
        && digit(5)
        && digit(6)
        && bytes[7] == b'-'
        && digit(8)
        && digit(9)
        && bytes[10] == b'T'
        && digit(11)
        && digit(12)
        && bytes[13] == b':'
        && digit(14)
        && digit(15)
        && bytes[16] == b':'
        && digit(17)
        && digit(18);
    if !shape {
        return Err(ParseError::BadTimestamp(text.to_string()));
    }
    let month = two_digits(bytes[5], bytes[6]);
    let day = two_digits(bytes[8], bytes[9]);
    let hour = two_digits(bytes[11], bytes[12]);
    let minute = two_digits(bytes[14], bytes[15]);
    let second = two_digits(bytes[17], bytes[18]);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 59 {
        return Err(ParseError::BadTimestamp(text.to_string()));
    }
    Ok(())
}

fn two_digits(tens: u8, ones: u8) -> u32 {
    u32::from(tens - b'0') * 10 + u32::from(ones - b'0')
}

fn parse_latency(text: &str) -> Result<u32, ParseError> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ParseError::BadLatency(text.to_string()));
    }
    text.parse::<u32>().map_err(|_| ParseError::BadLatency(text.to_string()))
}

fn parse_status(text: &str) -> Result<u16, ParseError> {
    if text.len() != 3 || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ParseError::BadStatus(text.to_string()));
    }
    let status = text.parse::<u16>().map_err(|_| ParseError::BadStatus(text.to_string()))?;
    if !(100..=599).contains(&status) {
        return Err(ParseError::BadStatus(text.to_string()));
    }
    Ok(status)
}

/// Parse every line, returning the first failure with its 1-based line number.
pub fn parse_all<P: LineParser>(parser: &P, text: &str) -> Result<Vec<LogRecord>, ParseError> {
    let mut records = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let record = parser.parse_line(line).map_err(|error| error.at_line(index + 1))?;
        records.push(record);
    }
    Ok(records)
}

pub fn count_levels(records: &[LogRecord]) -> [u64; 4] {
    let mut counts = [0u64; 4];
    for record in records {
        counts[crate::model::level_index(record.level)] += 1;
    }
    counts
}

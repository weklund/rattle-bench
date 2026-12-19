//! Aggregation of parsed records into a deterministic report.

use std::collections::{BTreeMap, HashMap};

use crate::model::{checksum, json_escape, percentile, LogRecord, ServiceStats};

/// Anything that can accept records and emit a report.
pub trait Aggregator {
    fn observe(&mut self, record: &LogRecord);
    fn report(&self) -> Report;
}

/// In-memory index keyed by service name.
#[derive(Debug, Default)]
pub struct ServiceIndex {
    services: HashMap<String, ServiceStats>,
    total: u64,
    errors: u64,
    first_timestamp: Option<String>,
    last_timestamp: Option<String>,
}

impl ServiceIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn service_count(&self) -> usize {
        self.services.len()
    }
}

impl Aggregator for ServiceIndex {
    fn observe(&mut self, record: &LogRecord) {
        self.total += 1;
        if record.is_error() {
            self.errors += 1;
        }
        if self.first_timestamp.is_none() {
            self.first_timestamp = Some(record.timestamp.clone());
        }
        self.last_timestamp = Some(record.timestamp.clone());
        self.services
            .entry(record.service.clone())
            .or_default()
            .record(record);
    }

    fn report(&self) -> Report {
        let mut rows: Vec<ServiceRow> = self
            .services
            .iter()
            .map(|(name, stats)| {
                let mut latencies = stats.latencies.clone();
                latencies.sort_unstable();
                ServiceRow {
                    service: name.clone(),
                    count: stats.count,
                    errors: stats.errors,
                    error_rate: stats.error_rate(),
                    mean_latency_ms: stats.mean_latency(),
                    p95_latency_ms: percentile(&latencies, 95),
                    max_latency_ms: stats.max_latency,
                    levels: stats.levels,
                }
            })
            .collect();
        rows.sort_by(|left, right| left.service.cmp(&right.service));
        Report {
            lines: self.total,
            errors: self.errors,
            services: rows,
            first_timestamp: self.first_timestamp.clone().unwrap_or_default(),
            last_timestamp: self.last_timestamp.clone().unwrap_or_default(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ServiceRow {
    pub service: String,
    pub count: u64,
    pub errors: u64,
    pub error_rate: f64,
    pub mean_latency_ms: f64,
    pub p95_latency_ms: u32,
    pub max_latency_ms: u32,
    pub levels: [u64; 4],
}

#[derive(Clone, Debug)]
pub struct Report {
    pub lines: u64,
    pub errors: u64,
    pub services: Vec<ServiceRow>,
    pub first_timestamp: String,
    pub last_timestamp: String,
}

impl Report {
    /// Canonical JSON with sorted service keys and fixed float formatting.
    pub fn to_json(&self) -> String {
        let mut body = String::new();
        body.push('{');
        body.push_str(&format!("\"lines\":{},", self.lines));
        body.push_str(&format!("\"errors\":{},", self.errors));
        body.push_str(&format!(
            "\"error_rate\":{:.6},",
            if self.lines == 0 {
                0.0
            } else {
                self.errors as f64 / self.lines as f64
            }
        ));
        body.push_str(&format!(
            "\"first_timestamp\":\"{}\",",
            json_escape(&self.first_timestamp)
        ));
        body.push_str(&format!(
            "\"last_timestamp\":\"{}\",",
            json_escape(&self.last_timestamp)
        ));
        body.push_str("\"services\":[");
        for (index, row) in self.services.iter().enumerate() {
            if index > 0 {
                body.push(',');
            }
            body.push_str(&row_json(row));
        }
        body.push_str("]}");
        let digest = checksum(&body);
        format!("{{\"checksum\":\"{digest:016x}\",\"summary\":{body}}}\n")
    }

    pub fn by_service(&self) -> BTreeMap<&str, &ServiceRow> {
        self.services
            .iter()
            .map(|row| (row.service.as_str(), row))
            .collect()
    }
}

fn row_json(row: &ServiceRow) -> String {
    format!(
        "{{\"service\":\"{}\",\"count\":{},\"errors\":{},\"error_rate\":{:.6},\"mean_latency_ms\":{:.3},\"p95_latency_ms\":{},\"max_latency_ms\":{},\"levels\":{{\"DEBUG\":{},\"INFO\":{},\"WARN\":{},\"ERROR\":{}}}}}",
        json_escape(&row.service),
        row.count,
        row.errors,
        row.error_rate,
        row.mean_latency_ms,
        row.p95_latency_ms,
        row.max_latency_ms,
        row.levels[0],
        row.levels[1],
        row.levels[2],
        row.levels[3],
    )
}

/// Fold records through any aggregator. The closure lets the caller filter first.
pub fn aggregate<A, F>(aggregator: &mut A, records: &[LogRecord], mut keep: F)
where
    A: Aggregator,
    F: FnMut(&LogRecord) -> bool,
{
    records.iter().filter(|record| keep(record)).for_each(|record| aggregator.observe(record));
}

pub fn slowest_service(report: &Report) -> Option<&ServiceRow> {
    report.services.iter().max_by(|left, right| {
        left.p95_latency_ms
            .cmp(&right.p95_latency_ms)
            .then_with(|| left.service.cmp(&right.service))
    })
}

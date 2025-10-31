use chrono::{NaiveDateTime, DateTime, TimeZone, Utc};

/// Parse a date string using a custom format, returning NaiveDateTime.
pub fn parse_with_format(input: &str, fmt: &str) -> chrono::ParseResult<NaiveDateTime> {
    NaiveDateTime::parse_from_str(input, fmt)
}

/// Format NaiveDateTime to a custom output format.
pub fn format_naive(dt: &NaiveDateTime, fmt: &str) -> String {
    dt.format(fmt).to_string()
}

/// Parse UNIX timestamp (seconds) to `DateTime<Utc>`.
pub fn from_unix(timestamp: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(timestamp, 0)
        .single()
        .expect("Invalid timestamp")
}

/// Format UTC datetime with custom format.
pub fn format_utc(dt: &DateTime<Utc>, fmt: &str) -> String {
    dt.format(fmt).to_string()
}

/// Parse ISO8601 string (RFC3339) to `DateTime<Utc>`.
pub fn parse_iso8601(input: &str) -> chrono::ParseResult<DateTime<Utc>> {
    input.parse::<DateTime<Utc>>()
}

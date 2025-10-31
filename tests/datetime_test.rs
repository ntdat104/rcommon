use rcommon::datetime::*;

#[test]
fn test_parse_and_format() {
    let dt = parse_with_format("2025-03-10 08:24:55", "%Y-%m-%d %H:%M:%S").unwrap();
    let out = format_naive(&dt, "%d/%m/%Y %H:%M:%S");
    assert_eq!(out, "10/03/2025 08:24:55");
}

#[test]
fn test_timestamp() {
    let dt = from_unix(1730608655);
    let _ = format_utc(&dt, "%d/%m/%Y %H:%M:%S");
}

#[test]
fn test_iso() {
    let dt = parse_iso8601("2025-03-10T08:24:55Z").unwrap();
    let out = format_utc(&dt, "%d/%m/%Y %H:%M:%S");
    assert_eq!(out, "10/03/2025 08:24:55");
}

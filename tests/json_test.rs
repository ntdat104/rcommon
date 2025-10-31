use serde::{Serialize, Deserialize};
use rcommon::json::*;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Person {
    name: String,
    age: u32,
}

#[test]
fn test_to_json() {
    let p = Person { name: "Alice".into(), age: 30 };
    let json = to_json(&p).unwrap();
    assert_eq!(json, r#"{"name":"Alice","age":30}"#);
}

#[test]
fn test_to_json_pretty() {
    let p = Person { name: "Bob".into(), age: 20 };
    let json = to_json_pretty(&p).unwrap();
    assert!(json.contains("\n"));
}

#[test]
fn test_from_json() {
    let json = r#"{"name":"Charlie","age":40}"#;
    let p: Person = from_json(json).unwrap();
    assert_eq!(p, Person { name: "Charlie".into(), age: 40 });
}

#[test]
fn test_save_and_load_file() {
    let p = Person { name: "David".into(), age: 50 };
    let path = "test_data.json";

    save_to_file(&p, path).unwrap();
    let loaded: Person = load_from_file(path).unwrap();
    assert_eq!(loaded, p);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn test_invalid_file() {
    let r: Result<Person, _> = load_from_file("not_found.json");
    assert!(r.is_err());
}

#[test]
fn test_invalid_json() {
    let bad = "{ not json }";
    let r: Result<Person, _> = from_json(bad);
    assert!(r.is_err());
}

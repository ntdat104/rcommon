//! # JSON Utility Library
//!
//! A small helper module providing simple JSON (de)serialization
//! and file I/O functions using `serde_json`.
//!
//! ## Features
//! - Convert any serializable struct to compact or pretty JSON
//! - Deserialize JSON into strongly-typed structs
//! - Save any serializable struct to a file
//! - Load JSON data from a file and deserialize it
//!
//! ## Example
//! ```rust
//! use serde::{Serialize, Deserialize};
//! use rcommon::json::*;
//!
//! #[derive(Serialize, Deserialize, Debug)]
//! struct User {
//!     name: String,
//!     age: u32,
//! }
//!
//! fn main() {
//!     let user = User { name: "Alice".into(), age: 30 };
//!     let json = to_json(&user).unwrap();
//!     println!("{}", json);
//! }
//! ```

use serde::{Serialize, de::DeserializeOwned};
use std::{fs, error::Error};

/// Serialize any struct into a **compact** JSON string.
///
/// # Examples
/// ```rust
/// use serde::Serialize;
/// use rcommon::json::to_json;
///
/// #[derive(Serialize)]
/// struct Foo { a: i32 }
///
/// let json = to_json(&Foo { a: 1 }).unwrap();
/// assert_eq!(json, r#"{"a":1}"#);
/// ```
pub fn to_json<T: Serialize>(data: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(data)
}

/// Serialize any struct into a **pretty-formatted** JSON string.
///
/// # Examples
/// ```rust
/// use serde::Serialize;
/// use rcommon::json::to_json_pretty;
///
/// #[derive(Serialize)]
/// struct Foo { a: i32 }
///
/// let json = to_json_pretty(&Foo { a: 1 }).unwrap();
/// assert!(json.contains("\n"));
/// ```
pub fn to_json_pretty<T: Serialize>(data: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(data)
}

/// Deserialize a JSON string into a struct.
///
/// # Examples
/// ```rust
/// use serde::{Serialize, Deserialize};
/// use rcommon::json::from_json;
///
/// #[derive(Serialize, Deserialize, PartialEq, Debug)]
/// struct Foo { a: i32 }
///
/// let obj: Foo = from_json(r#"{"a":1}"#).unwrap();
/// assert_eq!(obj, Foo { a: 1 });
/// ```
pub fn from_json<T: DeserializeOwned>(data: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(data)
}

/// Save any serializable struct to a JSON file.
///
/// # Examples
/// ```rust
/// use serde::Serialize;
/// use rcommon::json::save_to_file;
///
/// #[derive(Serialize)]
/// struct Foo { a: i32 }
///
/// save_to_file(&Foo { a: 1 }, "foo.json").unwrap();
/// std::fs::remove_file("foo.json").unwrap();
/// ```
pub fn save_to_file<T: Serialize>(data: &T, path: &str) -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string(data)?;
    fs::write(path, json)?;
    Ok(())
}

/// Load a struct from a JSON file.
pub fn load_from_file<T: DeserializeOwned>(path: &str) -> Result<T, Box<dyn Error>> {
    let data = fs::read_to_string(path)?;
    let result = serde_json::from_str(&data)?;
    Ok(result)
}

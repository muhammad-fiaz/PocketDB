//! The PocketValue enum — PocketDB's equivalent of JSON/BSON value types.
//!
//! Every field in a Document maps to a PocketValue. This enum supports all
//! JSON types plus binary data and ObjectId, providing a richer type system
//! than plain JSON while remaining easily serializable.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::ObjectId;

/// A single value stored in a Document field.
///
/// Supports all JSON-compatible types plus binary data and ObjectId.
/// Values are ordered for comparison and sorting operations.
///
/// # Ordering
///
/// PocketValues are ordered as follows: Null < Bool < Int < Float < String < Array < Object < ObjectId < Binary < DateTime < Regex < Decimal128.
/// Within each type, natural ordering applies (numeric for numbers, lexicographic for strings).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PocketValue {
    /// Null/absent value.
    Null,
    /// Boolean value.
    Bool(bool),
    /// 64-bit signed integer.
    Int(i64),
    /// 64-bit floating point.
    Float(f64),
    /// UTF-8 string.
    String(String),
    /// Ordered array of values.
    Array(Vec<PocketValue>),
    /// Embedded object / sub-document (ordered map).
    Object(HashMap<String, PocketValue>),
    /// 12-byte unique document identifier.
    ObjectId(ObjectId),
    /// Raw binary data.
    Binary(Vec<u8>),
    /// A date/time value stored as milliseconds since Unix epoch.
    DateTime(i64),
    /// A regular expression stored as (pattern, options).
    Regex(String, String),
    /// A 128-bit decimal for precise financial calculations (stored as string).
    Decimal128(String),
}

impl PocketValue {
    /// Returns the type name as a string.
    pub fn type_name(&self) -> &'static str {
        match self {
            PocketValue::Null => "null",
            PocketValue::Bool(_) => "bool",
            PocketValue::Int(_) => "int",
            PocketValue::Float(_) => "float",
            PocketValue::String(_) => "string",
            PocketValue::Array(_) => "array",
            PocketValue::Object(_) => "object",
            PocketValue::ObjectId(_) => "objectId",
            PocketValue::Binary(_) => "binary",
            PocketValue::DateTime(_) => "date",
            PocketValue::Regex(_, _) => "regex",
            PocketValue::Decimal128(_) => "decimal128",
        }
    }

    /// Returns true if the value is Null.
    pub fn is_null(&self) -> bool {
        matches!(self, PocketValue::Null)
    }

    /// Returns true if the value is a number (Int or Float).
    pub fn is_number(&self) -> bool {
        matches!(self, PocketValue::Int(_) | PocketValue::Float(_))
    }

    /// Attempts to extract an i64 value. Returns None for non-Int types.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            PocketValue::Int(v) => Some(*v),
            PocketValue::Float(v) => Some(*v as i64),
            _ => None,
        }
    }

    /// Attempts to extract an f64 value. Returns None for non-numeric types.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PocketValue::Float(v) => Some(*v),
            PocketValue::Int(v) => Some(*v as f64),
            _ => None,
        }
    }

    /// Attempts to extract a &str. Returns None for non-String types.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            PocketValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// Attempts to extract a bool. Returns None for non-Bool types.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            PocketValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Attempts to extract an ObjectId reference. Returns None for non-ObjectId types.
    pub fn as_object_id(&self) -> Option<&ObjectId> {
        match self {
            PocketValue::ObjectId(id) => Some(id),
            _ => None,
        }
    }

    /// Attempts to extract an array reference. Returns None for non-Array types.
    pub fn as_array(&self) -> Option<&Vec<PocketValue>> {
        match self {
            PocketValue::Array(a) => Some(a),
            _ => None,
        }
    }

    /// Attempts to extract an object reference. Returns None for non-Object types.
    pub fn as_object(&self) -> Option<&HashMap<String, PocketValue>> {
        match self {
            PocketValue::Object(o) => Some(o),
            _ => None,
        }
    }

    /// Attempts to extract a binary reference. Returns None for non-Binary types.
    pub fn as_binary(&self) -> Option<&Vec<u8>> {
        match self {
            PocketValue::Binary(b) => Some(b),
            _ => None,
        }
    }

    /// Creates a DateTime PocketValue from milliseconds since epoch.
    pub fn datetime(millis: i64) -> Self {
        PocketValue::DateTime(millis)
    }

    /// Creates a Regex PocketValue.
    pub fn regex(pattern: &str, options: &str) -> Self {
        PocketValue::Regex(pattern.to_string(), options.to_string())
    }

    /// Creates a Decimal128 PocketValue.
    pub fn decimal128(s: &str) -> Self {
        PocketValue::Decimal128(s.to_string())
    }

    /// Returns the datetime millis if this is a DateTime.
    pub fn as_datetime(&self) -> Option<i64> {
        if let PocketValue::DateTime(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    /// Returns the regex pattern and options if this is a Regex.
    pub fn as_regex(&self) -> Option<(&str, &str)> {
        if let PocketValue::Regex(p, o) = self {
            Some((p, o))
        } else {
            None
        }
    }

    /// Returns the decimal string if this is a Decimal128.
    pub fn as_decimal128(&self) -> Option<&str> {
        if let PocketValue::Decimal128(s) = self {
            Some(s)
        } else {
            None
        }
    }

    /// Compares two PocketValues for ordering.
    /// Returns Some(Ordering) if both values are comparable, None if types are incompatible.
    pub fn partial_cmp_values(a: &PocketValue, b: &PocketValue) -> Option<Ordering> {
        match (a, b) {
            (PocketValue::Null, PocketValue::Null) => Some(Ordering::Equal),
            (PocketValue::Null, _) => Some(Ordering::Less),
            (_, PocketValue::Null) => Some(Ordering::Greater),

            (PocketValue::Bool(a), PocketValue::Bool(b)) => Some(a.cmp(b)),
            (PocketValue::Bool(_), _) => Some(Ordering::Less),
            (_, PocketValue::Bool(_)) => Some(Ordering::Greater),

            (PocketValue::Int(a), PocketValue::Int(b)) => Some(a.cmp(b)),
            (PocketValue::Int(a), PocketValue::Float(b)) => Some((*a as f64).partial_cmp(b)?),
            (PocketValue::Int(_), _) => Some(Ordering::Less),
            (_, PocketValue::Int(_)) => Some(Ordering::Greater),

            (PocketValue::Float(a), PocketValue::Float(b)) => Some(a.partial_cmp(b)?),
            (PocketValue::Float(_), _) => Some(Ordering::Less),
            (_, PocketValue::Float(_)) => Some(Ordering::Greater),

            (PocketValue::String(a), PocketValue::String(b)) => Some(a.cmp(b)),
            (PocketValue::String(_), _) => Some(Ordering::Less),
            (_, PocketValue::String(_)) => Some(Ordering::Greater),

            (PocketValue::Array(a), PocketValue::Array(b)) => {
                for (x, y) in a.iter().zip(b.iter()) {
                    match Self::partial_cmp_values(x, y) {
                        Some(Ordering::Equal) => continue,
                        other => return other,
                    }
                }
                Some(a.len().cmp(&b.len()))
            }
            (PocketValue::Array(_), _) => Some(Ordering::Less),
            (_, PocketValue::Array(_)) => Some(Ordering::Greater),

            (PocketValue::Object(a), PocketValue::Object(b)) => {
                let mut a_keys: Vec<&String> = a.keys().collect();
                let mut b_keys: Vec<&String> = b.keys().collect();
                a_keys.sort();
                b_keys.sort();
                for (ak, bk) in a_keys.iter().zip(b_keys.iter()) {
                    match ak.cmp(bk) {
                        Ordering::Equal => {}
                        other => return Some(other),
                    }
                }
                if a_keys.len() > b_keys.len() {
                    return Some(Ordering::Greater);
                }
                if b_keys.len() > a_keys.len() {
                    return Some(Ordering::Less);
                }
                Some(Ordering::Equal)
            }
            (PocketValue::Object(_), _) => Some(Ordering::Less),
            (_, PocketValue::Object(_)) => Some(Ordering::Greater),

            (PocketValue::ObjectId(a), PocketValue::ObjectId(b)) => Some(a.cmp(b)),
            (PocketValue::ObjectId(_), _) => Some(Ordering::Less),
            (_, PocketValue::ObjectId(_)) => Some(Ordering::Greater),

            (PocketValue::Binary(a), PocketValue::Binary(b)) => Some(a.cmp(b)),
            (PocketValue::Binary(_), _) => Some(Ordering::Less),
            (_, PocketValue::Binary(_)) => Some(Ordering::Greater),

            (PocketValue::DateTime(a), PocketValue::DateTime(b)) => Some(a.cmp(b)),
            (PocketValue::DateTime(_), _) => Some(Ordering::Less),
            (_, PocketValue::DateTime(_)) => Some(Ordering::Greater),

            (PocketValue::Regex(a, _), PocketValue::Regex(b, _)) => Some(a.cmp(b)),
            (PocketValue::Regex(..), _) => Some(Ordering::Less),
            (_, PocketValue::Regex(..)) => Some(Ordering::Greater),

            (PocketValue::Decimal128(a), PocketValue::Decimal128(b)) => Some(a.cmp(b)),
        }
    }
}

impl PartialOrd for PocketValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PocketValue {
    fn cmp(&self, other: &Self) -> Ordering {
        Self::partial_cmp_values(self, other).unwrap_or(Ordering::Equal)
    }
}

impl Eq for PocketValue {}

impl std::hash::Hash for PocketValue {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            PocketValue::Null => {}
            PocketValue::Bool(b) => b.hash(state),
            PocketValue::Int(v) => v.hash(state),
            PocketValue::Float(v) => v.to_bits().hash(state),
            PocketValue::String(s) => s.hash(state),
            PocketValue::Array(arr) => {
                for v in arr {
                    v.hash(state);
                }
            }
            PocketValue::Object(map) => {
                let mut pairs: Vec<_> = map.iter().collect();
                pairs.sort_by_key(|(k, _)| (*k).clone());
                for (k, v) in pairs {
                    k.hash(state);
                    v.hash(state);
                }
            }
            PocketValue::ObjectId(id) => id.hash(state),
            PocketValue::Binary(b) => b.hash(state),
            PocketValue::DateTime(v) => v.hash(state),
            PocketValue::Regex(p, o) => {
                p.hash(state);
                o.hash(state);
            }
            PocketValue::Decimal128(s) => s.hash(state),
        }
    }
}

impl fmt::Display for PocketValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PocketValue::Null => write!(f, "null"),
            PocketValue::Bool(b) => write!(f, "{b}"),
            PocketValue::Int(v) => write!(f, "{v}"),
            PocketValue::Float(v) => write!(f, "{v}"),
            PocketValue::String(s) => write!(f, "\"{s}\""),
            PocketValue::Array(arr) => {
                write!(f, "[")?;
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{v}")?;
                }
                write!(f, "]")
            }
            PocketValue::Object(obj) => {
                write!(f, "{{")?;
                for (i, (k, v)) in obj.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "\"{k}\": {v}")?;
                }
                write!(f, "}}")
            }
            PocketValue::ObjectId(id) => write!(f, "ObjectId(\"{id}\")"),
            PocketValue::Binary(b) => write!(f, "Binary({} bytes)", b.len()),
            PocketValue::DateTime(v) => write!(f, "DateTime({v})"),
            PocketValue::Regex(p, o) => write!(f, "Regex(\"{p}\", \"{o}\")"),
            PocketValue::Decimal128(s) => write!(f, "Decimal128(\"{s}\")"),
        }
    }
}

/// Convert from serde_json::Value to PocketValue.
impl From<serde_json::Value> for PocketValue {
    fn from(val: serde_json::Value) -> Self {
        match val {
            serde_json::Value::Null => PocketValue::Null,
            serde_json::Value::Bool(b) => PocketValue::Bool(b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    PocketValue::Int(i)
                } else if let Some(f) = n.as_f64() {
                    PocketValue::Float(f)
                } else {
                    PocketValue::Null
                }
            }
            serde_json::Value::String(s) => PocketValue::String(s),
            serde_json::Value::Array(arr) => {
                PocketValue::Array(arr.into_iter().map(PocketValue::from).collect())
            }
            serde_json::Value::Object(map) => {
                if let Some(val) = map.get("$date")
                    && let Some(millis) = val.as_i64()
                {
                    return PocketValue::DateTime(millis);
                }
                if let Some(val) = map.get("$oid")
                    && let Some(s) = val.as_str()
                    && let Ok(id) = crate::document::ObjectId::from_hex(s)
                {
                    return PocketValue::ObjectId(id);
                }
                if let Some(pattern) = map.get("$regex") {
                    let options = map
                        .get("$options")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    return PocketValue::Regex(pattern.as_str().unwrap_or("").to_string(), options);
                }
                if let Some(val) = map.get("$numberDecimal")
                    && let Some(s) = val.as_str()
                {
                    return PocketValue::Decimal128(s.to_string());
                }
                PocketValue::Object(
                    map.into_iter()
                        .map(|(k, v)| (k, PocketValue::from(v)))
                        .collect(),
                )
            }
        }
    }
}

/// Convert from &str to PocketValue.
impl From<&str> for PocketValue {
    fn from(s: &str) -> Self {
        PocketValue::String(s.to_string())
    }
}

/// Convert from String to PocketValue.
impl From<String> for PocketValue {
    fn from(s: String) -> Self {
        PocketValue::String(s)
    }
}

/// Convert from i32 to PocketValue.
impl From<i32> for PocketValue {
    fn from(i: i32) -> Self {
        PocketValue::Int(i as i64)
    }
}

/// Convert from i64 to PocketValue.
impl From<i64> for PocketValue {
    fn from(i: i64) -> Self {
        PocketValue::Int(i)
    }
}

/// Convert from u32 to PocketValue.
impl From<u32> for PocketValue {
    fn from(i: u32) -> Self {
        PocketValue::Int(i as i64)
    }
}

/// Convert from u64 to PocketValue.
impl From<u64> for PocketValue {
    fn from(i: u64) -> Self {
        PocketValue::Int(i as i64)
    }
}

/// Convert from f64 to PocketValue.
impl From<f64> for PocketValue {
    fn from(f: f64) -> Self {
        PocketValue::Float(f)
    }
}

/// Convert from bool to PocketValue.
impl From<bool> for PocketValue {
    fn from(b: bool) -> Self {
        PocketValue::Bool(b)
    }
}

/// Convert from PocketValue to serde_json::Value.
impl From<PocketValue> for serde_json::Value {
    fn from(val: PocketValue) -> Self {
        match val {
            PocketValue::Null => serde_json::Value::Null,
            PocketValue::Bool(b) => serde_json::Value::Bool(b),
            PocketValue::Int(i) => serde_json::json!(i),
            PocketValue::Float(f) => serde_json::json!(f),
            PocketValue::String(s) => serde_json::Value::String(s),
            PocketValue::Array(arr) => {
                serde_json::Value::Array(arr.into_iter().map(serde_json::Value::from).collect())
            }
            PocketValue::Object(obj) => serde_json::Value::Object(
                obj.into_iter()
                    .map(|(k, v)| (k, serde_json::Value::from(v)))
                    .collect(),
            ),
            PocketValue::ObjectId(id) => serde_json::json!({ "$oid": id.to_hex() }),
            PocketValue::Binary(b) => serde_json::json!({ "$binary": base64_encode(&b) }),
            PocketValue::DateTime(v) => serde_json::json!({ "$date": v }),
            PocketValue::Regex(p, o) => serde_json::json!({ "$regex": p, "$options": o }),
            PocketValue::Decimal128(s) => serde_json::json!({ "$numberDecimal": s }),
        }
    }
}

/// Simple base64 encoding for binary values in JSON conversion.
fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(CHARS[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pocket_value_display() {
        assert_eq!(PocketValue::Null.to_string(), "null");
        assert_eq!(PocketValue::Bool(true).to_string(), "true");
        assert_eq!(PocketValue::Int(42).to_string(), "42");
        assert_eq!(
            PocketValue::String("hello".to_string()).to_string(),
            "\"hello\""
        );
    }

    #[test]
    fn test_type_name() {
        assert_eq!(PocketValue::Null.type_name(), "null");
        assert_eq!(PocketValue::Bool(false).type_name(), "bool");
        assert_eq!(PocketValue::Int(0).type_name(), "int");
        assert_eq!(PocketValue::Float(0.0).type_name(), "float");
        assert_eq!(PocketValue::String(String::new()).type_name(), "string");
        assert_eq!(PocketValue::Array(vec![]).type_name(), "array");
        assert_eq!(PocketValue::Object(HashMap::new()).type_name(), "object");
    }

    #[test]
    fn test_as_i64() {
        assert_eq!(PocketValue::Int(42).as_i64(), Some(42));
        assert_eq!(PocketValue::Float(3.7).as_i64(), Some(3));
        assert_eq!(PocketValue::String("x".to_string()).as_i64(), None);
    }

    #[test]
    fn test_as_f64() {
        assert_eq!(PocketValue::Float(2.71).as_f64(), Some(2.71));
        assert_eq!(PocketValue::Int(5).as_f64(), Some(5.0));
    }

    #[test]
    fn test_ordering() {
        let values = [
            PocketValue::Null,
            PocketValue::Bool(false),
            PocketValue::Int(1),
            PocketValue::Float(2.0),
            PocketValue::String("a".to_string()),
        ];
        for i in 0..values.len() {
            for j in i + 1..values.len() {
                assert!(
                    PocketValue::partial_cmp_values(&values[i], &values[j])
                        == Some(std::cmp::Ordering::Less),
                    "{:?} should be less than {:?}",
                    values[i],
                    values[j]
                );
            }
        }
    }

    #[test]
    fn test_json_roundtrip() {
        let pv = PocketValue::Object({
            let mut m = HashMap::new();
            m.insert("name".to_string(), PocketValue::String("test".to_string()));
            m.insert("age".to_string(), PocketValue::Int(25));
            m.insert("active".to_string(), PocketValue::Bool(true));
            m.insert(
                "tags".to_string(),
                PocketValue::Array(vec![
                    PocketValue::String("rust".to_string()),
                    PocketValue::String("db".to_string()),
                ]),
            );
            m
        });

        let json: serde_json::Value = pv.clone().into();
        let back: PocketValue = json.into();
        assert_eq!(pv, back);
    }

    #[test]
    fn test_base64_encode() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
    }

    #[test]
    fn test_datetime_type() {
        let dt = PocketValue::DateTime(1700000000000);
        assert_eq!(dt.type_name(), "date");
        assert_eq!(dt.as_datetime(), Some(1700000000000));
        assert!(dt.as_i64().is_none());
    }

    #[test]
    fn test_regex_type() {
        let re = PocketValue::Regex("^abc$".to_string(), "i".to_string());
        assert_eq!(re.type_name(), "regex");
        assert_eq!(re.as_regex(), Some(("^abc$", "i")));
    }

    #[test]
    fn test_decimal128_type() {
        let d = PocketValue::Decimal128("123.456".to_string());
        assert_eq!(d.type_name(), "decimal128");
        assert_eq!(d.as_decimal128(), Some("123.456"));
    }

    #[test]
    fn test_datetime_ordering() {
        let a = PocketValue::DateTime(100);
        let b = PocketValue::DateTime(200);
        assert!(a < b);
        assert!(b > a);
    }

    #[test]
    fn test_regex_ordering() {
        let a = PocketValue::Regex("a".to_string(), String::new());
        let b = PocketValue::Regex("b".to_string(), String::new());
        assert!(a < b);
    }

    #[test]
    fn test_decimal128_ordering() {
        let a = PocketValue::Decimal128("1".to_string());
        let b = PocketValue::Decimal128("2".to_string());
        assert!(a < b);
    }

    #[test]
    fn test_datetime_json_roundtrip() {
        let pv = PocketValue::DateTime(1700000000000);
        let json: serde_json::Value = pv.clone().into();
        assert_eq!(json, serde_json::json!({ "$date": 1700000000000_i64 }));
        let back: PocketValue = json.into();
        assert_eq!(pv, back);
    }

    #[test]
    fn test_regex_json_roundtrip() {
        let pv = PocketValue::Regex("^test$".to_string(), "gi".to_string());
        let json: serde_json::Value = pv.clone().into();
        let back: PocketValue = json.into();
        assert_eq!(pv, back);
    }

    #[test]
    fn test_decimal128_json_roundtrip() {
        let pv = PocketValue::Decimal128("99.99".to_string());
        let json: serde_json::Value = pv.clone().into();
        let back: PocketValue = json.into();
        assert_eq!(pv, back);
    }

    #[test]
    fn test_convenience_constructors() {
        let dt = PocketValue::datetime(12345);
        assert_eq!(dt.as_datetime(), Some(12345));

        let re = PocketValue::regex("foo", "g");
        assert_eq!(re.as_regex(), Some(("foo", "g")));

        let d = PocketValue::decimal128("1.23");
        assert_eq!(d.as_decimal128(), Some("1.23"));
    }

    #[test]
    fn test_display_new_types() {
        let dt = PocketValue::DateTime(1700000000000);
        assert_eq!(dt.to_string(), "DateTime(1700000000000)");

        let re = PocketValue::Regex("abc".to_string(), "i".to_string());
        assert_eq!(re.to_string(), "Regex(\"abc\", \"i\")");

        let d = PocketValue::Decimal128("123.45".to_string());
        assert_eq!(d.to_string(), "Decimal128(\"123.45\")");
    }
}

use std::iter::FromIterator;
use std::str::FromStr;

use toml_datetime::*;

use crate::key::Key;
use crate::parser;
use crate::repr::{Decor, Formatted};
use crate::{Array, InlineTable, InternalString, RawString};

/// Representation of a TOML Value (as part of a Key/Value Pair).
#[derive(Debug, Clone)]
pub enum Value {
    /// A string value.
    String(Formatted<String>),
    /// A 64-bit integer value.
    Integer(Formatted<i64>),
    /// A 64-bit float value.
    Float(Formatted<f64>),
    /// A boolean value.
    Boolean(Formatted<bool>),
    /// An RFC 3339 formatted date-time with offset.
    Datetime(Formatted<Datetime>),
    /// An inline array of values.
    Array(Array),
    /// An inline table of key/value pairs.
    InlineTable(InlineTable),
}

/// Downcasting
impl Value {
    /// Text description of value type
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::String(..) => "string",
            Value::Integer(..) => "integer",
            Value::Float(..) => "float",
            Value::Boolean(..) => "boolean",
            Value::Datetime(..) => "datetime",
            Value::Array(..) => "array",
            Value::InlineTable(..) => "inline table",
        }
    }

    /// Casts `self` to str.
    pub fn as_str(&self) -> Option<&str> {
        match *self {
            Value::String(ref value) => Some(value.value()),
            _ => None,
        }
    }

    /// Returns true iff `self` is a string.
    pub fn is_str(&self) -> bool {
        self.as_str().is_some()
    }

    /// Casts `self` to integer.
    pub fn as_integer(&self) -> Option<i64> {
        match *self {
            Value::Integer(ref value) => Some(*value.value()),
            _ => None,
        }
    }

    /// Returns true iff `self` is an integer.
    pub fn is_integer(&self) -> bool {
        self.as_integer().is_some()
    }

    /// Casts `self` to float.
    pub fn as_float(&self) -> Option<f64> {
        match *self {
            Value::Float(ref value) => Some(*value.value()),
            _ => None,
        }
    }

    /// Returns true iff `self` is a float.
    pub fn is_float(&self) -> bool {
        self.as_float().is_some()
    }

    /// Casts `self` to boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match *self {
            Value::Boolean(ref value) => Some(*value.value()),
            _ => None,
        }
    }

    /// Returns true iff `self` is a boolean.
    pub fn is_bool(&self) -> bool {
        self.as_bool().is_some()
    }

    /// Casts `self` to date-time.
    pub fn as_datetime(&self) -> Option<&Datetime> {
        match *self {
            Value::Datetime(ref value) => Some(value.value()),
            _ => None,
        }
    }

    /// Returns true iff `self` is a date-time.
    pub fn is_datetime(&self) -> bool {
        self.as_datetime().is_some()
    }

    /// Casts `self` to array.
    pub fn as_array(&self) -> Option<&Array> {
        match *self {
            Value::Array(ref value) => Some(value),
            _ => None,
        }
    }

    /// Casts `self` to mutable array.
    pub fn as_array_mut(&mut self) -> Option<&mut Array> {
        match *self {
            Value::Array(ref mut value) => Some(value),
            _ => None,
        }
    }

    /// Returns true iff `self` is an array.
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }

    /// Casts `self` to inline table.
    pub fn as_inline_table(&self) -> Option<&InlineTable> {
        match *self {
            Value::InlineTable(ref value) => Some(value),
            _ => None,
        }
    }

    /// Casts `self` to mutable inline table.
    pub fn as_inline_table_mut(&mut self) -> Option<&mut InlineTable> {
        match *self {
            Value::InlineTable(ref mut value) => Some(value),
            _ => None,
        }
    }

    /// Returns true iff `self` is an inline table.
    pub fn is_inline_table(&self) -> bool {
        self.as_inline_table().is_some()
    }
}

impl Value {
    /// Get the decoration of the value.
    /// # Example
    /// ```rust
    /// let v = toml_edit::Value::from(true);
    /// assert_eq!(v.decor().suffix(), None);
    ///```
    pub fn decor_mut(&mut self) -> &mut Decor {
        match self {
            Value::String(f) => f.decor_mut(),
            Value::Integer(f) => f.decor_mut(),
            Value::Float(f) => f.decor_mut(),
            Value::Boolean(f) => f.decor_mut(),
            Value::Datetime(f) => f.decor_mut(),
            Value::Array(a) => a.decor_mut(),
            Value::InlineTable(t) => t.decor_mut(),
        }
    }

    /// Get the decoration of the value.
    /// # Example
    /// ```rust
    /// let v = toml_edit::Value::from(true);
    /// assert_eq!(v.decor().suffix(), None);
    ///```
    pub fn decor(&self) -> &Decor {
        match *self {
            Value::String(ref f) => f.decor(),
            Value::Integer(ref f) => f.decor(),
            Value::Float(ref f) => f.decor(),
            Value::Boolean(ref f) => f.decor(),
            Value::Datetime(ref f) => f.decor(),
            Value::Array(ref a) => a.decor(),
            Value::InlineTable(ref t) => t.decor(),
        }
    }

    /// Sets the prefix and the suffix for value.
    /// # Example
    /// ```rust
    /// let mut v = toml_edit::Value::from(42);
    /// assert_eq!(&v.to_string(), "42");
    /// let d = v.decorated(" ", " ");
    /// assert_eq!(&d.to_string(), " 42 ");
    /// ```
    pub fn decorated(mut self, prefix: impl Into<RawString>, suffix: impl Into<RawString>) -> Self {
        self.decorate(prefix, suffix);
        self
    }

    pub(crate) fn decorate(&mut self, prefix: impl Into<RawString>, suffix: impl Into<RawString>) {
        let decor = self.decor_mut();
        *decor = Decor::new(prefix, suffix);
    }

    /// Returns the location within the original document
    pub(crate) fn span(&self) -> Option<std::ops::Range<usize>> {
        match self {
            Value::String(f) => f.span(),
            Value::Integer(f) => f.span(),
            Value::Float(f) => f.span(),
            Value::Boolean(f) => f.span(),
            Value::Datetime(f) => f.span(),
            Value::Array(a) => a.span(),
            Value::InlineTable(t) => t.span(),
        }
    }

    pub(crate) fn despan(&mut self, input: &str) {
        match self {
            Value::String(f) => f.despan(input),
            Value::Integer(f) => f.despan(input),
            Value::Float(f) => f.despan(input),
            Value::Boolean(f) => f.despan(input),
            Value::Datetime(f) => f.despan(input),
            Value::Array(a) => a.despan(input),
            Value::InlineTable(t) => t.despan(input),
        }
    }
}

impl FromStr for Value {
    type Err = crate::TomlError;

    /// Parses a value from a &str
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parser::parse_value(s)
    }
}

impl<'b> From<&'b Value> for Value {
    fn from(s: &'b Value) -> Self {
        s.clone()
    }
}

impl<'b> From<&'b str> for Value {
    fn from(s: &'b str) -> Self {
        s.to_owned().into()
    }
}

impl<'b> From<&'b String> for Value {
    fn from(s: &'b String) -> Self {
        s.to_owned().into()
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(Formatted::new(s))
    }
}

impl<'b> From<&'b InternalString> for Value {
    fn from(s: &'b InternalString) -> Self {
        s.as_str().into()
    }
}

impl From<InternalString> for Value {
    fn from(s: InternalString) -> Self {
        s.as_str().into()
    }
}

impl From<i64> for Value {
    fn from(i: i64) -> Self {
        Value::Integer(Formatted::new(i))
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Value::Float(Formatted::new(f))
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Boolean(Formatted::new(b))
    }
}

impl From<Datetime> for Value {
    fn from(d: Datetime) -> Self {
        Value::Datetime(Formatted::new(d))
    }
}

impl From<Date> for Value {
    fn from(d: Date) -> Self {
        let d: Datetime = d.into();
        d.into()
    }
}

impl From<Time> for Value {
    fn from(d: Time) -> Self {
        let d: Datetime = d.into();
        d.into()
    }
}

impl From<Array> for Value {
    fn from(array: Array) -> Self {
        Value::Array(array)
    }
}

impl From<InlineTable> for Value {
    fn from(table: InlineTable) -> Self {
        Value::InlineTable(table)
    }
}

impl<V: Into<Value>> FromIterator<V> for Value {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = V>,
    {
        let array: Array = iter.into_iter().collect();
        Value::Array(array)
    }
}

impl<K: Into<Key>, V: Into<Value>> FromIterator<(K, V)> for Value {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
    {
        let table: InlineTable = iter.into_iter().collect();
        Value::InlineTable(table)
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::encode::Encode::encode(self, f, None, ("", ""))
    }
}

// `key1 = value1`
pub(crate) const DEFAULT_VALUE_DECOR: (&str, &str) = (" ", "");
// `{ key = value }`
pub(crate) const DEFAULT_TRAILING_VALUE_DECOR: (&str, &str) = (" ", " ");
// `[value1, value2]`
pub(crate) const DEFAULT_LEADING_VALUE_DECOR: (&str, &str) = ("", "");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_iter_formatting() {
        let features = vec!["node".to_owned(), "mouth".to_owned()];
        let features: Value = features.iter().cloned().collect();
        assert_eq!(features.to_string(), r#"["node", "mouth"]"#);
    }
}
#[cfg(test)]
mod tests_rug_20 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("example").unwrap();

        assert_eq!(p0.as_str(), Some("example"));
        
        let p1: Value = Value::from(true);
        assert_eq!(p1.as_str(), None);

        let p2: Value = Value::from(42);
        assert_eq!(p2.as_str(), None);

        let p3: Value = Value::from(3.14);
        assert_eq!(p3.as_str(), None);
    }
}#[cfg(test)]
mod tests_rug_21 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("example").unwrap();

        assert!(p0.is_str());
    }
}#[cfg(test)]
mod tests_rug_22 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(123i64);

        assert_eq!(p0.as_integer(), Some(123));
        
        let p1: Value = Value::from("not an integer");
        assert_eq!(p1.as_integer(), None);
    }
}#[cfg(test)]
mod tests_rug_23 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(42);

        assert!(p0.is_integer());
        
        let p1: Value = Value::from_str("not an integer").unwrap();
        assert!(!p1.is_integer());

        let p2: Value = Value::from(3.14);
        assert!(!p2.is_integer());
    }
}#[cfg(test)]
mod tests_rug_24 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(3.14);

        assert_eq!(p0.as_float(), Some(3.14));
        
        let p1: Value = Value::from("not a float");
        assert_eq!(p1.as_float(), None);
        
        let p2: Value = Value::from(42);
        assert_eq!(p2.as_float(), None);
    }
}#[cfg(test)]
mod tests_rug_25 {
    use super::*;
    use crate::value::Value;
    use serde::de;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("3.14").unwrap();

        assert!(p0.is_float());
    }
}#[cfg(test)]
mod tests_rug_26 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(true);

        assert_eq!(p0.as_bool(), Some(true));

        let mut p1: Value = Value::from(false);

        assert_eq!(p1.as_bool(), Some(false));

        let mut p2: Value = Value::from_str("string").unwrap();

        assert_eq!(p2.as_bool(), None);

        let mut p3: Value = Value::from(42);

        assert_eq!(p3.as_bool(), None);
    }
}#[cfg(test)]
mod tests_rug_27 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_is_bool() {
        let mut p0: Value = Value::from(true);

        assert!(p0.is_bool());

        let p1: Value = Value::from(false);
        assert!(p1.is_bool());

        let p2: Value = Value::from(42);
        assert!(!p2.is_bool());

        let p3: Value = Value::from_str("hello").unwrap();
        assert!(!p3.is_bool());
    }
}#[cfg(test)]
mod tests_rug_28 {
    use super::*;
    use crate::value::{Datetime, Value};

    #[test]
    fn test_rug() {
        let datetime_str = "1979-05-27T07:32:00Z";
        let p0: Value = Value::from_str(datetime_str).unwrap();

        assert!(p0.as_datetime().is_some());
        assert_eq!(p0.as_datetime().unwrap().to_string(), datetime_str);
    }
}#[cfg(test)]
mod tests_rug_29 {
    use super::*;
    use crate::value::Value;
    use serde::{Deserialize, de};

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("1979-05-27T07:32:00Z").unwrap();

        assert!(p0.is_datetime());
    }
}#[cfg(test)]
mod tests_rug_32 {
    use super::*;
    use crate::value::Value;
    use serde::Deserialize;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("[1, 2, 3]").unwrap();

        assert!(p0.is_array());

        let p1: Value = Value::from_str("42").unwrap();
        assert!(!p1.is_array());

        let p2: Value = Value::from_str("{ key = \"value\" }").unwrap();
        assert!(!p2.is_array());
    }
}#[cfg(test)]
mod tests_rug_35 {
    use super::*;
    use crate::Value;

    #[test]
    fn test_rug() {
        let p0: i64 = 42;

        <Value as std::convert::From<i64>>::from(p0);
    }
}#[cfg(test)]
mod tests_rug_955 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("example").unwrap();

        assert_eq!(p0.as_str(), Some("example"));
    }
}#[cfg(test)]
mod tests_rug_956 {
    use super::*;
    use crate::value;
    
    #[test]
    fn test_is_str() {
        let mut p0: value::Value = value::Value::from_str("example").unwrap();

        assert!(p0.is_str());
    }

    #[test]
    fn test_is_not_str() {
        let mut p0: value::Value = value::Value::from(123);

        assert!(!p0.is_str());
    }
}#[cfg(test)]
mod tests_rug_957 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(123i64);

        assert_eq!(p0.as_integer(), Some(123));

        let p1: Value = Value::from_str("string").unwrap();
        assert_eq!(p1.as_integer(), None);
    }
}#[cfg(test)]
mod tests_rug_958 {
    use super::*;
    use crate::value;
    use serde::de;

    #[test]
    fn test_rug() {
        let mut p0: value::Value = value::Value::from(42);

        assert!(<value::Value>::is_integer(&p0));
    }
}#[cfg(test)]
mod tests_rug_959 {
    use super::*;
    use crate::value;

    #[test]
    fn test_rug() {
        let p0: value::Value = value::Value::from(3.14);

        assert_eq!(p0.as_float(), Some(3.14));
    }
}#[cfg(test)]
mod tests_rug_960 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(3.14);

        assert_eq!(<Value>::is_float(&p0), true);
    }
}#[cfg(test)]
mod tests_rug_961 {
    use super::*;
    use crate::value;

    #[test]
    fn test_rug() {
        let mut p0: value::Value = value::Value::from(true);

        assert_eq!(p0.as_bool(), Some(true));

        let p1: value::Value = value::Value::from(false);
        assert_eq!(p1.as_bool(), Some(false));

        let p2: value::Value = value::Value::from(42);
        assert_eq!(p2.as_bool(), None);

        let p3: value::Value = value::Value::from("string");
        assert_eq!(p3.as_bool(), None);
    }
}#[cfg(test)]
mod tests_rug_962 {
    use super::*;
    use crate::value::Value;
    use crate::Document;

    #[test]
    fn test_is_bool() {
        let mut p0: Value = Value::from(true);

        assert!(<Value>::is_bool(&p0));

        p0 = Value::from(false);
        assert!(<Value>::is_bool(&p0));

        p0 = Value::from("string");
        assert!(!<Value>::is_bool(&p0));

        p0 = Value::from(123);
        assert!(!<Value>::is_bool(&p0));
    }
}#[cfg(test)]
mod tests_rug_963 {
    use super::*;
    use crate::value::Value;
    use std::str::FromStr;

    #[test]
    fn test_rug() {
        let datetime_str = "1979-05-27T07:32:00";
        let p0: Value = Value::from_str(datetime_str).unwrap();

        assert!(p0.as_datetime().is_some());
        assert_eq!(p0.as_datetime().unwrap().to_string(), datetime_str);
    }

    #[test]
    fn test_non_datetime() {
        let non_datetime_str = "not-a-datetime";
        let p1: Value = Value::from_str(non_datetime_str).unwrap();

        assert!(p1.as_datetime().is_none());
    }
}#[cfg(test)]
mod tests_rug_964 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("1979-05-27T07:32:00Z").unwrap();

        assert!(p0.is_datetime());
    }

    #[test]
    fn test_not_datetime() {
        let mut p0: Value = Value::from_str("not a datetime").unwrap();

        assert!(!p0.is_datetime());
    }
}#[cfg(test)]
mod tests_rug_965 {
    use super::*;
    use crate::value::{Value, Array};

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::Array(Array::new());

        assert!(<Value>::as_array(&p0).is_some());
        
        let non_array_value: Value = Value::from_str("string").unwrap();
        assert!(<Value>::as_array(&non_array_value).is_none());
    }
}#[cfg(test)]
mod tests_rug_966 {
    use super::*;
    use crate::{value::Value, Array};

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::Array(Array::new());

        assert!(<Value>::as_array_mut(&mut p0).is_some());
    }
}#[cfg(test)]
mod tests_rug_968 {
    use super::*;
    use crate::{value, InlineTable};

    #[test]
    fn test_rug() {
        let mut p0: value::Value = value::Value::InlineTable(InlineTable::default());

        assert!(p0.as_inline_table().is_some());
    }

    #[test]
    fn test_not_inline_table() {
        let p0: value::Value = value::Value::from("not an inline table");

        assert!(p0.as_inline_table().is_none());
    }
}#[cfg(test)]
mod tests_rug_969 {
    use super::*;
    use crate::value::Value;
    use crate::InlineTable;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::InlineTable(InlineTable::default());

        assert!(p0.as_inline_table_mut().is_some());
    }

    #[test]
    fn test_rug_not_inline_table() {
        let mut p0: Value = Value::from("string value");

        assert!(p0.as_inline_table_mut().is_none());
    }
}#[cfg(test)]
mod tests_rug_970 {
    use super::*;
    use crate::value::{Key, Value};

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("{ key = 'value' }").unwrap();

        assert!(<Value>::is_inline_table(&p0));
    }
}#[cfg(test)]
mod tests_rug_971 {
    use super::*;
    use crate::value::Value;

    #[test]
    fn test_decor_mut() {
        let mut p0: Value = Value::from(true);

        <Value>::decor_mut(&mut p0);
    }
}#[cfg(test)]
mod tests_rug_972 {
    use super::*;
    use crate::value::{Value, Decor};
    use crate::de;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from(true);

        <Value>::decor(&p0);
    }
}#[cfg(test)]
mod tests_rug_973 {
    use super::*;
    use crate::{value, RawString};

    #[test]
    fn test_decorated() {
        let mut p0: value::Value = value::Value::from(42);
        let p1: &str = " ";
        let p2: &str = " ";

        let decorated_value = p0.decorated(p1, p2);
        assert_eq!(&decorated_value.to_string(), " 42 ");
    }
}#[cfg(test)]
mod tests_rug_975 {
    use super::*;
    use crate::{value::Value, InlineTable, Array};

    #[test]
    fn test_span() {
        let mut p0: Value = Value::from_str("\"example\"").unwrap();

        assert_eq!(p0.span(), Some(0..9));

        p0 = Value::from_str("42").unwrap();
        assert_eq!(p0.span(), Some(0..2));

        p0 = Value::from_str("3.14").unwrap();
        assert_eq!(p0.span(), Some(0..4));

        p0 = Value::from_str("true").unwrap();
        assert_eq!(p0.span(), Some(0..4));

        p0 = Value::from_str("1979-05-27T07:32:00").unwrap();
        assert_eq!(p0.span(), Some(0..20));

        let mut arr = Array::new();
        arr.push(Value::from_str("\"item1\"").unwrap());
        p0 = Value::Array(arr);
        assert_eq!(p0.span(), Some(0..9));

        let mut tbl = InlineTable::new();
        tbl.insert("key", Value::from_str("\"value\"").unwrap());
        p0 = Value::InlineTable(tbl);
        assert_eq!(p0.span(), Some(0..14));
    }
}#[cfg(test)]
mod tests_rug_976 {
    use super::*;
    use crate::value::Value;
    use serde::de;

    #[test]
    fn test_despan() {
        let mut p0: Value = Value::from_str("example_string").unwrap();
        let p1: &str = "input_string";

        <Value>::despan(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_978 {
    use super::*;
    use crate::value::Value;
    use std::convert::From;

    #[test]
    fn test_rug() {
        let mut p0: Value = Value::from_str("42").unwrap();

        <Value>::from(&p0);
    }
}#[cfg(test)]
mod tests_rug_991 {
    use super::*;
    use crate::value::Value;
    use crate::inline_table::InlineTable;
    use std::convert::From;

    #[test]
    fn test_rug() {
        let mut p0: InlineTable = InlineTable::new();

        <Value>::from(p0);
    }
}
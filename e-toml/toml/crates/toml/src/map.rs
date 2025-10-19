// Copyright 2017 Serde Developers
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! A map of `String` to [Value].
//!
//! By default the map is backed by a [`BTreeMap`]. Enable the `preserve_order`
//! feature of toml-rs to use [`IndexMap`] instead.
//!
//! [`BTreeMap`]: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html
//! [`IndexMap`]: https://docs.rs/indexmap

use crate::value::Value;
use serde::{de, ser};
use std::borrow::Borrow;
use std::fmt::{self, Debug};
use std::hash::Hash;
use std::iter::FromIterator;
use std::ops;

#[cfg(not(feature = "preserve_order"))]
use std::collections::{btree_map, BTreeMap};

#[cfg(feature = "preserve_order")]
use indexmap::{self, IndexMap};

/// Represents a TOML key/value type.
pub struct Map<K, V> {
    map: MapImpl<K, V>,
}

#[cfg(not(feature = "preserve_order"))]
type MapImpl<K, V> = BTreeMap<K, V>;
#[cfg(feature = "preserve_order")]
type MapImpl<K, V> = IndexMap<K, V>;

impl Map<String, Value> {
    /// Makes a new empty Map.
    #[inline]
    pub fn new() -> Self {
        Map {
            map: MapImpl::new(),
        }
    }

    #[cfg(not(feature = "preserve_order"))]
    /// Makes a new empty Map with the given initial capacity.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        // does not support with_capacity
        let _ = capacity;
        Map {
            map: BTreeMap::new(),
        }
    }

    #[cfg(feature = "preserve_order")]
    /// Makes a new empty Map with the given initial capacity.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Map {
            map: IndexMap::with_capacity(capacity),
        }
    }

    /// Clears the map, removing all values.
    #[inline]
    pub fn clear(&mut self) {
        self.map.clear()
    }

    /// Returns a reference to the value corresponding to the key.
    ///
    /// The key may be any borrowed form of the map's key type, but the ordering
    /// on the borrowed form *must* match the ordering on the key type.
    #[inline]
    pub fn get<Q: ?Sized>(&self, key: &Q) -> Option<&Value>
    where
        String: Borrow<Q>,
        Q: Ord + Eq + Hash,
    {
        self.map.get(key)
    }

    /// Returns true if the map contains a value for the specified key.
    ///
    /// The key may be any borrowed form of the map's key type, but the ordering
    /// on the borrowed form *must* match the ordering on the key type.
    #[inline]
    pub fn contains_key<Q: ?Sized>(&self, key: &Q) -> bool
    where
        String: Borrow<Q>,
        Q: Ord + Eq + Hash,
    {
        self.map.contains_key(key)
    }

    /// Returns a mutable reference to the value corresponding to the key.
    ///
    /// The key may be any borrowed form of the map's key type, but the ordering
    /// on the borrowed form *must* match the ordering on the key type.
    #[inline]
    pub fn get_mut<Q: ?Sized>(&mut self, key: &Q) -> Option<&mut Value>
    where
        String: Borrow<Q>,
        Q: Ord + Eq + Hash,
    {
        self.map.get_mut(key)
    }

    /// Inserts a key-value pair into the map.
    ///
    /// If the map did not have this key present, `None` is returned.
    ///
    /// If the map did have this key present, the value is updated, and the old
    /// value is returned. The key is not updated, though; this matters for
    /// types that can be `==` without being identical.
    #[inline]
    pub fn insert(&mut self, k: String, v: Value) -> Option<Value> {
        self.map.insert(k, v)
    }

    /// Removes a key from the map, returning the value at the key if the key
    /// was previously in the map.
    ///
    /// The key may be any borrowed form of the map's key type, but the ordering
    /// on the borrowed form *must* match the ordering on the key type.
    #[inline]
    pub fn remove<Q: ?Sized>(&mut self, key: &Q) -> Option<Value>
    where
        String: Borrow<Q>,
        Q: Ord + Eq + Hash,
    {
        self.map.remove(key)
    }

    /// Gets the given key's corresponding entry in the map for in-place
    /// manipulation.
    pub fn entry<S>(&mut self, key: S) -> Entry<'_>
    where
        S: Into<String>,
    {
        #[cfg(feature = "preserve_order")]
        use indexmap::map::Entry as EntryImpl;
        #[cfg(not(feature = "preserve_order"))]
        use std::collections::btree_map::Entry as EntryImpl;

        match self.map.entry(key.into()) {
            EntryImpl::Vacant(vacant) => Entry::Vacant(VacantEntry { vacant }),
            EntryImpl::Occupied(occupied) => Entry::Occupied(OccupiedEntry { occupied }),
        }
    }

    /// Returns the number of elements in the map.
    #[inline]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns true if the map contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Gets an iterator over the entries of the map.
    #[inline]
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            iter: self.map.iter(),
        }
    }

    /// Gets a mutable iterator over the entries of the map.
    #[inline]
    pub fn iter_mut(&mut self) -> IterMut<'_> {
        IterMut {
            iter: self.map.iter_mut(),
        }
    }

    /// Gets an iterator over the keys of the map.
    #[inline]
    pub fn keys(&self) -> Keys<'_> {
        Keys {
            iter: self.map.keys(),
        }
    }

    /// Gets an iterator over the values of the map.
    #[inline]
    pub fn values(&self) -> Values<'_> {
        Values {
            iter: self.map.values(),
        }
    }
}

impl Default for Map<String, Value> {
    #[inline]
    fn default() -> Self {
        Map {
            map: MapImpl::new(),
        }
    }
}

impl Clone for Map<String, Value> {
    #[inline]
    fn clone(&self) -> Self {
        Map {
            map: self.map.clone(),
        }
    }
}

impl PartialEq for Map<String, Value> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.map.eq(&other.map)
    }
}

/// Access an element of this map. Panics if the given key is not present in the
/// map.
impl<'a, Q: ?Sized> ops::Index<&'a Q> for Map<String, Value>
where
    String: Borrow<Q>,
    Q: Ord + Eq + Hash,
{
    type Output = Value;

    fn index(&self, index: &Q) -> &Value {
        self.map.index(index)
    }
}

/// Mutably access an element of this map. Panics if the given key is not
/// present in the map.
impl<'a, Q: ?Sized> ops::IndexMut<&'a Q> for Map<String, Value>
where
    String: Borrow<Q>,
    Q: Ord + Eq + Hash,
{
    fn index_mut(&mut self, index: &Q) -> &mut Value {
        self.map.get_mut(index).expect("no entry found for key")
    }
}

impl Debug for Map<String, Value> {
    #[inline]
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        self.map.fmt(formatter)
    }
}

impl ser::Serialize for Map<String, Value> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.len()))?;
        for (k, v) in self {
            map.serialize_key(k)?;
            map.serialize_value(v)?;
        }
        map.end()
    }
}

impl<'de> de::Deserialize<'de> for Map<String, Value> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> de::Visitor<'de> for Visitor {
            type Value = Map<String, Value>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a map")
            }

            #[inline]
            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Map::new())
            }

            #[inline]
            fn visit_map<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
            where
                V: de::MapAccess<'de>,
            {
                let mut values = Map::new();

                while let Some((key, value)) = visitor.next_entry()? {
                    values.insert(key, value);
                }

                Ok(values)
            }
        }

        deserializer.deserialize_map(Visitor)
    }
}

impl FromIterator<(String, Value)> for Map<String, Value> {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = (String, Value)>,
    {
        Map {
            map: FromIterator::from_iter(iter),
        }
    }
}

impl Extend<(String, Value)> for Map<String, Value> {
    fn extend<T>(&mut self, iter: T)
    where
        T: IntoIterator<Item = (String, Value)>,
    {
        self.map.extend(iter);
    }
}

macro_rules! delegate_iterator {
    (($name:ident $($generics:tt)*) => $item:ty) => {
        impl $($generics)* Iterator for $name $($generics)* {
            type Item = $item;
            #[inline]
            fn next(&mut self) -> Option<Self::Item> {
                self.iter.next()
            }
            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                self.iter.size_hint()
            }
        }

        impl $($generics)* DoubleEndedIterator for $name $($generics)* {
            #[inline]
            fn next_back(&mut self) -> Option<Self::Item> {
                self.iter.next_back()
            }
        }

        impl $($generics)* ExactSizeIterator for $name $($generics)* {
            #[inline]
            fn len(&self) -> usize {
                self.iter.len()
            }
        }
    }
}

//////////////////////////////////////////////////////////////////////////////

/// A view into a single entry in a map, which may either be vacant or occupied.
/// This enum is constructed from the [`entry`] method on [`Map`].
///
/// [`entry`]: struct.Map.html#method.entry
/// [`Map`]: struct.Map.html
pub enum Entry<'a> {
    /// A vacant Entry.
    Vacant(VacantEntry<'a>),
    /// An occupied Entry.
    Occupied(OccupiedEntry<'a>),
}

/// A vacant Entry. It is part of the [`Entry`] enum.
///
/// [`Entry`]: enum.Entry.html
pub struct VacantEntry<'a> {
    vacant: VacantEntryImpl<'a>,
}

/// An occupied Entry. It is part of the [`Entry`] enum.
///
/// [`Entry`]: enum.Entry.html
pub struct OccupiedEntry<'a> {
    occupied: OccupiedEntryImpl<'a>,
}

#[cfg(not(feature = "preserve_order"))]
type VacantEntryImpl<'a> = btree_map::VacantEntry<'a, String, Value>;
#[cfg(feature = "preserve_order")]
type VacantEntryImpl<'a> = indexmap::map::VacantEntry<'a, String, Value>;

#[cfg(not(feature = "preserve_order"))]
type OccupiedEntryImpl<'a> = btree_map::OccupiedEntry<'a, String, Value>;
#[cfg(feature = "preserve_order")]
type OccupiedEntryImpl<'a> = indexmap::map::OccupiedEntry<'a, String, Value>;

impl<'a> Entry<'a> {
    /// Returns a reference to this entry's key.
    pub fn key(&self) -> &String {
        match *self {
            Entry::Vacant(ref e) => e.key(),
            Entry::Occupied(ref e) => e.key(),
        }
    }

    /// Ensures a value is in the entry by inserting the default if empty, and
    /// returns a mutable reference to the value in the entry.
    pub fn or_insert(self, default: Value) -> &'a mut Value {
        match self {
            Entry::Vacant(entry) => entry.insert(default),
            Entry::Occupied(entry) => entry.into_mut(),
        }
    }

    /// Ensures a value is in the entry by inserting the result of the default
    /// function if empty, and returns a mutable reference to the value in the
    /// entry.
    pub fn or_insert_with<F>(self, default: F) -> &'a mut Value
    where
        F: FnOnce() -> Value,
    {
        match self {
            Entry::Vacant(entry) => entry.insert(default()),
            Entry::Occupied(entry) => entry.into_mut(),
        }
    }
}

impl<'a> VacantEntry<'a> {
    /// Gets a reference to the key that would be used when inserting a value
    /// through the VacantEntry.
    #[inline]
    pub fn key(&self) -> &String {
        self.vacant.key()
    }

    /// Sets the value of the entry with the VacantEntry's key, and returns a
    /// mutable reference to it.
    #[inline]
    pub fn insert(self, value: Value) -> &'a mut Value {
        self.vacant.insert(value)
    }
}

impl<'a> OccupiedEntry<'a> {
    /// Gets a reference to the key in the entry.
    #[inline]
    pub fn key(&self) -> &String {
        self.occupied.key()
    }

    /// Gets a reference to the value in the entry.
    #[inline]
    pub fn get(&self) -> &Value {
        self.occupied.get()
    }

    /// Gets a mutable reference to the value in the entry.
    #[inline]
    pub fn get_mut(&mut self) -> &mut Value {
        self.occupied.get_mut()
    }

    /// Converts the entry into a mutable reference to its value.
    #[inline]
    pub fn into_mut(self) -> &'a mut Value {
        self.occupied.into_mut()
    }

    /// Sets the value of the entry with the `OccupiedEntry`'s key, and returns
    /// the entry's old value.
    #[inline]
    pub fn insert(&mut self, value: Value) -> Value {
        self.occupied.insert(value)
    }

    /// Takes the value of the entry out of the map, and returns it.
    #[inline]
    pub fn remove(self) -> Value {
        self.occupied.remove()
    }
}

//////////////////////////////////////////////////////////////////////////////

impl<'a> IntoIterator for &'a Map<String, Value> {
    type Item = (&'a String, &'a Value);
    type IntoIter = Iter<'a>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        Iter {
            iter: self.map.iter(),
        }
    }
}

/// An iterator over a toml::Map's entries.
pub struct Iter<'a> {
    iter: IterImpl<'a>,
}

#[cfg(not(feature = "preserve_order"))]
type IterImpl<'a> = btree_map::Iter<'a, String, Value>;
#[cfg(feature = "preserve_order")]
type IterImpl<'a> = indexmap::map::Iter<'a, String, Value>;

delegate_iterator!((Iter<'a>) => (&'a String, &'a Value));

//////////////////////////////////////////////////////////////////////////////

impl<'a> IntoIterator for &'a mut Map<String, Value> {
    type Item = (&'a String, &'a mut Value);
    type IntoIter = IterMut<'a>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        IterMut {
            iter: self.map.iter_mut(),
        }
    }
}

/// A mutable iterator over a toml::Map's entries.
pub struct IterMut<'a> {
    iter: IterMutImpl<'a>,
}

#[cfg(not(feature = "preserve_order"))]
type IterMutImpl<'a> = btree_map::IterMut<'a, String, Value>;
#[cfg(feature = "preserve_order")]
type IterMutImpl<'a> = indexmap::map::IterMut<'a, String, Value>;

delegate_iterator!((IterMut<'a>) => (&'a String, &'a mut Value));

//////////////////////////////////////////////////////////////////////////////

impl IntoIterator for Map<String, Value> {
    type Item = (String, Value);
    type IntoIter = IntoIter;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            iter: self.map.into_iter(),
        }
    }
}

/// An owning iterator over a toml::Map's entries.
pub struct IntoIter {
    iter: IntoIterImpl,
}

#[cfg(not(feature = "preserve_order"))]
type IntoIterImpl = btree_map::IntoIter<String, Value>;
#[cfg(feature = "preserve_order")]
type IntoIterImpl = indexmap::map::IntoIter<String, Value>;

delegate_iterator!((IntoIter) => (String, Value));

//////////////////////////////////////////////////////////////////////////////

/// An iterator over a toml::Map's keys.
pub struct Keys<'a> {
    iter: KeysImpl<'a>,
}

#[cfg(not(feature = "preserve_order"))]
type KeysImpl<'a> = btree_map::Keys<'a, String, Value>;
#[cfg(feature = "preserve_order")]
type KeysImpl<'a> = indexmap::map::Keys<'a, String, Value>;

delegate_iterator!((Keys<'a>) => &'a String);

//////////////////////////////////////////////////////////////////////////////

/// An iterator over a toml::Map's values.
pub struct Values<'a> {
    iter: ValuesImpl<'a>,
}

#[cfg(not(feature = "preserve_order"))]
type ValuesImpl<'a> = btree_map::Values<'a, String, Value>;
#[cfg(feature = "preserve_order")]
type ValuesImpl<'a> = indexmap::map::Values<'a, String, Value>;

delegate_iterator!((Values<'a>) => &'a Value);
#[cfg(test)]
mod tests_rug_317 {
    use super::*;
    use std::string::String;
    use crate::value::Value;
    use crate::map::Map;

    #[test]
    fn test_rug() {
        let map: Map<String, Value> = <Map<String, Value>>::new();
    }
}#[cfg(test)]
mod tests_rug_318 {
    use super::*;
    use std::string::String;
    use crate::value::Value;
    use crate::map::Map;

    #[test]
    fn test_rug() {
        let mut p0: usize = 10; // Sample data for the capacity

        <Map<String, Value>>::with_capacity(p0);
    }
}#[cfg(test)]
mod tests_rug_319 {
    use super::*;
    use std::collections::HashMap;
    use crate::value::Value;
    use crate::map::Map;

    #[test]
    fn test_clear() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        <Map<String, Value>>::clear(&mut p0);

        assert!(p0.is_empty());
    }
}#[cfg(test)]
mod tests_rug_320 {
    use super::*;
    use std::collections::HashMap;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::Integer(42));
        p0.insert("key2".to_string(), Value::Boolean(true));

        let key_str = "key1";
        let p1: &str = key_str;

        <Map<String, Value>>::get(&p0, p1);
    }
}#[cfg(test)]
mod tests_rug_321 {
    use super::*;
    use crate::value::Value;
    use crate::map::Map;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::Boolean(true));
        p0.insert("key2".to_string(), Value::Integer(42));

        let p1: &str = "key1";

        assert!(<Map<String, Value>>::contains_key(&p0, p1));
    }

    #[test]
    fn test_rug_missing_key() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::Boolean(true));
        p0.insert("key2".to_string(), Value::Integer(42));

        let p1: &str = "missing_key";

        assert!(!<Map<String, Value>>::contains_key(&p0, p1));
    }
}#[cfg(test)]
mod tests_rug_322 {
    use super::*;
    use std::collections::BTreeMap;
    use crate::{value::Value, map::Map};

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        let p1: &str = "key1";

        p0.get_mut(p1);
    }
}#[cfg(test)]
mod tests_rug_323 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        let p1: String = "example_key".to_string();
        let p2: Value = Value::from("example_value");

        p0.insert(p1, p2);
    }
}#[cfg(test)]
mod tests_rug_324 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = [
            ("key1".to_string(), Value::String("value1".to_string())),
            ("key2".to_string(), Value::Integer(42)),
        ]
        .iter()
        .cloned()
        .collect();

        let p1: &str = "key1";

        assert_eq!(p0.remove(p1), Some(Value::String("value1".to_string())));
        assert_eq!(p0.remove(p1), None);
    }
}#[cfg(test)]
mod tests_rug_326 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        assert_eq!(p0.len(), 2);
    }
}#[cfg(test)]
mod tests_rug_327 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();

        assert!(p0.is_empty());

        // Adding a sample entry to check the non-empty case
        p0.insert("key".to_string(), Value::String("value".to_string()));
        assert!(!p0.is_empty());
    }
}#[cfg(test)]
mod tests_rug_328 {
    use super::*;
    use crate::map::{Map};
    use crate::value::Value;
    use std::collections::HashMap;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        <Map<String, Value>>::iter(&p0);
    }
}#[cfg(test)]
mod tests_rug_329 {
    use super::*;
    use crate::value::Value;
    use crate::map::Map;

    #[test]
    fn test_rug() {
        let mut p0: Map<std::string::String, Value> = [
            ("key1".to_string(), Value::String("value1".to_string())),
            ("key2".to_string(), Value::Integer(42)),
        ]
        .iter()
        .cloned()
        .collect();

        let mut iter = p0.iter_mut();
        
        // Example of using the iterator
        if let Some((k, v)) = iter.next() {
            *v = Value::String("new_value1".to_string());
        }
    }
}#[cfg(test)]
mod tests_rug_330 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        let keys_iter = p0.keys();

        // Example assertion to check the keys
        let keys: Vec<&String> = keys_iter.collect();
        assert_eq!(keys, vec!["key1", "key2"]);
    }
}#[cfg(test)]
mod tests_rug_331 {
    use super::*;
    use std::collections::BTreeMap;
    use crate::map::Map;
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        let values_iter = p0.values();

        for value in values_iter {
            println!("{:?}", value);
        }
    }
}#[cfg(test)]
mod tests_rug_332 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;
    use std::default::Default;

    #[test]
    fn test_rug() {
        let default_map: Map<String, Value> = <Map<String, Value>>::default();

        // You can add assertions here if needed
        assert!(default_map.map.is_empty());
    }
}#[cfg(test)]
mod tests_rug_333 {
    use super::*;
    use crate::value::Value;
    use crate::map::Map;

    #[test]
    fn test_rug() {
        let mut p0: Map<std::string::String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        p0.clone();
    }
}#[cfg(test)]
mod tests_rug_335 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;
    use std::ops::Index;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        let p1: &str = "key1"; // Using char type as `Q` from the candidates

        <Map<String, Value> as Index<&str>>::index(&p0, p1);
    }
}#[cfg(test)]
mod tests_rug_342 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;
    use std::iter::FromIterator;

    #[test]
    fn test_rug() {
        let key1 = "name".to_string();
        let value1 = Value::String("John Doe".to_string());
        let key2 = "age".to_string();
        let value2 = Value::Integer(30);

        let p0: Vec<(String, Value)> = vec![(key1, value1), (key2, value2)];

        let map = <Map<String, Value>>::from_iter(p0);
        
        assert_eq!(map.get("name"), Some(&Value::String("John Doe".to_string())));
        assert_eq!(map.get("age"), Some(&Value::Integer(30)));
    }
}#[cfg(test)]
mod tests_rug_343 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;
    use std::iter::Extend;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::from_iter(vec![
            ("key1".to_string(), Value::String("value1".to_string())),
            ("key2".to_string(), Value::Integer(42)),
        ]);

        let p1: Vec<(String, Value)> = vec![
            ("key3".to_string(), Value::Float(3.14)),
            ("key4".to_string(), Value::Boolean(true)),
        ];

        <Map<String, Value>>::extend(&mut p0, p1);

        assert_eq!(p0.len(), 4);
        assert_eq!(p0["key3"], Value::Float(3.14));
        assert_eq!(p0["key4"], Value::Boolean(true));
    }
}#[cfg(test)]
mod tests_rug_344 {
    use super::*;
    use std::collections::hash_map::{HashMap, Entry};

    #[test]
    fn test_rug() {
        let mut map: HashMap<String, String> = HashMap::new();
        map.insert("key1".to_string(), "value1".to_string());

        let p0: Entry<'_, String, String> = match map.entry("key1".to_string()) {
            Entry::Occupied(e) => Entry::Occupied(e),
            Entry::Vacant(_) => panic!("Entry should be occupied"),
        };

        assert_eq!(p0.key(), &"key1".to_string());
    }
}#[cfg(test)]
mod tests_rug_346 {
    use super::*;
    use crate::map::{Map, Entry};
    use crate::Value;

    #[test]
    fn test_rug() {
        let mut map: Map<String, Value> = Map::new();
        let key = "example_key".to_string();
        let entry = map.entry(key);

        let default_fn = || Value::String("default_value".to_string());

        crate::map::Entry::<'_>::or_insert_with(entry, default_fn);
    }
}#[cfg(test)]
mod tests_rug_352 {
    use super::*;
    use crate::map::{Map, OccupiedEntry};
    use crate::Value;

    #[test]
    fn test_rug() {
        let mut map = Map::new();
        map.insert("key".to_string(), Value::String("value".to_string()));
        let p0: OccupiedEntry<'_> = match map.entry("key".to_string()) {
            crate::map::Entry::Occupied(entry) => entry,
            _ => panic!("Entry not found"),
        };

        let value_ref = OccupiedEntry::into_mut(p0);
        assert_eq!(*value_ref, Value::String("value".to_string()));
    }
}#[cfg(test)]
mod tests_rug_353 {
    use super::*;
    use crate::map::{Map, Entry};
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut map: Map<String, Value> = Map::new();
        map.insert("key".to_string(), Value::String("old_value".to_string()));
        
        if let Entry::Occupied(mut entry) = map.entry("key".to_string()) {
            let old_value = entry.insert(Value::String("new_value".to_string()));
            assert_eq!(old_value, Value::String("old_value".to_string()));
        }
    }
}#[cfg(test)]
mod tests_rug_354 {
    use super::*;
    use crate::map::{Map, OccupiedEntry};
    use crate::value::Value;

    #[test]
    fn test_rug() {
        let mut map: Map<String, Value> = Map::new();
        map.insert("key".to_string(), Value::String("value".to_string()));
        let entry = match map.entry("key".to_string()) {
            crate::map::Entry::Occupied(occupied) => occupied,
            _ => panic!("Key not found"),
        };

        let removed_value = OccupiedEntry::<'_>::remove(entry);
        assert_eq!(removed_value, Value::String("value".to_string()));
    }
}#[cfg(test)]
mod tests_rug_355 {
    use super::*;
    use crate::map::Map;
    use crate::value::Value;
    use std::iter::IntoIterator;

    #[test]
    fn test_rug() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        p0.into_iter();
    }
}#[cfg(test)]
mod tests_rug_360 {
    use super::*;
    use crate::value::Value;
    use std::collections::HashMap;

    #[test]
    fn test_rug() {
        let mut p0: HashMap<String, Value> = HashMap::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        let iter = p0.into_iter();

        // Optionally, you can add assertions to verify the iterator's output
        let items: Vec<_> = iter.collect();
        assert_eq!(items.len(), 2);
    }
}#[cfg(test)]
mod tests_rug_365 {
    use super::*;
    use crate::value::Value;
    use crate::map::Map;
    use std::iter::IntoIterator;

    #[test]
    fn test_into_iter() {
        let mut p0: Map<String, Value> = Map::new();
        p0.insert("key1".to_string(), Value::String("value1".to_string()));
        p0.insert("key2".to_string(), Value::Integer(42));

        p0.into_iter();
    }
}
#![allow(missing_docs)]

//! Document tree traversal to walk a shared borrow of a document tree.
//!
//! Each method of the [`Visit`] trait is a hook that can be overridden
//! to customize the behavior when mutating the corresponding type of node.
//! By default, every method recursively visits the substructure of the
//! input by invoking the right visitor method of each of its fields.
//!
//! ```
//! # use toml_edit::{Item, ArrayOfTables, Table, Value};
//!
//! pub trait Visit<'doc> {
//!     /* ... */
//!
//!     fn visit_item(&mut self, i: &'doc Item) {
//!         visit_item(self, i);
//!     }
//!
//!     /* ... */
//!     # fn visit_value(&mut self, i: &'doc Value);
//!     # fn visit_table(&mut self, i: &'doc Table);
//!     # fn visit_array_of_tables(&mut self, i: &'doc ArrayOfTables);
//! }
//!
//! pub fn visit_item<'doc, V>(v: &mut V, node: &'doc Item)
//! where
//!     V: Visit<'doc> + ?Sized,
//! {
//!     match node {
//!         Item::None => {}
//!         Item::Value(value) => v.visit_value(value),
//!         Item::Table(table) => v.visit_table(table),
//!         Item::ArrayOfTables(array) => v.visit_array_of_tables(array),
//!     }
//! }
//! ```
//!
//! The API is modeled after [`syn::visit`](https://docs.rs/syn/1/syn/visit).
//!
//! # Examples
//!
//! This visitor stores every string in the document.
//!
//! ```
//! # use toml_edit::*;
//! use toml_edit::visit::*;
//!
//! #[derive(Default)]
//! struct StringCollector<'doc> {
//!     strings: Vec<&'doc str>,
//! }
//!
//! impl<'doc> Visit<'doc> for StringCollector<'doc> {
//!     fn visit_string(&mut self, node: &'doc Formatted<String>) {
//!          self.strings.push(node.value().as_str());
//!     }
//! }
//!
//! let input = r#"
//! laputa = "sky-castle"
//! the-force = { value = "surrounds-you" }
//! "#;
//!
//! let mut document: Document = input.parse().unwrap();
//! let mut visitor = StringCollector::default();
//! visitor.visit_document(&document);
//!
//! assert_eq!(visitor.strings, vec!["sky-castle", "surrounds-you"]);
//! ```
//!
//! For a more complex example where the visitor has internal state, see `examples/visit.rs`
//! [on GitHub](https://github.com/ordian/toml_edit/blob/master/examples/visit.rs).

use crate::{
    Array, ArrayOfTables, Datetime, Document, Formatted, InlineTable, Item, Table, TableLike, Value,
};

/// Document tree traversal to mutate an exclusive borrow of a document tree in-place.
///
/// See the [module documentation](self) for details.
pub trait Visit<'doc> {
    fn visit_document(&mut self, node: &'doc Document) {
        visit_document(self, node);
    }

    fn visit_item(&mut self, node: &'doc Item) {
        visit_item(self, node);
    }

    fn visit_table(&mut self, node: &'doc Table) {
        visit_table(self, node);
    }

    fn visit_inline_table(&mut self, node: &'doc InlineTable) {
        visit_inline_table(self, node)
    }

    fn visit_table_like(&mut self, node: &'doc dyn TableLike) {
        visit_table_like(self, node);
    }

    fn visit_table_like_kv(&mut self, key: &'doc str, node: &'doc Item) {
        visit_table_like_kv(self, key, node);
    }

    fn visit_array(&mut self, node: &'doc Array) {
        visit_array(self, node);
    }

    fn visit_array_of_tables(&mut self, node: &'doc ArrayOfTables) {
        visit_array_of_tables(self, node);
    }

    fn visit_value(&mut self, node: &'doc Value) {
        visit_value(self, node);
    }

    fn visit_boolean(&mut self, node: &'doc Formatted<bool>) {
        visit_boolean(self, node)
    }

    fn visit_datetime(&mut self, node: &'doc Formatted<Datetime>) {
        visit_datetime(self, node);
    }

    fn visit_float(&mut self, node: &'doc Formatted<f64>) {
        visit_float(self, node)
    }

    fn visit_integer(&mut self, node: &'doc Formatted<i64>) {
        visit_integer(self, node)
    }

    fn visit_string(&mut self, node: &'doc Formatted<String>) {
        visit_string(self, node)
    }
}

pub fn visit_document<'doc, V>(v: &mut V, node: &'doc Document)
where
    V: Visit<'doc> + ?Sized,
{
    v.visit_table(node.as_table());
}

pub fn visit_item<'doc, V>(v: &mut V, node: &'doc Item)
where
    V: Visit<'doc> + ?Sized,
{
    match node {
        Item::None => {}
        Item::Value(value) => v.visit_value(value),
        Item::Table(table) => v.visit_table(table),
        Item::ArrayOfTables(array) => v.visit_array_of_tables(array),
    }
}

pub fn visit_table<'doc, V>(v: &mut V, node: &'doc Table)
where
    V: Visit<'doc> + ?Sized,
{
    v.visit_table_like(node)
}

pub fn visit_inline_table<'doc, V>(v: &mut V, node: &'doc InlineTable)
where
    V: Visit<'doc> + ?Sized,
{
    v.visit_table_like(node)
}

pub fn visit_table_like<'doc, V>(v: &mut V, node: &'doc dyn TableLike)
where
    V: Visit<'doc> + ?Sized,
{
    for (key, item) in node.iter() {
        v.visit_table_like_kv(key, item)
    }
}

pub fn visit_table_like_kv<'doc, V>(v: &mut V, _key: &'doc str, node: &'doc Item)
where
    V: Visit<'doc> + ?Sized,
{
    v.visit_item(node)
}

pub fn visit_array<'doc, V>(v: &mut V, node: &'doc Array)
where
    V: Visit<'doc> + ?Sized,
{
    for value in node.iter() {
        v.visit_value(value);
    }
}

pub fn visit_array_of_tables<'doc, V>(v: &mut V, node: &'doc ArrayOfTables)
where
    V: Visit<'doc> + ?Sized,
{
    for table in node.iter() {
        v.visit_table(table);
    }
}

pub fn visit_value<'doc, V>(v: &mut V, node: &'doc Value)
where
    V: Visit<'doc> + ?Sized,
{
    match node {
        Value::String(s) => v.visit_string(s),
        Value::Integer(i) => v.visit_integer(i),
        Value::Float(f) => v.visit_float(f),
        Value::Boolean(b) => v.visit_boolean(b),
        Value::Datetime(dt) => v.visit_datetime(dt),
        Value::Array(array) => v.visit_array(array),
        Value::InlineTable(table) => v.visit_inline_table(table),
    }
}

macro_rules! empty_visit {
    ($name: ident, $t: ty) => {
        fn $name<'doc, V>(_v: &mut V, _node: &'doc $t)
        where
            V: Visit<'doc> + ?Sized,
        {
        }
    };
}

empty_visit!(visit_boolean, Formatted<bool>);
empty_visit!(visit_datetime, Formatted<Datetime>);
empty_visit!(visit_float, Formatted<f64>);
empty_visit!(visit_integer, Formatted<i64>);
empty_visit!(visit_string, Formatted<String>);
#[cfg(test)]
mod tests_rug_789 {
    use super::*;
    use crate::{document::Document, table::Table};
    use crate::visit::{Visit, visit_document};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_table(&mut self, _node: &'doc Table) {
            // Implementation for visiting a table
        }
    }

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let mut p1 = Document::new();

        visit_document(&mut p0, &p1);
    }
}#[cfg(test)]
mod tests_rug_791 {
    use super::*;
    use crate::{Document, Item, Table, Value};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_table(&mut self, node: &'doc Table) {
            // Custom implementation if needed
        }

        fn visit_table_like(&mut self, node: &'doc dyn TableLike) {
            // Custom implementation if needed
        }
    }

    #[test]
    fn test_visit_table() {
        let mut p0 = TestVisitor;
        let mut doc = Document::new();
        let table = Table::new();
        let _item = doc.insert("example", Item::Table(table.clone()));

        crate::visit::visit_table(&mut p0, &table);
    }
}#[cfg(test)]
mod tests_rug_792 {
    use super::*;
    use crate::{Document, InlineTable};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_table_like(&mut self, _node: &'doc dyn TableLike) {}
    }

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let mut p1 = InlineTable::new();

        crate::visit::visit_inline_table(&mut p0, &p1);
    }
}#[cfg(test)]
mod tests_rug_796 {
    use super::*;
    use crate::visit::{Visit, visit_array_of_tables};
    use crate::array_of_tables::ArrayOfTables;
    use crate::table::Table;

    struct MockVisitor {}

    impl<'doc> Visit<'doc> for MockVisitor {
        fn visit_table(&mut self, _node: &'doc Table) {
            // Mock implementation
        }
    }

    #[test]
    fn test_rug() {
        let mut p0 = MockVisitor {};
        let mut table1 = Table::new();
        let mut table2 = Table::new();
        let mut p1 = ArrayOfTables::default();
        p1.push(table1);
        p1.push(table2);

        crate::visit::visit_array_of_tables(&mut p0, &p1);
    }
}#[cfg(test)]
mod tests_rug_797 {
    use super::*;
    use crate::{Value, Formatted};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_string(&mut self, _node: &'doc Formatted<String>) {}
        fn visit_integer(&mut self, _node: &'doc Formatted<i64>) {}
        fn visit_float(&mut self, _node: &'doc Formatted<f64>) {}
        fn visit_boolean(&mut self, _node: &'doc Formatted<bool>) {}
        fn visit_datetime(&mut self, _node: &'doc Formatted<Datetime>) {}
        fn visit_array(&mut self, _node: &'doc Array) {}
        fn visit_inline_table(&mut self, _node: &'doc InlineTable) {}
    }

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let formatted_string = Formatted::new("example".to_string());
        let p1 = &Value::String(formatted_string);

        crate::visit::visit_value(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_798 {
    use super::*;
    use crate::{visit::Visit, repr::Formatted};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_boolean(&mut self, _node: &'doc Formatted<bool>) {
            // Implementation if needed
        }
    }

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let p1 = &Formatted::new(true);

        crate::visit::visit_boolean(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_801 {
    use super::*;
    use crate::{visit::Visit, repr::Formatted};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {}

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let p1 = &Formatted::<i64>::new(42);

        crate::visit::visit_integer(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_802 {
    use super::*;
    use crate::{visit::Visit, repr::Formatted};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_string(&mut self, node: &'doc Formatted<String>) {
            // Custom implementation if needed
        }
    }

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let p1 = &Formatted::new("sample string".to_string());

        crate::visit::visit_string(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_804 {
    use super::*;
    use crate::{Document, Item};

    // Concrete implementation of Visit trait for testing purposes
    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {}

    #[test]
    fn test_rug() {
        let mut p0: TestVisitor = TestVisitor;
        let mut doc: Document = Document::new();
        let p1: &Item = &Item::None; // Using Item::None as a sample item

        crate::visit::Visit::visit_item(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_805 {
    use super::*;
    use crate::{Document, Table};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {}

    #[test]
    fn test_visit_table() {
        let mut p0 = TestVisitor;
        let mut doc = Document::new();
        let mut p1 = doc.as_table_mut();

        crate::visit::Visit::visit_table(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_806 {
    use super::*;
    use crate::visit::{Visit};
    use crate::inline_table::InlineTable;

    #[test]
    fn test_rug() {
        struct TestVisitor;
        
        impl<'doc> Visit<'doc> for TestVisitor {}

        let mut p0 = TestVisitor;
        let mut p1: &InlineTable = &InlineTable::default();

        crate::visit::Visit::visit_inline_table(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_809 {
    use super::*;
    use crate::visit::Visit;
    use crate::array::Array;
    use crate::{Document, Item, Table, InlineTable, ArrayOfTables, Value, Formatted, Datetime};

    // A simple implementation of the Visit trait for testing purposes
    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_array(&mut self, node: &'doc Array) {
            visit_array(self, node);
        }
    }

    #[test]
    fn test_rug() {
        let mut p0 = TestVisitor;
        let mut doc = Document::new();
        let array = Array::default();

        // Insert the array into the document for testing
        doc["example"] = Item::Value(Value::Array(array.clone()));

        let p1 = &array;

        crate::visit::Visit::visit_array(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_810 {
    use super::*;
    use crate::visit::{Visit, visit_array_of_tables};
    use crate::array_of_tables::ArrayOfTables;
    use crate::Document;

    struct TestVisitor {}

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_document(&mut self, node: &'doc Document) { }
        fn visit_item(&mut self, node: &'doc Item) { }
        fn visit_table(&mut self, node: &'doc Table) { }
        fn visit_inline_table(&mut self, node: &'doc InlineTable) { }
        fn visit_table_like(&mut self, node: &'doc dyn TableLike) { }
        fn visit_table_like_kv(&mut self, key: &'doc str, node: &'doc Item) { }
        fn visit_array(&mut self, node: &'doc Array) { }
        fn visit_array_of_tables(&mut self, node: &'doc ArrayOfTables) { }
        fn visit_value(&mut self, node: &'doc Value) { }
        fn visit_boolean(&mut self, node: &'doc Formatted<bool>) { }
        fn visit_datetime(&mut self, node: &'doc Formatted<Datetime>) { }
        fn visit_float(&mut self, node: &'doc Formatted<f64>) { }
        fn visit_integer(&mut self, node: &'doc Formatted<i64>) { }
        fn visit_string(&mut self, node: &'doc Formatted<String>) { }
    }

    #[test]
    fn test_rug() {
        let mut visitor = TestVisitor {};
        let array_of_tables_node = ArrayOfTables::new();

        crate::visit::Visit::visit_array_of_tables(&mut visitor, &array_of_tables_node);
    }
}#[cfg(test)]
mod tests_rug_811 {
    use super::*;
    use crate::{Document, Item, Table, InlineTable, Array, ArrayOfTables, Value};
    use crate::visit::{Visit, visit_value};

    // A simple implementation of the Visit trait for testing purposes.
    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_value(&mut self, node: &'doc Value) {
            visit_value(self, node);
        }
    }

    #[test]
    fn test_visit_value() {
        let mut p0 = TestVisitor;
        let p1 = &Value::from("sample_string");

        crate::visit::Visit::visit_value(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_812 {
    use super::*;
    use crate::{repr::Formatted, Document, Item, Table, InlineTable, Array, ArrayOfTables, Value};
    use crate::visit::Visit;

    // Concrete implementation of Visit trait for testing purposes
    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {
        fn visit_boolean(&mut self, node: &'doc Formatted<bool>) {
            visit_boolean(self, node);
        }
    }

    #[test]
    fn test_visit_boolean() {
        let mut p0 = TestVisitor;
        let p1 = &Formatted::new(true);

        crate::visit::Visit::visit_boolean(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_814 {
    use super::*;
    use crate::{visit::Visit, repr::Formatted};

    #[test]
    fn test_rug() {
        struct MyVisitor;

        impl<'doc> Visit<'doc> for MyVisitor {}

        let mut p0 = MyVisitor;
        let p1 = &Formatted::<f64>::new(3.14);

        crate::visit::Visit::visit_float(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_815 {
    use super::*;
    use crate::visit::{Visit, visit_integer};
    use crate::repr::{Formatted};

    #[test]
    fn test_rug() {
        struct TestVisitor;

        impl<'doc> Visit<'doc> for TestVisitor {}

        let mut p0 = TestVisitor;
        let p1 = &Formatted::<i64>::new(42);

        crate::visit::Visit::visit_integer(&mut p0, p1);
    }
}#[cfg(test)]
mod tests_rug_816 {
    use super::*;
    use crate::{visit::Visit, Document, Item, Value, Formatted};

    struct TestVisitor;

    impl<'doc> Visit<'doc> for TestVisitor {}

    #[test]
    fn test_visit_string() {
        let mut p0 = TestVisitor;
        let mut sample_data = String::from("example string");
        let p1 = &Formatted::new(sample_data);

        crate::visit::Visit::visit_string(&mut p0, p1);
    }
}
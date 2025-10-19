use crate::InternalString;

/// Opaque string storage for raw TOML; internal to `toml_edit`
#[derive(PartialEq, Eq, Clone, Hash)]
pub struct RawString(RawStringInner);

#[derive(PartialEq, Eq, Clone, Hash)]
enum RawStringInner {
    Empty,
    Explicit(InternalString),
    Spanned(std::ops::Range<usize>),
}

impl RawString {
    pub(crate) fn with_span(span: std::ops::Range<usize>) -> Self {
        if span.start == span.end {
            RawString(RawStringInner::Empty)
        } else {
            RawString(RawStringInner::Spanned(span))
        }
    }

    /// Access the underlying string
    pub fn as_str(&self) -> Option<&str> {
        match &self.0 {
            RawStringInner::Empty => Some(""),
            RawStringInner::Explicit(s) => Some(s.as_str()),
            RawStringInner::Spanned(_) => None,
        }
    }

    pub(crate) fn to_str<'s>(&'s self, input: &'s str) -> &'s str {
        match &self.0 {
            RawStringInner::Empty => "",
            RawStringInner::Explicit(s) => s.as_str(),
            RawStringInner::Spanned(span) => input.get(span.clone()).unwrap_or_else(|| {
                panic!("span {:?} should be in input:\n```\n{}\n```", span, input)
            }),
        }
    }

    pub(crate) fn to_str_with_default<'s>(
        &'s self,
        input: Option<&'s str>,
        default: &'s str,
    ) -> &'s str {
        match &self.0 {
            RawStringInner::Empty => "",
            RawStringInner::Explicit(s) => s.as_str(),
            RawStringInner::Spanned(span) => {
                if let Some(input) = input {
                    input.get(span.clone()).unwrap_or_else(|| {
                        panic!("span {:?} should be in input:\n```\n{}\n```", span, input)
                    })
                } else {
                    default
                }
            }
        }
    }

    /// Access the underlying span
    pub(crate) fn span(&self) -> Option<std::ops::Range<usize>> {
        match &self.0 {
            RawStringInner::Empty => None,
            RawStringInner::Explicit(_) => None,
            RawStringInner::Spanned(span) => Some(span.clone()),
        }
    }

    pub(crate) fn despan(&mut self, input: &str) {
        match &self.0 {
            RawStringInner::Empty => {}
            RawStringInner::Explicit(_) => {}
            RawStringInner::Spanned(span) => {
                *self = Self::from(input.get(span.clone()).unwrap_or_else(|| {
                    panic!("span {:?} should be in input:\n```\n{}\n```", span, input)
                }))
            }
        }
    }

    pub(crate) fn encode(&self, buf: &mut dyn std::fmt::Write, input: &str) -> std::fmt::Result {
        let raw = self.to_str(input);
        for part in raw.split('\r') {
            write!(buf, "{}", part)?;
        }
        Ok(())
    }

    pub(crate) fn encode_with_default(
        &self,
        buf: &mut dyn std::fmt::Write,
        input: Option<&str>,
        default: &str,
    ) -> std::fmt::Result {
        let raw = self.to_str_with_default(input, default);
        for part in raw.split('\r') {
            write!(buf, "{}", part)?;
        }
        Ok(())
    }
}

impl Default for RawString {
    fn default() -> Self {
        Self(RawStringInner::Empty)
    }
}

impl std::fmt::Debug for RawString {
    #[inline]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match &self.0 {
            RawStringInner::Empty => write!(formatter, "empty"),
            RawStringInner::Explicit(s) => write!(formatter, "{:?}", s),
            RawStringInner::Spanned(s) => write!(formatter, "{:?}", s),
        }
    }
}

impl From<&str> for RawString {
    #[inline]
    fn from(s: &str) -> Self {
        if s.is_empty() {
            Self(RawStringInner::Empty)
        } else {
            InternalString::from(s).into()
        }
    }
}

impl From<String> for RawString {
    #[inline]
    fn from(s: String) -> Self {
        if s.is_empty() {
            Self(RawStringInner::Empty)
        } else {
            InternalString::from(s).into()
        }
    }
}

impl From<&String> for RawString {
    #[inline]
    fn from(s: &String) -> Self {
        if s.is_empty() {
            Self(RawStringInner::Empty)
        } else {
            InternalString::from(s).into()
        }
    }
}

impl From<InternalString> for RawString {
    #[inline]
    fn from(inner: InternalString) -> Self {
        Self(RawStringInner::Explicit(inner))
    }
}

impl From<&InternalString> for RawString {
    #[inline]
    fn from(s: &InternalString) -> Self {
        if s.is_empty() {
            Self(RawStringInner::Empty)
        } else {
            InternalString::from(s).into()
        }
    }
}

impl From<Box<str>> for RawString {
    #[inline]
    fn from(s: Box<str>) -> Self {
        if s.is_empty() {
            Self(RawStringInner::Empty)
        } else {
            InternalString::from(s).into()
        }
    }
}
#[cfg(test)]
mod tests_rug_939 {
    use super::*;
    use crate::raw_string::RawString;
    use std::ops::Range;

    #[test]
    fn test_rug() {
        let p0: Range<usize> = 5..10;

        RawString::with_span(p0);
    }
}#[cfg(test)]
mod tests_rug_940 {
    use super::*;
    use crate::{raw_string::RawString, parser::inline_table};

    #[test]
    fn test_rug() {
        let mut p0: RawString = RawString::default();

        assert_eq!(p0.as_str(), Some(""));

        let explicit_raw_string: RawString = RawString::from("explicit string");
        assert_eq!(explicit_raw_string.as_str(), Some("explicit string"));

        // Since Spanned variant cannot be directly created using public constructors, we skip testing it here.
    }
}#[cfg(test)]
mod tests_rug_941 {
    use super::*;
    use crate::raw_string::{RawString, RawStringInner};
    
    #[test]
    fn test_rug() {
        let mut p0: RawString = RawString::from("example");
        let mut p1: &str = "example string for testing";

        assert_eq!(p0.to_str(p1), "example");
        
        let p0_empty: RawString = RawString(RawStringInner::Empty);
        assert_eq!(p0_empty.to_str(p1), "");
        
        let span = 8..15;
        let p0_spanned: RawString = RawString(RawStringInner::Spanned(span));
        assert_eq!(p0_spanned.to_str(p1), "string");
    }
}#[cfg(test)]
mod tests_rug_942 {
    use super::*;
    use crate::raw_string::{RawString, RawStringInner};
    
    #[test]
    fn test_rug() {
        let mut p0: RawString = RawString::with_span(0..5);
        let mut p1: Option<&str> = Some("example");
        let mut p2: &str = "default";

        p0.0 = RawStringInner::Spanned(0..5);

        <RawString>::to_str_with_default(&p0, p1, p2);
    }
}#[cfg(test)]
mod tests_rug_943 {
    use super::*;
    use crate::raw_string::{RawString, RawStringInner};

    #[test]
    fn test_rug() {
        let mut p0: RawString = RawString(RawStringInner::Spanned(0..10));

        <RawString>::span(&p0);
    }
}#[cfg(test)]
mod tests_rug_944 {
    use super::*;
    use crate::raw_string::{RawString, RawStringInner};
    use std::ops::Range;

    #[test]
    fn test_rug() {
        let mut p0: RawString = RawString::with_span(Range { start: 2, end: 5 });
        let p1: &str = "example string";

        p0.despan(p1);
    }
}#[cfg(test)]
mod tests_rug_945 {
    use super::*;
    use crate::raw_string::RawString;
    use std::fmt::Write;

    #[test]
    fn test_rug() {
        let mut p0 = RawString::default();
        let mut p1: String = String::new();
        let p2 = "sample input";

        p0.encode(&mut p1, p2).unwrap();
    }
}#[cfg(test)]
mod tests_rug_946 {
    use super::*;
    use crate::raw_string::RawString;
    use std::fmt::Write;

    #[test]
    fn test_rug() {
        let mut p0 = RawString::from("sample");
        let mut p1: Box<dyn Write> = Box::new(String::new());
        let mut p2: Option<&str> = Some("example");
        let mut p3: &str = "default";

        crate::raw_string::RawString::encode_with_default(&p0, &mut *p1, p2, p3).unwrap();
    }
}#[cfg(test)]
mod tests_rug_947 {
    use super::*;
    use crate::raw_string::RawString;
    use std::default::Default;

    #[test]
    fn test_raw_string_default() {
        let raw_string: RawString = <RawString>::default();
    }
}#[cfg(test)]
mod tests_rug_948 {
    use super::*;
    use crate::raw_string::RawString;
    use std::convert::From;

    #[test]
    fn test_rug() {
        let mut p0: &str = "sample string";

        <RawString>::from(p0);
    }
}#[cfg(test)]
mod tests_rug_949 {
    use super::*;
    use std::convert::From;
    use crate::raw_string::RawString;

    #[test]
    fn test_rug() {
        let mut p0: String = "sample string".to_string();

        <RawString as From<String>>::from(p0);
    }
}#[cfg(test)]
mod tests_rug_950 {
    use super::*;
    use crate::raw_string::RawString;
    use std::convert::From;
    use std::string::String;

    #[test]
    fn test_rug() {
        let mut p0: String = "sample data".to_string();

        <RawString>::from(&p0);
    }
}#[cfg(test)]
mod tests_rug_952 {
    use super::*;
    use crate::raw_string::RawString;
    use crate::internal_string::InternalString;

    #[test]
    fn test_rug() {
        let p0: &InternalString = &InternalString::from("example");

        <RawString>::from(p0);
    }
}#[cfg(test)]
mod tests_rug_953 {
    use super::*;
    use crate::raw_string::RawString;
    use std::boxed::Box;
    use std::convert::From;

    #[test]
    fn test_rug() {
        let mut p0: Box<str> = "example".into();

        <RawString>::from(p0);
    }
}
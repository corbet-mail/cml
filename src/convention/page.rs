//! Lists are read in pages, and a reader takes what it does not know.
//!
//! A [`Cursor`] is opaque: only the implementation that gave it out reads it.
//! A list is followed by passing [`Page::next`] back until it is absent.

use super::Result;
use super::agent::Refusal;
use serde::{Deserialize, Serialize};

/// The largest page a caller may ask for.
pub const MAX_PAGE: u32 = 500;

/// A place in a list or in a record of changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor(String);

impl Cursor {
    /// For implementations.
    pub fn new(text: impl Into<String>) -> Self {
        Cursor(text.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Which page of a list. Invariant: `limit` is 1 to [`MAX_PAGE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Cursor>,
    pub limit: u32,
}

impl PageRequest {
    pub fn first(limit: u32) -> Self {
        PageRequest { after: None, limit }
    }

    pub fn after(cursor: Cursor, limit: u32) -> Self {
        PageRequest {
            after: Some(cursor),
            limit,
        }
    }

    /// Refuses a limit outside 1 to [`MAX_PAGE`]. Every implementation
    /// calls it.
    pub fn check(&self) -> Result<()> {
        check_limit(self.limit)
    }
}

/// Refuses a limit outside 1 to [`MAX_PAGE`].
pub fn check_limit(limit: u32) -> Result<()> {
    if (1..=MAX_PAGE).contains(&limit) {
        Ok(())
    } else {
        Err(Refusal::invalid(format!("limit {limit}: 1 to {MAX_PAGE}")))
    }
}

/// One page of a list; `next` is absent on the last one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Cursor>,
}

/// A value that may grow: one of ours, or a word added after this release,
/// kept as it came. Whatever may grow is written as ONE word, so that a
/// reader can do this. A sender sends only `Known`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Open<T> {
    Known(T),
    Unknown(String),
}

impl<T> Open<T> {
    /// The value, when this release knows it.
    pub fn known(&self) -> Option<&T> {
        match self {
            Open::Known(t) => Some(t),
            Open::Unknown(_) => None,
        }
    }
}

impl<T> From<T> for Open<T> {
    fn from(value: T) -> Self {
        Open::Known(value)
    }
}

//! Paging, and the family's record of changes. A keeper answers what changed
//! since a cursor, each thing at most once with its latest change.

use crate::convention::id::AnyId;
use serde::{Deserialize, Serialize};

pub use crate::convention::page::{Cursor, MAX_PAGE, Open, Page, PageRequest, check_limit};

/// What a change is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Noun {
    Folder,
    Message,
    Draft,
    Outgoing,
}

/// What happened to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    /// New or changed: read it again.
    Changed,
    Removed,
}

/// One change: which thing, not its content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changed {
    pub noun: Open<Noun>,
    pub id: AnyId,
    pub how: Open<How>,
    /// What the thing now answers as, when it was merged away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub into: Option<AnyId>,
}

/// The changes since a cursor, oldest first. `next` is what to pass as
/// `since` next time, also when nothing changed; `more` says further changes
/// are already waiting behind it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changes {
    pub items: Vec<Changed>,
    pub next: Cursor,
    pub more: bool,
}

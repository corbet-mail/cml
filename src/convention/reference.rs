//! A pointer to a thing another family keeps. Never a copy of its data.
//!
//! JSON: `{"family": "cml", "kind": "message", "id": "<uuid>"}`. What has no
//! house id is not a reference but an [`External`](super::external::External).
//!
//! References travel in other families' events, so members a reader does not
//! know are ignored, and any well formed family prefix is accepted: there is
//! no list of families or of their kinds.

use super::Result;
use super::agent::Refusal;
use super::envelope::is_family;
use super::id::AnyId;
use serde::{Deserialize, Serialize};

/// Invariants: `family` is a family prefix, `kind` is `[a-z][a-z0-9_]*`, at
/// most 32 characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "Wire")]
pub struct Reference {
    family: String,
    kind: String,
    id: AnyId,
}

#[derive(Deserialize)]
struct Wire {
    family: String,
    kind: String,
    id: AnyId,
}

impl TryFrom<Wire> for Reference {
    type Error = Refusal;
    fn try_from(w: Wire) -> Result<Self> {
        Reference::new(&w.family, &w.kind, w.id)
    }
}

impl Reference {
    pub fn new(family: &str, kind: &str, id: AnyId) -> Result<Self> {
        let word = kind.len() <= 32
            && kind.starts_with(|c: char| c.is_ascii_lowercase())
            && kind
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
        if !is_family(family) || !word {
            return Err(Refusal::invalid("reference: a family prefix and a noun"));
        }
        Ok(Reference {
            family: family.to_owned(),
            kind: kind.to_owned(),
            id,
        })
    }

    pub fn family(&self) -> &str {
        &self.family
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn id(&self) -> AnyId {
        self.id
    }
}

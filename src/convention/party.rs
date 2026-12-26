//! Parties: who takes part.
//!
//! The person record belongs to the relationships family (its standard is
//! JSContact, RFC 9553, served by JMAP for
//! Contacts, RFC 9610; vCard and CardDAV only inside a border adapter). Every other
//! family holds a [`PersonId`] only: the same UUID the relationships family
//! puts into the card's `uid` as `urn:uuid:<id>`.
//!
//! Someone not (yet) known as a person is an unresolved party: the address
//! and, if given, the name as given. No standard has a "maybe a person"
//! reference, so this small shape is ours; its member names follow
//! JSContact (`name`, and `address` as in its `EmailAddress`). Only the
//! relationships family turns a party into a person.

use super::Result;
use super::address::Address;
use super::agent::Refusal;
use super::id::Id;
use serde::{Deserialize, Serialize};

crate::kind!(Person, "person");

/// The id of a person, minted by the relationships family.
pub type PersonId = Id<Person>;

/// Anyone who takes part.
///
/// JSON: `{"person": "<uuid>"}` or
/// `{"unresolved": {"address": "a@example.org", "name": "..."}}` (`name`
/// optional). Members a reader does not know are ignored; exactly one of
/// `person` and `unresolved` is there.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", try_from = "Wire")]
pub enum Party {
    Person(PersonId),
    Unresolved {
        address: Address,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
}

#[derive(Deserialize)]
struct Wire {
    person: Option<PersonId>,
    unresolved: Option<Unresolved>,
}

#[derive(Deserialize)]
struct Unresolved {
    address: Address,
    name: Option<String>,
}

impl TryFrom<Wire> for Party {
    type Error = Refusal;
    fn try_from(w: Wire) -> Result<Party> {
        match (w.person, w.unresolved) {
            (Some(person), None) => Ok(Party::Person(person)),
            (None, Some(Unresolved { address, name })) => Ok(Party::Unresolved { address, name }),
            _ => Err(Refusal::invalid(
                "a party is a person or an unresolved address",
            )),
        }
    }
}

impl Party {
    pub fn person(&self) -> Option<&PersonId> {
        match self {
            Party::Person(p) => Some(p),
            Party::Unresolved { .. } => None,
        }
    }

    /// The address of an unresolved party.
    pub fn address(&self) -> Option<&Address> {
        match self {
            Party::Person(_) => None,
            Party::Unresolved { address, .. } => Some(address),
        }
    }
}

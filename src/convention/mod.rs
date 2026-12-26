//! The house convention, implemented for this family.
//!
//! Families share a written convention (`CONVENTIONS.md`) and its
//! machine-readable examples (`conventions/examples/*.json`), never a common
//! code library. Every family implements the convention in its own library
//! piece; this module is this family's implementation. It holds no idea of
//! the family, so it can be compared line by line with another's.
//!
//! | Module | What it fixes |
//! |---|---|
//! | [`id`] | our ids: UUID version 7 (RFC 9562), lowercase 8-4-4-4-12 |
//! | [`time`] | instants (UTC, milliseconds, RFC 3339 with `Z`), zones, dates |
//! | [`address`] | a normalised e-mail address or E.164 number |
//! | [`party`] | a person id, or an unresolved party as given |
//! | [`external`] | a product's id and the adapter's durable id map |
//! | [`envelope`] | the event envelope with cause, actor and source |
//! | [`agent`] | operations, effect classes, grants, refusal, approval, preview, idempotency |
//! | [`reference`] | a pointer into another family: family, kind, id |
//! | [`page`] | pages, cursors, and values a reader does not know |

pub mod address;
pub mod agent;
pub mod envelope;
pub mod external;
pub mod id;
pub mod page;
pub mod party;
pub mod reference;
pub mod time;

/// The result of every operation: a value, or the one refusal shape.
pub type Result<T> = std::result::Result<T, agent::Refusal>;

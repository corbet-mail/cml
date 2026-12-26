//! The mail family's kinds of id. Every id is the house id form
//! ([`crate::convention::id`]); the kind lives only in the Rust type.

use crate::convention::id::Id;

pub use crate::convention::agent::ApprovalId;
pub use crate::convention::envelope::{EnvelopeId, RunId};
pub use crate::convention::id::AnyId;
pub use crate::convention::party::PersonId;

/// The kinds, as types only.
pub mod kind {
    crate::kind!(Mailbox, "mailbox");
    crate::kind!(Folder, "folder");
    crate::kind!(Message, "message");
    crate::kind!(Thread, "thread");
    crate::kind!(Attachment, "attachment");
    crate::kind!(Draft, "draft");
    crate::kind!(Outgoing, "outgoing");
}

/// A shared mailbox.
pub type MailboxId = Id<kind::Mailbox>;
pub type FolderId = Id<kind::Folder>;
pub type MessageId = Id<kind::Message>;
pub type ThreadId = Id<kind::Thread>;
pub type AttachmentId = Id<kind::Attachment>;
pub type DraftId = Id<kind::Draft>;
pub type OutgoingId = Id<kind::Outgoing>;

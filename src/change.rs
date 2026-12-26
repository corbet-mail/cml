//! The events of the family, as the `data` of house envelopes
//! ([`crate::convention::envelope::Envelope`]).
//!
//! Types are `cml.<noun>.<past verb>`. Payloads carry ids and state only:
//! no addresses, names, subjects, texts, server messages or `Message-ID`s
//! (they name the sender's domain). The piece that does the thing emits the
//! event.
//!
//! A reader of a later release's events ignores members and types it does
//! not know ([`EventType::from_kind`] gives `None`) and takes values as
//! [`Open`](crate::convention::page::Open). What is sent is a [`Change`].

use crate::convention::agent::Context;
use crate::convention::envelope::{Actor, Cause, Envelope, EnvelopeId, RunId, Source};
use crate::convention::id::AnyId;
use crate::convention::time::Instant;
use crate::id::*;
use crate::noun::Owner;
use serde_json::json;
use std::collections::BTreeSet;

/// The event types of the family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventType {
    MessageArrived,
    MessageMoved,
    MessageDeleted,
    MailSent,
    MailBounced,
    DraftCreated,
}

impl EventType {
    pub const ALL: [EventType; 6] = [
        EventType::MessageArrived,
        EventType::MessageMoved,
        EventType::MessageDeleted,
        EventType::MailSent,
        EventType::MailBounced,
        EventType::DraftCreated,
    ];

    /// The CloudEvents `type`.
    pub fn kind(self) -> &'static str {
        match self {
            EventType::MessageArrived => "cml.message.arrived",
            EventType::MessageMoved => "cml.message.moved",
            EventType::MessageDeleted => "cml.message.deleted",
            EventType::MailSent => "cml.outgoing.sent",
            EventType::MailBounced => "cml.outgoing.bounced",
            EventType::DraftCreated => "cml.draft.created",
        }
    }

    /// The type of that name; `None` for one this release does not know,
    /// which a reader passes over.
    pub fn from_kind(kind: &str) -> Option<EventType> {
        EventType::ALL.into_iter().find(|e| e.kind() == kind)
    }

    /// The slot that emits it.
    pub fn slot(self) -> char {
        match self {
            EventType::MessageArrived | EventType::MessageMoved | EventType::MessageDeleted => 'b',
            EventType::MailSent | EventType::MailBounced | EventType::DraftCreated => 'r',
        }
    }
}

/// What happened, in one owner's store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    MessageArrived {
        owner: Owner,
        message: MessageId,
        thread: ThreadId,
        folders: BTreeSet<FolderId>,
    },
    MessageMoved {
        owner: Owner,
        message: MessageId,
        from: BTreeSet<FolderId>,
        to: BTreeSet<FolderId>,
    },
    /// Gone for good; a move to the trash is a `moved`.
    MessageDeleted {
        owner: Owner,
        message: MessageId,
    },
    MailSent {
        owner: Owner,
        outgoing: OutgoingId,
    },
    MailBounced {
        owner: Owner,
        outgoing: OutgoingId,
    },
    DraftCreated {
        owner: Owner,
        draft: DraftId,
    },
}

impl Change {
    pub fn event_type(&self) -> EventType {
        match self {
            Change::MessageArrived { .. } => EventType::MessageArrived,
            Change::MessageMoved { .. } => EventType::MessageMoved,
            Change::MessageDeleted { .. } => EventType::MessageDeleted,
            Change::MailSent { .. } => EventType::MailSent,
            Change::MailBounced { .. } => EventType::MailBounced,
            Change::DraftCreated { .. } => EventType::DraftCreated,
        }
    }

    /// The CloudEvents `type`.
    pub fn kind(&self) -> &'static str {
        self.event_type().kind()
    }

    /// The slot that emits it.
    pub fn slot(&self) -> char {
        self.event_type().slot()
    }

    /// The noun the event is about.
    pub fn subject(&self) -> AnyId {
        match self {
            Change::MessageArrived { message, .. }
            | Change::MessageMoved { message, .. }
            | Change::MessageDeleted { message, .. } => message.any(),
            Change::MailSent { outgoing, .. } | Change::MailBounced { outgoing, .. } => {
                outgoing.any()
            }
            Change::DraftCreated { draft, .. } => draft.any(),
        }
    }

    /// The payload: ids and state only.
    pub fn data(&self) -> serde_json::Value {
        match self {
            Change::MessageArrived {
                owner,
                message,
                thread,
                folders,
            } => json!({
                "owner": owner, "message": message, "thread": thread, "folders": folders,
            }),
            Change::MessageMoved {
                owner,
                message,
                from,
                to,
            } => json!({ "owner": owner, "message": message, "from": from, "to": to }),
            Change::MessageDeleted { owner, message } => {
                json!({ "owner": owner, "message": message })
            }
            Change::MailSent { owner, outgoing } | Change::MailBounced { owner, outgoing } => {
                json!({ "owner": owner, "outgoing": outgoing })
            }
            Change::DraftCreated { owner, draft } => json!({ "owner": owner, "draft": draft }),
        }
    }

    /// The envelope of this change, made in a call's context.
    pub fn envelope(
        &self,
        cx: &Context,
        at: Instant,
        adapter: Option<&str>,
    ) -> crate::Result<Envelope> {
        self.envelope_with(cx.actor.clone(), cx.cause.clone(), cx.run, at, adapter)
    }

    /// The envelope of a change no call made (something arriving, a clock).
    pub fn envelope_with(
        &self,
        actor: Actor,
        cause: Cause,
        run: Option<RunId>,
        at: Instant,
        adapter: Option<&str>,
    ) -> crate::Result<Envelope> {
        let e = Envelope {
            id: EnvelopeId::mint()?,
            at,
            source: Source::new("cml", self.slot(), adapter),
            kind: self.kind().to_owned(),
            subject: self.subject(),
            cause,
            run,
            actor,
            contract: crate::CONTRACT_MAJOR,
            data: self.data(),
        };
        e.check()?;
        Ok(e)
    }
}

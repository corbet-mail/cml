//! The nouns of the mail family. JSON member names are camelCase and follow
//! JMAP for Mail (RFC 8621) where it has one.
//!
//! A mail has no Person noun: a person belongs to the relationships family.
//! Nouns hold a [`Party`] (a person id, or an address and name as given).
//! The body of a message is in no noun: the piece that reads mail gives the
//! text on demand.
//!
//! Some invariants are refused on reading and offered as `check()` for
//! building; the fields are public, so call it before sending.

use crate::Result;
use crate::convention::address::Address;
use crate::convention::agent::Refusal;
use crate::convention::page::Open;
use crate::convention::party::Party;
use crate::convention::time::Instant;

pub use crate::convention::reference::Reference;
use crate::id::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt;

/// An [`Address`] that is a mail address, never a telephone number.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "Address", into = "Address")]
pub struct EmailAddress(Address);

impl EmailAddress {
    /// As [`Address::parse`], refusing a telephone number.
    pub fn parse(input: &str) -> Result<Self> {
        Address::parse(input)?.try_into()
    }

    pub fn address(&self) -> &Address {
        &self.0
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// What stands before the `@`, and the domain.
    pub fn parts(&self) -> (&str, &str) {
        self.as_str().split_once('@').unwrap_or((self.as_str(), ""))
    }

    /// The address without its tags: `shop+blue+red@example.org` gives
    /// `shop@example.org`. Upper and lower case stay as they were given. An
    /// address that begins with `+` has no root and no tags: it is its own.
    pub fn root(&self) -> String {
        let (local, domain) = self.parts();
        match local.split_once('+') {
            Some((root, _)) if !root.is_empty() => format!("{root}@{domain}"),
            _ => self.as_str().to_owned(),
        }
    }

    /// The tags behind the `+`, each one a level of a folder path:
    /// `shop+blue+red@example.org` gives `["blue", "red"]`. None: the mail
    /// was sent to the root and its folder is not known. Empty levels are
    /// left out.
    ///
    /// They are the sender's words: names of folders in a mail store, which
    /// has its own limits (depth, case), never names of files.
    pub fn tags(&self) -> Vec<&str> {
        let (local, _) = self.parts();
        match local.split_once('+') {
            Some((root, tags)) if !root.is_empty() => {
                tags.split('+').filter(|tag| !tag.is_empty()).collect()
            }
            _ => Vec::new(),
        }
    }
}

impl TryFrom<Address> for EmailAddress {
    type Error = Refusal;
    fn try_from(address: Address) -> Result<Self> {
        require(address.is_email(), "a mail address, not a telephone number")?;
        Ok(EmailAddress(address))
    }
}

impl From<EmailAddress> for Address {
    fn from(email: EmailAddress) -> Address {
        email.0
    }
}

impl fmt::Display for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Reads through `check`, writes as derived.
macro_rules! checked {
    ($($noun:ty),+) => {$(
        impl Serialize for $noun {
            fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
                // The derived one (`remote = "Self"`), which this wraps.
                <$noun>::serialize(self, s)
            }
        }
        impl<'de> Deserialize<'de> for $noun {
            fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
                let noun = <$noun>::deserialize(d)?;
                noun.check().map_err(serde::de::Error::custom)?;
                Ok(noun)
            }
        }
    )+};
}

checked!(Folder, Message);

fn require(rule: bool, what: &str) -> Result<()> {
    if rule {
        Ok(())
    } else {
        Err(Refusal::invalid(what))
    }
}

/// Whose mail: one person, or one shared mailbox. Every store belongs to
/// exactly one owner, and every read and write names it.
///
/// JSON: `{"person": "<uuid>"}` or `{"mailbox": "<uuid>"}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Owner {
    Person(PersonId),
    Mailbox(MailboxId),
}

/// The use of a folder that software knows (RFC 8621 mailbox roles).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FolderRole {
    Inbox,
    Archive,
    Drafts,
    Sent,
    Trash,
    Junk,
}

/// A folder of one owner. Invariants: `path` is not empty, outermost level
/// first; a role is held by at most one folder of an owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Folder {
    pub id: FolderId,
    pub owner: Owner,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Open<FolderRole>>,
    pub path: Vec<String>,
}

/// A mark on a message (RFC 8621 keywords).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flag {
    Seen,
    Answered,
    Flagged,
    Forwarded,
    Draft,
    /// A program of ours asks for a notification of this message (RFC 9979).
    /// It counts only while the message is unread.
    Notify,
}

/// The message came through a list (RFC 2369, RFC 2919).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListMark {
    /// `List-Id`, if given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// It says how to unsubscribe.
    pub unsubscribe: bool,
}

/// What the message itself says about having been written by a machine
/// (RFC 3834 `Auto-Submitted`, `Precedence: bulk`). Never guessed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Automatic {
    Generated,
    Replied,
    Bulk,
}

/// Whether the sender is who the mail says, as our own entrance saw it when
/// the mail came in (RFC 8601). A note another server wrote, or one that came
/// along inside the mail, counts for nothing: anybody can write it.
///
/// JSON: `{"state": "proven", "by": "dkim", "domain": "example.org"}`,
/// `{"state": "failed"}` or `{"state": "unknown"}`. A state this release does
/// not know is read as `unknown`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Proof {
    /// The domain of `From` is proven. Whoever sets this has checked that
    /// what was proven (the signer's domain of DKIM, the envelope's of SPF)
    /// belongs to the domain of `From`; on its own it says nothing about it.
    Proven {
        /// The method that proved it: `dmarc`, `dkim` or `spf`.
        by: String,
        /// The domain of `From`.
        domain: String,
    },
    /// The entrance looked and it did not hold.
    Failed,
    /// Nobody looked, or the note cannot be read. Whoever acts on a mail
    /// treats this like `failed`.
    #[default]
    #[serde(other)]
    Unknown,
}

impl Proof {
    /// Whether the mail is proven to come from exactly this domain. A domain
    /// below it does not count: on a shared host it belongs to a stranger.
    pub fn is_from(&self, domain: &str) -> bool {
        matches!(self, Proof::Proven { domain: proven, .. }
            if !domain.is_empty() && proven.eq_ignore_ascii_case(domain))
    }
}

/// An attachment: what it is, not its content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub id: AttachmentId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub media_type: String,
    pub size: u64,
}

/// Someone named in a received mail's header: a party, or, when the entry
/// is no valid address, the text as it stood there. Nothing is lost.
///
/// JSON: a [`Party`], or `{"written": "..."}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Correspondent {
    Party(Party),
    Written { written: String },
}

impl<'de> Deserialize<'de> for Correspondent {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        use serde::de::Error;
        let value = serde_json::Value::deserialize(d)?;
        match value.get("written") {
            None => Party::deserialize(value)
                .map(Correspondent::Party)
                .map_err(Error::custom),
            Some(serde_json::Value::String(written))
                if value.get("person").is_none() && value.get("unresolved").is_none() =>
            {
                Ok(Correspondent::Written {
                    written: written.clone(),
                })
            }
            Some(_) => Err(Error::custom(
                "a correspondent is a party or a written text",
            )),
        }
    }
}

/// A message in an owner's store. Everything but the body. Invariant:
/// `folders` is not empty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct Message {
    pub id: MessageId,
    pub owner: Owner,
    /// RFC 5322 `Message-ID`, the standard's id across systems; not ours,
    /// not unique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    pub thread: ThreadId,
    /// Never empty.
    pub folders: BTreeSet<FolderId>,
    pub from: Vec<Correspondent>,
    pub to: Vec<Correspondent>,
    pub cc: Vec<Correspondent>,
    pub bcc: Vec<Correspondent>,
    #[serde(default)]
    pub reply_to: Vec<Correspondent>,
    /// The address of ours the mail was sent to, as our own server noted it
    /// when it took the mail: `X-Original-To`, else `Delivered-To`, and only
    /// above the first `Received` line. A sender can write such lines too, and
    /// they would choose the folder. `X-Original-To` comes first because
    /// Stalwart leaves the plus part out of `Delivered-To`. `to` is only what
    /// the sender wrote there and need not name us (a list, a blind copy). It
    /// says how much is known of where the mail belongs: see
    /// [`EmailAddress::tags`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_to: Option<EmailAddress>,
    #[serde(default)]
    pub proof: Proof,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<Instant>,
    pub received_at: Instant,
    pub subject: String,
    pub size: u64,
    pub flags: BTreeSet<Open<Flag>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<ListMark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub automatic: Option<Open<Automatic>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<String>,
    pub attachments: Vec<Attachment>,
}

/// Messages of one owner that answer one another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    pub id: ThreadId,
    pub owner: Owner,
    /// The first message's subject.
    pub subject: String,
    pub message_count: u32,
    pub first_received_at: Instant,
    pub last_received_at: Instant,
}

/// What is written in a draft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftContent {
    /// The mail address it is sent as.
    pub from: EmailAddress,
    pub to: Vec<Party>,
    #[serde(default)]
    pub cc: Vec<Party>,
    #[serde(default)]
    pub bcc: Vec<Party>,
    /// Where answers should go; empty: to `from`.
    #[serde(default)]
    pub reply_to: Vec<Party>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub subject: String,
    pub text: String,
    /// An iCalendar object for a `text/calendar` part (iMIP).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
    /// The `Message-ID` this answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<String>,
}

/// A mail written and not yet sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub id: DraftId,
    pub owner: Owner,
    #[serde(flatten)]
    pub content: DraftContent,
}

/// Where a mail on its way stands. It only moves forward: queued, sent,
/// then delivered or bounced; a queued mail may bounce directly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum OutgoingState {
    Queued,
    /// Handed to the next server.
    Sent,
    Delivered,
    Bounced {
        /// The other server's words; personal, never in an event.
        reason: String,
    },
}

impl OutgoingState {
    /// Whether a mail in this state may become `next`.
    pub fn may_become(&self, next: &OutgoingState) -> bool {
        use OutgoingState as S;
        matches!(
            (self, next),
            (S::Queued, S::Sent | S::Bounced { .. }) | (S::Sent, S::Delivered | S::Bounced { .. })
        )
    }
}

/// A mail that was asked to be sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Outgoing {
    pub id: OutgoingId,
    pub owner: Owner,
    /// The draft it was; that draft is gone.
    pub draft: DraftId,
    /// The RFC 5322 `Message-ID` it carries.
    pub message_id: String,
    pub from: EmailAddress,
    pub to: Vec<Party>,
    pub cc: Vec<Party>,
    pub bcc: Vec<Party>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub subject: String,
    #[serde(flatten)]
    pub state: OutgoingState,
    pub queued_at: Instant,
    pub updated_at: Instant,
}

impl Folder {
    pub fn check(&self) -> Result<()> {
        require(!self.path.is_empty(), "a folder has a path")
    }
}

impl Message {
    pub fn check(&self) -> Result<()> {
        require(!self.folders.is_empty(), "a message is in a folder")
    }
}

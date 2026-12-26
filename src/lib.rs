//! The mail family's contract.
//!
//! This crate is the root of the mail family and its library. It is thin,
//! runs nothing and does no I/O. It holds what more than one piece of the
//! family needs:
//!
//! * the house convention as the mail family implements it
//!   ([`convention`]): ids, time, addresses, parties, outside ids, the event
//!   envelope and the agent conventions; it holds no mail idea;
//! * the shared nouns ([`noun`]) and their ids ([`id`]);
//! * paging and the record of changes ([`page`]);
//! * the events ([`change`]);
//! * the letters ([`Slot`]).
//!
//! It holds no operations: each piece has its own interface, stand-in and
//! contract tests, and depends on this crate. No model and no guessing: the
//! same input gives the same answer.
//!
//! The nouns hold personal data: their `Debug` output does not belong in a
//! log.

pub mod change;
pub mod convention;
pub mod id;
pub mod noun;
pub mod page;

pub use convention::Result;
pub use convention::agent::{Code, Refusal};

/// The version of the contract.
pub const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The major version events carry (0 until 1.0).
pub const CONTRACT_MAJOR: u16 = 0;

/// How settled a slot's interface is. The interfaces live in the pieces; this
/// root says what it knows of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stability {
    /// Operations are written down and tested; they may still change
    /// before 1.0, with a version bump.
    Draft,
    /// Only the promise is written down; operations are written when
    /// something first needs them.
    Unstable,
    /// The letter carries no trait (shared code, the concepts).
    NoInterface,
}

/// The 26 slots of the family, one per letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slot {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
}

impl Slot {
    /// Every slot, in letter order.
    pub const ALL: [Slot; 26] = [
        Slot::A,
        Slot::B,
        Slot::C,
        Slot::D,
        Slot::E,
        Slot::F,
        Slot::G,
        Slot::H,
        Slot::I,
        Slot::J,
        Slot::K,
        Slot::L,
        Slot::M,
        Slot::N,
        Slot::O,
        Slot::P,
        Slot::Q,
        Slot::R,
        Slot::S,
        Slot::T,
        Slot::U,
        Slot::V,
        Slot::W,
        Slot::X,
        Slot::Y,
        Slot::Z,
    ];

    /// The slot's letter.
    pub fn letter(self) -> char {
        (b'a' + self as u8) as char
    }

    /// The slot's piece name: the family prefix and the letter.
    pub fn piece(self) -> String {
        format!("cml{}", self.letter())
    }

    /// The letter's meaning.
    pub fn promise(self) -> &'static str {
        match self {
            Slot::A => {
                "Agent: the AI and agentic part (triage, drafting), the interface agents use."
            }
            Slot::B => "Box: mailboxes, personal and team, sharing, who may send as whom.",
            Slot::C => "Checks, canary, command line.",
            Slot::D => "Desktop: the bar integration, new-mail indicator and the small client.",
            Slot::E => "Events: mail events for other systems (machine-readable).",
            Slot::F => "Filter: spam rules, sieve scripts and blocklists as declared data.",
            Slot::G => "Gateway: the inbound path.",
            Slot::H => "Hooks: mail coming in that triggers something.",
            Slot::I => "Import: bringing in a person's old mail from another provider.",
            Slot::J => "Journal: long-term archive copies and retention.",
            Slot::K => "Keys: DKIM keys and certificates, their rotation.",
            Slot::L => "Library: code the others share, such as the JMAP client.",
            Slot::M => "Monitoring: metrics, message tracing, probes, alert rules.",
            Slot::N => {
                "Notify: notices to people about mail (new-mail push, digests, bounce notices)."
            }
            Slot::O => "Lists and newsletters.",
            Slot::P => "Plan: the declaration turned into the plan, applied, drift reported.",
            Slot::Q => "Queue: the spool, retries, dead letters, the watchdog.",
            Slot::R => "Relay, the mailer: outbound sender with its provider ladder.",
            Slot::S => "Secure: encryption and signing for users (S/MIME, PGP, key lookup).",
            Slot::T => "Templates: for system and product mail, and a send interface for our apps.",
            Slot::U => {
                "User management: people and groups from the directory, sign-in through the identity provider."
            }
            Slot::V => "Verify: checks from outside (SPF, DKIM, DMARC).",
            Slot::W => "Web: the webmail side.",
            Slot::X => "Exchange: the routing policy, which domain and provider carries what.",
            Slot::Y => "Yard: the concepts and the reasons.",
            Slot::Z => "Zone: the DNS records for mail (MX, SPF, DKIM, DMARC, autoconfig).",
        }
    }

    /// How settled the slot's interface is.
    pub fn stability(self) -> Stability {
        match self {
            Slot::L | Slot::Y => Stability::NoInterface,
            _ => Stability::Unstable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_a_piece_and_a_promise() {
        let letters: String = Slot::ALL.iter().map(|s| s.letter()).collect();
        assert_eq!(letters, "abcdefghijklmnopqrstuvwxyz");
        assert_eq!(Slot::R.piece(), "cmlr");
        assert!(Slot::ALL.iter().all(|s| !s.promise().is_empty()));
    }
}

//! Addresses: how a party is reached.
//!
//! An e-mail address is an RFC 5322 `addr-spec`, a telephone number is
//! E.164, so that every family reads the same standard forms. The text form
//! is the plain address (`a@example.org`, `+41441234567`), as JSContact's
//! `address` and `number` carry it; a `mailto:` (RFC 6068) or `tel:` (RFC 3966) URI is written only
//! where a standard member wants a URI (JSCalendar `sendTo`).
//!
//! * e-mail: an `addr-spec` in the dot-atom subset whose characters need no
//!   percent-encoding in `mailto:`. Normalisation: surrounding blanks and a
//!   `mailto:` prefix dropped (no `%XX` decoding), the DOMAIN lowercased
//!   (domains are case-blind); the local part is kept exactly as given
//!   (RFC 5321 lets it be case sensitive) and holds only letters, digits,
//!   `!$'*+-_~` and single dots inside. ASCII only (an internationalised
//!   domain arrives as `xn--`); one `@`; local part 1 to 64 characters; a
//!   domain with a dot and no empty label; at most 254 characters after the
//!   scheme. Deciding that two addresses are one person is the relationships
//!   family's job, not this type's.
//! * telephone (`tel:`, or a leading `+` and no `@`): an E.164 number: `+` and 2 to 15 digits, the first not
//!   `0`. A `tel:` prefix, blanks, `-`, `.`, `(` and `)` in the input are
//!   dropped.
//!
//! The JSON form is always the normal plain address.

use super::Result;
use super::agent::Refusal;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// What an [`Address`] reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AddressKind {
    Email,
    Phone,
}

/// A checked address in normal form. Only [`Address::parse`] builds one, so
/// every value can be written and read back.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Address {
    kind: AddressKind,
    /// The `addr-spec`, or the E.164 number with its `+`; no scheme.
    text: String,
}

fn strip_scheme<'a>(s: &'a str, scheme: &str) -> Option<&'a str> {
    match s.get(..scheme.len()) {
        Some(p) if p.eq_ignore_ascii_case(scheme) => Some(&s[scheme.len()..]),
        _ => None,
    }
}

/// Local-part characters allowed without `%XX` in a `mailto:` URI (RFC 6068).
fn is_local_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!$'*+-_~".contains(&b)
}

impl Address {
    pub fn parse(input: &str) -> Result<Self> {
        let s = input.trim();
        if let Some(rest) = strip_scheme(s, "tel:") {
            return Self::phone(rest);
        }
        if s.starts_with('+') && !s.contains('@') {
            return Self::phone(s);
        }
        let bad = || Refusal::invalid("e-mail address: RFC 5322 addr-spec");
        let s = strip_scheme(s, "mailto:").unwrap_or(s);
        if s.len() > 254 {
            return Err(bad());
        }
        let Some((local, domain)) = s.split_once('@') else {
            return Err(bad());
        };
        let ok = !local.is_empty()
            && local.len() <= 64
            && !local.starts_with('.')
            && !local.ends_with('.')
            && !local.contains("..")
            && local.bytes().all(|b| b == b'.' || is_local_char(b))
            && !domain.contains('@')
            && domain.contains('.')
            && domain.split('.').all(|l| {
                !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            });
        if ok {
            Ok(Address {
                kind: AddressKind::Email,
                text: format!("{local}@{}", domain.to_ascii_lowercase()),
            })
        } else {
            Err(bad())
        }
    }

    fn phone(s: &str) -> Result<Self> {
        let digits: String = s
            .strip_prefix('+')
            .unwrap_or("")
            .chars()
            .filter(|c| !matches!(c, ' ' | '-' | '.' | '(' | ')'))
            .collect();
        let ok = (2..=15).contains(&digits.len())
            && digits.bytes().all(|b| b.is_ascii_digit())
            && !digits.starts_with('0');
        if ok {
            Ok(Address {
                kind: AddressKind::Phone,
                text: format!("+{digits}"),
            })
        } else {
            Err(Refusal::invalid(
                "telephone number: E.164, + and 2 to 15 digits",
            ))
        }
    }

    pub fn kind(&self) -> AddressKind {
        self.kind
    }

    /// The plain address (the text form).
    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn is_email(&self) -> bool {
        self.kind == AddressKind::Email
    }
}

/// The normal plain form.
impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Address {
    /// The URI form, for members that want one (JSCalendar `sendTo`).
    pub fn uri(&self) -> String {
        match self.kind {
            AddressKind::Email => format!("mailto:{}", self.text),
            AddressKind::Phone => format!("tel:{}", self.text),
        }
    }
}

impl Serialize for Address {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        let a = Address::parse(&s).map_err(serde::de::Error::custom)?;
        if a.to_string() == s {
            Ok(a)
        } else {
            Err(serde::de::Error::custom("address is not in normal form"))
        }
    }
}

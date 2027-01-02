//! Plain behaviour of the shared nouns, the paging types and the events.

use cml::change::{Change, EventType};
use cml::convention::address::Address;
use cml::convention::agent::{Context, IdempotencyKey};
use cml::convention::envelope::{Actor, Cause, Envelope};
use cml::convention::external::External;
use cml::convention::time::Instant;
use cml::id::*;
use cml::noun::{
    Correspondent, Draft, DraftContent, EmailAddress, Flag, Folder, FolderRole, Message, Outgoing,
    OutgoingState, Owner, Proof, Reference,
};
use cml::page::{Changes, Cursor, How, MAX_PAGE, Noun, Open, Page, PageRequest};
use cml::{Code, Slot, Stability};
use serde_json::json;
use std::collections::BTreeSet;

fn person() -> Owner {
    Owner::Person(PersonId::mint().expect("mint"))
}

#[test]
fn an_owner_is_a_person_or_a_shared_mailbox() {
    let id = AnyId::for_test(1);
    for (tag, owner) in [
        ("person", Owner::Person(PersonId::from(id))),
        ("mailbox", Owner::Mailbox(MailboxId::from(id))),
    ] {
        let text = json!({ tag: id });
        assert_eq!(serde_json::to_value(owner).expect("json"), text);
        assert_eq!(serde_json::from_value::<Owner>(text).expect("owner"), owner);
    }
    assert!(serde_json::from_value::<Owner>(json!({ "team": id })).is_err());
}

#[test]
fn a_draft_is_one_flat_object() {
    let v = json!({
        "id": AnyId::for_test(3),
        "owner": { "person": AnyId::for_test(1) },
        "from": "a@example.org",
        "to": [{ "unresolved": { "address": "b@example.org" } }],
        "cc": [],
        "bcc": [],
        "replyTo": [],
        "attachments": [],
        "subject": "s",
        "text": "t",
    });
    let draft: Draft = serde_json::from_value(v.clone()).expect("draft");
    let content: &DraftContent = &draft.content;
    assert_eq!(content.subject, "s");
    assert_eq!(serde_json::to_value(&draft).expect("json"), v);
}

#[test]
fn an_outgoing_mail_only_moves_forward() {
    use OutgoingState as S;
    let bounced = S::Bounced { reason: "r".into() };
    let all = [S::Queued, S::Sent, S::Delivered, bounced.clone()];
    let allowed = [
        (S::Queued, S::Sent),
        (S::Queued, bounced.clone()),
        (S::Sent, S::Delivered),
        (S::Sent, bounced),
    ];
    for from in &all {
        for to in &all {
            let want = allowed.contains(&(from.clone(), to.clone()));
            assert_eq!(from.may_become(to), want, "{from:?} to {to:?}");
        }
    }
}

#[test]
fn a_page_is_1_to_500_items() {
    for limit in [1, MAX_PAGE] {
        assert!(PageRequest::first(limit).check().is_ok());
    }
    for limit in [0, MAX_PAGE + 1] {
        let asked = PageRequest::after(Cursor::new("c"), limit);
        assert_eq!(asked.check().map_err(|e| e.code), Err(Code::Invalid));
    }
    let end = Page::<u8> {
        items: vec![1],
        next: None,
    };
    assert_eq!(
        serde_json::to_value(end).expect("json"),
        json!({ "items": [1] })
    );
}

#[test]
fn every_event_is_a_well_formed_envelope_of_ids_and_state() {
    let owner = person();
    let message = MessageId::mint().expect("mint");
    let outgoing = OutgoingId::mint().expect("mint");
    let folders = BTreeSet::from([FolderId::mint().expect("mint")]);
    let outside = External::new("test", "call", "1").expect("external");
    let cx = Context {
        actor: Actor::Outside(outside.clone()),
        cause: Cause::Outside(outside),
        run: None,
        key: IdempotencyKey::new("k").expect("key"),
    };
    let events = [
        (
            "cml.message.arrived",
            Change::MessageArrived {
                owner,
                message,
                thread: ThreadId::mint().expect("mint"),
                folders: folders.clone(),
            },
        ),
        (
            "cml.message.moved",
            Change::MessageMoved {
                owner,
                message,
                from: folders.clone(),
                to: folders,
            },
        ),
        (
            "cml.message.deleted",
            Change::MessageDeleted { owner, message },
        ),
        ("cml.outgoing.sent", Change::MailSent { owner, outgoing }),
        (
            "cml.outgoing.bounced",
            Change::MailBounced { owner, outgoing },
        ),
        (
            "cml.draft.created",
            Change::DraftCreated {
                owner,
                draft: DraftId::mint().expect("mint"),
            },
        ),
    ];
    let at = Instant::parse("2027-01-04T00:00:00Z").expect("instant");
    for (kind, change) in events {
        let e = change.envelope(&cx, at, None).expect("envelope");
        assert_eq!(e.kind, kind);
        assert_eq!(EventType::from_kind(kind), Some(change.event_type()));
        assert_eq!(e.subject, change.subject());
        assert_eq!(e.data["owner"], serde_json::to_value(owner).expect("json"));
        let wire = serde_json::to_value(&e).expect("json");
        assert_eq!(wire["source"], format!("/cml/{}", change.slot()));
    }
}

#[test]
fn no_slot_has_its_interface_in_the_root() {
    for slot in Slot::ALL {
        let none = matches!(slot, Slot::L | Slot::Y);
        assert_eq!(slot.stability() == Stability::NoInterface, none);
        assert_ne!(slot.stability(), Stability::Draft);
    }
}

#[test]
fn a_reader_keeps_working_when_an_event_grows() {
    let wire = json!({
        "specversion": "1.0",
        "id": AnyId::for_test(5),
        "source": "/zzqx/a",
        "type": "zzqx.widget.polished",
        "subject": AnyId::for_test(6),
        "time": "2027-01-04T00:00:00Z",
        "datacontenttype": "application/json",
        "origin": "test/call/1",
        "actor": "rule/zzqx.a.polish",
        "contract": 0,
        "laterattribute": "x",
        "data": {
            "about": { "family": "zzqx", "kind": "widget", "id": AnyId::for_test(6), "later": 1 },
            "laterMember": { "kind": "unheard_of" },
        },
    });
    let e: Envelope = serde_json::from_value(wire).expect("read");
    assert_eq!(e.kind, "zzqx.widget.polished");
    assert_eq!(EventType::from_kind(&e.kind), None);
    assert_eq!(e.data["laterMember"]["kind"], "unheard_of");
    let about: Reference = serde_json::from_value(e.data["about"].clone()).expect("reference");
    assert_eq!(about.kind(), "widget");
}

#[test]
fn a_change_feed_uses_the_shared_words() {
    let v = json!({
        "items": [{ "noun": "message", "id": AnyId::for_test(7), "how": "removed" }],
        "next": "n",
        "more": false,
    });
    let changes: Changes = serde_json::from_value(v.clone()).expect("changes");
    assert_eq!(changes.items[0].how, Open::Known(How::Removed));
    assert_eq!(serde_json::to_value(changes).expect("json"), v);
}

#[test]
fn a_page_of_changes_with_an_unknown_noun_reads() {
    let v = json!({
        "items": [{ "noun": "later_noun", "id": AnyId::for_test(7), "how": "later_how" }],
        "next": "n",
        "more": false,
    });
    let changes: Changes = serde_json::from_value(v.clone()).expect("changes");
    assert_eq!(
        changes.items[0].noun,
        Open::<Noun>::Unknown("later_noun".into())
    );
    assert_eq!(serde_json::to_value(changes).expect("json"), v);
}

#[test]
fn unknown_roles_and_flags_are_kept() {
    let v = json!({
        "id": AnyId::for_test(3),
        "owner": { "person": AnyId::for_test(1) },
        "role": "later_role",
        "path": ["a"],
    });
    let folder: Folder = serde_json::from_value(v.clone()).expect("folder");
    assert_eq!(
        folder.role,
        Some(Open::<FolderRole>::Unknown("later_role".into()))
    );
    assert_eq!(serde_json::to_value(folder).expect("json"), v);
    let flags: BTreeSet<Open<Flag>> =
        serde_json::from_value(json!(["seen", "later_flag"])).expect("flags");
    assert!(flags.contains(&Flag::Seen.into()));
    assert_eq!(serde_json::to_string(&Flag::Notify).unwrap(), "\"notify\"");
    assert_eq!(flags.len(), 2);
}

#[test]
fn a_header_entry_that_is_no_address_is_kept() {
    for v in [
        json!({ "written": "Undisclosed recipients:;" }),
        json!({ "person": AnyId::for_test(1) }),
        json!({ "unresolved": { "address": "a@example.org" } }),
    ] {
        let c: Correspondent = serde_json::from_value(v.clone()).expect("a correspondent");
        assert_eq!(serde_json::to_value(c).expect("json"), v);
    }
    for v in [
        json!({}),
        json!({ "written": "x", "person": AnyId::for_test(1) }),
    ] {
        assert!(serde_json::from_value::<Correspondent>(v).is_err());
    }
}

#[test]
fn a_draft_takes_attachments_and_reply_to_and_is_from_a_mail_address() {
    let mut v = json!({
        "from": "a@example.org",
        "to": [],
        "replyTo": [{ "unresolved": { "address": "b@example.org" } }],
        "attachments": [{ "id": AnyId::for_test(8), "mediaType": "text/plain", "size": 1 }],
        "subject": "s",
        "text": "t",
    });
    let content: DraftContent = serde_json::from_value(v.clone()).expect("content");
    assert_eq!((content.reply_to.len(), content.attachments.len()), (1, 1));
    v["from"] = json!("+41441234567");
    assert!(serde_json::from_value::<DraftContent>(v).is_err());
}

#[test]
fn a_mail_is_sent_as_a_mail_address_only() {
    let email = EmailAddress::parse("mailto:a@Example.org").expect("a mail address");
    assert_eq!(email.as_str(), "a@example.org");
    assert!(email.address().is_email());
    assert!(EmailAddress::parse("+41441234567").is_err());
    let phone = Address::parse("+41441234567").expect("a number");
    assert!(EmailAddress::try_from(phone).is_err());
    let mut outgoing = json!({
        "id": AnyId::for_test(9), "owner": { "person": AnyId::for_test(1) },
        "draft": AnyId::for_test(3), "messageId": "m@example.org", "from": "a@example.org",
        "to": [], "cc": [], "bcc": [], "subject": "s", "state": "queued",
        "queuedAt": "2027-01-04T00:00:00Z", "updatedAt": "2027-01-04T00:00:00Z",
    });
    let read: Outgoing = serde_json::from_value(outgoing.clone()).expect("outgoing");
    assert_eq!(read.from, email);
    outgoing["from"] = json!("+41441234567");
    assert!(serde_json::from_value::<Outgoing>(outgoing).is_err());
}

#[test]
fn a_folder_has_a_path_and_a_message_a_folder() {
    let id = AnyId::for_test(1);
    let owner = json!({ "person": id });
    let folder = json!({ "id": id, "owner": owner, "path": ["a"] });
    let mut read: Folder = serde_json::from_value(folder.clone()).expect("folder");
    read.path.clear();
    assert!(read.check().is_err());
    assert!(serde_json::from_value::<Folder>(serde_json::to_value(read).expect("json")).is_err());
    let message = json!({
        "id": id, "owner": owner, "thread": id, "folders": [id], "from": [], "to": [],
        "cc": [], "bcc": [], "receivedAt": "2027-01-04T00:00:00Z", "subject": "s", "size": 1,
        "flags": [], "attachments": [],
    });
    let mut read: Message = serde_json::from_value(message).expect("message");
    assert_eq!(read.check(), Ok(()));
    read.folders.clear();
    assert!(read.check().is_err());
    assert!(serde_json::from_value::<Message>(serde_json::to_value(read).expect("json")).is_err());
}

fn sent_to(text: &str) -> EmailAddress {
    EmailAddress::parse(text).expect("a mail address")
}

#[test]
fn the_tags_of_an_address_are_the_levels_of_a_folder() {
    let deep = sent_to("shop+blue+red@example.org");
    assert_eq!(deep.tags(), ["blue", "red"]);
    assert_eq!(deep.root(), "shop@example.org");
    // No tag: only the mailbox is known.
    let root = sent_to("shop@example.org");
    assert!(root.tags().is_empty());
    assert_eq!(root.root(), deep.root());
    // Empty levels are no levels.
    assert_eq!(sent_to("shop++blue+@example.org").tags(), ["blue"]);
    assert!(sent_to("shop+@example.org").tags().is_empty());
}

#[test]
fn an_address_that_begins_with_a_plus_is_its_own_root() {
    for text in ["+blue@example.org", "+@example.org", "+++@example.org"] {
        let address = sent_to(text);
        assert_eq!(address.root(), text);
        assert!(address.tags().is_empty(), "{text}");
    }
}

#[test]
fn a_proof_is_for_its_own_domain_only() {
    let proof = Proof::Proven {
        by: "dkim".into(),
        domain: "news.example.org".into(),
    };
    assert!(proof.is_from("News.Example.org"));
    // Neither the domain above nor one below, nor the same letters at the end.
    for other in ["example.org", "a.news.example.org", "ws.example.org", ""] {
        assert!(!proof.is_from(other), "{other}");
    }
    assert!(!Proof::Failed.is_from("news.example.org"));
    assert!(!Proof::Unknown.is_from("news.example.org"));
}

#[test]
fn a_state_of_proof_that_is_not_known_is_read_as_unknown() {
    let later = json!({"state": "partial", "by": "x"});
    assert_eq!(
        serde_json::from_value::<Proof>(later).expect("it reads"),
        Proof::Unknown
    );
    let plain = serde_json::to_value(Proof::Unknown).expect("it writes");
    assert_eq!(plain, json!({"state": "unknown"}));
}

#[test]
fn a_message_without_proof_and_address_is_read_as_not_known() {
    let id = AnyId::for_test(9);
    let old = json!({
        "id": id, "owner": {"person": id}, "thread": id, "folders": [id],
        "from": [], "to": [], "cc": [], "bcc": [],
        "receivedAt": "2026-03-15T09:00:00Z",
        "subject": "", "size": 1, "flags": [], "attachments": [],
    });
    let mut message: Message = serde_json::from_value(old).expect("an older release's message");
    assert_eq!(
        (message.sent_to.clone(), message.proof.clone()),
        (None, Proof::Unknown)
    );
    message.sent_to = Some(sent_to("shop+blue@example.org"));
    message.proof = Proof::Proven {
        by: "dmarc".into(),
        domain: "example.org".into(),
    };
    let written = serde_json::to_value(&message).expect("it writes");
    assert_eq!(written["sentTo"], "shop+blue@example.org");
    assert_eq!(
        written["proof"],
        json!({"state": "proven", "by": "dmarc", "domain": "example.org"})
    );
    let again: Message = serde_json::from_value(written).expect("it reads what it wrote");
    assert_eq!(again, message);
}

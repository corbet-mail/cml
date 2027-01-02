//! The convention's example files, loaded as any family's test suite would
//! load them. The files are the shared thing; this is this
//! family's reading of them.

use cml::convention::address::{Address, AddressKind};
use cml::convention::agent::{
    Approval, Code, Context, Decision, Effect, Grant, IdempotencyKey, Manifest, Preview, Refusal,
};
use cml::convention::envelope::{Actor, Envelope, Source, check_operation};
use cml::convention::external::External;
use cml::convention::id::AnyId;
use cml::convention::page::{Open, Page, PageRequest};
use cml::convention::party::{Party, PersonId};
use cml::convention::reference::Reference;
use cml::convention::time::{Date, Instant, ZonedTime};
use serde_json::Value;

fn load(name: &str) -> Value {
    let path = format!("{}/conventions/examples/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn list<'a>(v: &'a Value, key: &str) -> &'a Vec<Value> {
    v[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is a list"))
}

fn s(v: &Value, key: &str) -> String {
    v[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is text"))
        .to_owned()
}

#[test]
fn ids() {
    let f = load("ids.json");
    for v in list(&f, "valid") {
        let id = AnyId::parse(&s(v, "text")).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(id.to_string(), s(v, "normal"));
        let back: AnyId = serde_json::from_value(v["text"].clone()).expect("json");
        assert_eq!(back, id);
    }
    for v in list(&f, "invalid") {
        assert!(AnyId::parse(&s(v, "text")).is_err(), "{v}");
    }
}

#[test]
fn instants() {
    let f = load("instants.json");
    for v in list(&f, "valid") {
        let i = Instant::parse(&s(v, "text")).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(Some(i.unix_ms()), v["unixMs"].as_i64(), "{v}");
        assert_eq!(i.to_string(), s(v, "normal"));
    }
    for v in list(&f, "invalid") {
        assert!(Instant::parse(&s(v, "text")).is_err(), "{v}");
    }
    // Not in the shared examples yet: `Z` stands alone.
    assert!(Instant::parse("2027-01-04T09:00:00Z01:00").is_err());
    assert!(Instant::parse("2027-01-04T09:00:00.5Z01:00").is_err());
}

/// The example files are the same in every family. A change to them is
/// carried to all of them, and then this sum is changed with it.
#[test]
fn the_examples_are_the_shared_ones() {
    let dir = format!("{}/conventions/examples", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("examples")
        .map(|f| f.expect("an entry").path())
        .collect();
    files.sort();
    // FNV-1a, 64 bit, over every name and content.
    let mut sum: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |bytes: &[u8]| {
        for &b in bytes {
            sum = (sum ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for file in files {
        add(file.file_name().expect("a name").as_encoded_bytes());
        add(&std::fs::read(&file).expect("readable"));
    }
    assert_eq!(
        sum, 0x920a_c59b_893e_ab1b,
        "conventions/examples differ from the shared ones: {sum:#018x}"
    );
}

/// A character of several bytes at any place is refused or accepted, but never ends the program.
#[test]
fn a_wide_character_anywhere_never_panics() {
    let instant = "2026-12-21T08:00:00.123+01:00";
    assert!(Instant::parse("2026-12-21T08:00:\u{20ac}0Z").is_err());
    let texts = [
        instant,
        "2026-12-21T08:00:00Z",
        "2026-12-21T08:00:00Z[Europe/Zurich]",
        "2026-12-21",
        "0190f3a0-0000-7000-8000-000000000001",
        "mailto:a@example.org",
        "tel:+41440000000",
    ];
    for text in texts {
        for wide in ["\u{e4}", "\u{20ac}", "\u{1f600}"] {
            for from in 0..=text.len() {
                // put in between, and in place of as many bytes as it has, so the length stays
                for to in [from, (from + wide.len()).min(text.len())] {
                    let t = format!("{}{wide}{}", &text[..from], &text[to..]);
                    let _ = (Instant::parse(&t), ZonedTime::parse(&t), AnyId::parse(&t));
                    let _ = (Date::parse(&t), Address::parse(&t));
                }
            }
        }
    }
}

#[test]
fn zoned_times() {
    let f = load("zoned.json");
    for v in list(&f, "valid") {
        let z = ZonedTime::parse(&s(v, "text")).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(Some(z.at.unix_ms()), v["unixMs"].as_i64(), "{v}");
        assert_eq!(z.zone.as_str(), s(v, "zone"));
        assert_eq!(z.to_string(), s(v, "normal"));
    }
    for v in list(&f, "invalid") {
        assert!(ZonedTime::parse(&s(v, "text")).is_err(), "{v}");
    }
}

#[test]
fn addresses() {
    let f = load("addresses.json");
    for v in list(&f, "valid") {
        let a = Address::parse(&s(v, "input")).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(a.to_string(), s(v, "normal"));
        let back: Address = serde_json::from_value(v["normal"].clone()).expect("normal form reads");
        assert_eq!(back, a);
    }
    for v in list(&f, "invalid") {
        assert!(Address::parse(&s(v, "input")).is_err(), "{v}");
    }
    for v in list(&f, "notNormal") {
        assert!(
            serde_json::from_value::<Address>(v.clone()).is_err(),
            "JSON holds the normal form only: {v}"
        );
    }
}

#[test]
fn parties() {
    let f = load("parties.json");
    for v in list(&f, "valid") {
        let p: Party = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(&serde_json::to_value(&p).expect("json"), v, "round trip");
    }
    for v in list(&f, "ignored") {
        assert!(
            serde_json::from_value::<Party>(v["party"].clone()).is_ok(),
            "{}",
            v["why"]
        );
    }
    for v in list(&f, "invalid") {
        assert!(serde_json::from_value::<Party>(v.clone()).is_err(), "{v}");
    }
}

#[test]
fn envelopes() {
    let f = load("envelopes.json");
    for v in list(&f, "valid") {
        let e: Envelope = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        e.check().expect("valid");
        let mut want = v.clone();
        if want.get("datacontenttype").is_none() {
            want["datacontenttype"] = "application/json".into();
        }
        assert_eq!(serde_json::to_value(&e).expect("json"), want, "round trip");
    }
    for v in list(&f, "invalid") {
        assert!(
            serde_json::from_value::<Envelope>(v["event"].clone()).is_err(),
            "{}",
            v["why"]
        );
    }
}

#[test]
fn refusals() {
    let f = load("refusals.json");
    for v in list(&f, "valid") {
        let r: Refusal = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(&serde_json::to_value(&r).expect("json"), v, "round trip");
    }
    for v in list(&f, "invalid") {
        assert!(
            serde_json::from_value::<Refusal>(v["problem"].clone()).is_err(),
            "{}",
            v["why"]
        );
    }
}

#[test]
fn manifests() {
    let f = load("manifests.json");
    for v in list(&f, "valid") {
        let m: Manifest = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(&serde_json::to_value(&m).expect("json"), v, "round trip");
    }
    for v in list(&f, "invalid") {
        assert!(
            serde_json::from_value::<Manifest>(v["manifest"].clone()).is_err(),
            "{}",
            v["why"]
        );
    }
}

#[test]
fn id_map_contract() {
    let map = cml::convention::external::MemoryIdMap::default();
    let mut test = std::pin::pin!(cml::convention::external::id_map(&map));
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    // The map in memory never waits.
    assert!(std::future::Future::poll(test.as_mut(), &mut cx).is_ready());
}

#[test]
fn a_derived_key_stays_a_key_and_two_steps_never_share_one() {
    let key = IdempotencyKey::new("k1").expect("a key");
    let step = "a\nb \"c\" \u{e9}";
    let derived = key.derive(step);
    assert_eq!(derived.as_str(), "k1/a%0Ab%20\"c\"%20%C3%A9");
    assert_eq!(IdempotencyKey::new(derived.as_str()), Ok(derived.clone()));
    assert_eq!(key.derive(step), derived);
    // What the escape writes, a step cannot write itself.
    assert_ne!(key.derive("a\nb"), key.derive("a%0Ab"));
    assert_ne!(key.derive("a/b"), key.derive("a").derive("b"));
}

#[test]
fn a_long_derived_key_keeps_its_step() {
    let long = IdempotencyKey::new(&"x".repeat(128)).expect("a key");
    let (a, b) = (long.derive("a"), long.derive("b"));
    assert_ne!(a, b);
    assert_ne!(a, long);
    assert_eq!(IdempotencyKey::new(a.as_str()), Ok(a.clone()));
    // Pinned: a stored key derives the same way in the next release.
    let pinned = format!("{}%#26207a458fb6506437c847aa772fc3ad", "x".repeat(94));
    assert_eq!(a.as_str(), pinned);
    // The cut never splits an escape, wherever it falls.
    for length in 1..=3 {
        let key = IdempotencyKey::new(&"x".repeat(length)).expect("a key");
        let derived = key.derive(&"\n".repeat(60));
        assert!(derived.as_str().len() <= 128, "{derived:?}");
        let (head, hash) = derived.as_str().split_once("%#").expect("cut");
        assert_eq!(hash.len(), 32, "{derived:?}");
        let escaped = head.split_once('/').expect("a step").1;
        assert_eq!(escaped, "%0A".repeat(escaped.len() / 3), "{derived:?}");
    }
}

#[test]
fn the_key_of_a_reaction_is_a_key() {
    let f = load("envelopes.json");
    let e: Envelope = serde_json::from_value(list(&f, "valid")[0].clone()).expect("an envelope");
    let cx = Context::reacting(Actor::rule("cal.b.paid"), &e, "a\nb");
    assert_eq!(cx.key.as_str(), format!("{}/a%0Ab", e.id));
}

#[test]
fn an_operation_names_a_slot_or_a_noun() {
    for name in ["cal.b.book", "cgs.order.submit", "cso.post.create"] {
        assert_eq!(check_operation(name), Ok(()), "{name}");
    }
    for name in [
        "order.submit",
        "cgs.Order.submit",
        "cgs..submit",
        "cgs.order",
        "cgs.a.b.c",
        "cgs.1.submit",
    ] {
        assert!(check_operation(name).is_err(), "{name}");
    }
}

#[test]
fn references() {
    let f = load("references.json");
    for v in list(&f, "valid") {
        let r: Reference = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(&serde_json::to_value(&r).expect("json"), v, "round trip");
    }
    for v in list(&f, "ignored") {
        assert!(
            serde_json::from_value::<Reference>(v["reference"].clone()).is_ok(),
            "{}",
            v["why"]
        );
    }
    for v in list(&f, "invalid") {
        assert!(
            serde_json::from_value::<Reference>(v["reference"].clone()).is_err(),
            "{}",
            v["why"]
        );
    }
}

#[test]
fn pages() {
    let f = load("pages.json");
    for v in list(&f, "requests") {
        let r: PageRequest = serde_json::from_value(v.clone()).expect("a request");
        assert_eq!(r.check(), Ok(()), "{v}");
        assert_eq!(&serde_json::to_value(&r).expect("json"), v, "round trip");
    }
    for v in list(&f, "refusedLimits") {
        let limit = v.as_u64().and_then(|n| u32::try_from(n).ok()).expect("n");
        assert!(PageRequest::first(limit).check().is_err(), "{v}");
    }
    for v in list(&f, "pages") {
        let p: Page<u32> = serde_json::from_value(v.clone()).expect("a page");
        assert_eq!(&serde_json::to_value(&p).expect("json"), v, "round trip");
    }
}

#[test]
fn an_unknown_word_is_kept() {
    let known: Open<Effect> = serde_json::from_value("read".into()).expect("known");
    assert_eq!(known.known(), Some(&Effect::Read));
    let later: Open<Effect> = serde_json::from_value("later".into()).expect("kept");
    assert_eq!(later, Open::Unknown("later".to_owned()));
    assert_eq!(serde_json::to_value(&later).expect("json"), "later");
    assert!(known < later);
}

#[test]
fn an_unknown_actor_is_kept_and_granted_nothing() {
    let actor = Actor::parse("service/later").expect("kept");
    assert_eq!(actor, Actor::Other("service/later".to_owned()));
    assert_eq!(actor.text(), "service/later");
    assert_eq!(actor.for_person(), None);
    let manifest = load("manifests.json");
    let manifest: Manifest =
        serde_json::from_value(list(&manifest, "valid")[0].clone()).expect("a manifest");
    let grant = Grant {
        for_person: PersonId::from(AnyId::for_test(1)),
        effects: vec![Effect::Read, Effect::Act, Effect::Spend],
        operations: None,
        until: None,
    };
    for operation in &manifest.operations {
        let now = Instant::from_unix_ms(0).expect("in range");
        assert_eq!(grant.decide(&actor, operation, now), Decision::NotAllowed);
    }
    // A known tag written wrongly is still an error.
    assert!(Actor::parse("person/nobody").is_err());
    assert!(Actor::Other("rule/x".to_owned()).check().is_err());
}

#[test]
fn an_unknown_problem_type_is_kept() {
    let wire = serde_json::json!({
        "type": "/problems/later", "title": "Later", "status": 418, "detail": "x",
    });
    let refusal: Refusal = serde_json::from_value(wire.clone()).expect("kept");
    assert!(matches!(refusal.code, Code::Other { .. }));
    assert_eq!(serde_json::to_value(refusal).expect("json"), wire);
}

#[test]
fn a_preview_and_an_external_id_ignore_what_they_do_not_know() {
    let preview = serde_json::json!({
        "operation": "cal.b.book", "effect": "act", "summary": "s",
        "changes": [], "decision": "allowed", "later": 1,
    });
    assert!(serde_json::from_value::<Preview>(preview).is_ok());
    let external = serde_json::json!({
        "system": "example", "kind": "message", "value": "1", "later": 1,
    });
    assert!(serde_json::from_value::<External>(external).is_ok());
}

#[test]
fn what_gives_rights_is_refused_when_unknown() {
    let id = AnyId::for_test(1);
    let grant = serde_json::json!({ "for": id, "effects": ["read"] });
    assert!(serde_json::from_value::<Grant>(grant.clone()).is_ok());
    let approval = serde_json::json!({
        "id": id, "operation": "cal.b.book", "input": {}, "for": id,
        "asked_by": format!("person/{id}"),
        "preview": {
            "operation": "cal.b.book", "effect": "act", "summary": "s",
            "changes": [], "decision": "allowed",
        },
    });
    assert!(serde_json::from_value::<Approval>(approval.clone()).is_ok());
    for (mut good, pointer) in [(grant, "/effects/0"), (approval, "/preview/effect")] {
        let is_grant = pointer == "/effects/0";
        let refused = |v: Value| {
            if is_grant {
                serde_json::from_value::<Grant>(v).is_err()
            } else {
                serde_json::from_value::<Approval>(v).is_err()
            }
        };
        let mut grown = good.clone();
        grown["later"] = 1.into();
        assert!(refused(grown), "an unknown member");
        *good.pointer_mut(pointer).expect("there") = "later".into();
        assert!(refused(good), "an unknown effect");
    }
}

#[test]
fn a_source_that_cannot_be_read_back_is_not_written() {
    let f = load("envelopes.json");
    let envelope: Envelope =
        serde_json::from_value(list(&f, "valid")[0].clone()).expect("an envelope");
    for adapter in ["", "a b", "name/1.0"] {
        let mut wrong = envelope.clone();
        wrong.source = Source::new("cal", 'b', Some(adapter));
        assert!(wrong.check().is_err(), "{adapter:?}");
    }
}

#[test]
fn an_error_never_repeats_the_value() {
    let secret = "s3cret\u{e9}";
    let with_at = "s3cret@@example";
    let errors = [
        Address::parse(with_at).expect_err("address").to_string(),
        Address::parse("+0s3cret").expect_err("phone").to_string(),
        IdempotencyKey::new("s3cret key")
            .expect_err("key")
            .to_string(),
        External::new("s3cret system", "message", "1")
            .expect_err("system")
            .to_string(),
        Actor::parse("outside/s3cret")
            .expect_err("outside")
            .to_string(),
        AnyId::parse(with_at).expect_err("id").to_string(),
        Instant::parse(secret).expect_err("instant").to_string(),
        Date::parse(secret).expect_err("date").to_string(),
        Reference::new("s3cret", "s3cret kind", AnyId::for_test(1))
            .expect_err("reference")
            .to_string(),
        check_operation(with_at).expect_err("operation").to_string(),
        serde_json::from_value::<Address>("s3cret@Example.org".into())
            .expect_err("normal form")
            .to_string(),
    ];
    for error in errors {
        assert!(!error.contains("s3cret"), "{error}");
    }
}

#[test]
fn an_address_is_read_back_as_the_kind_it_was_built() {
    for (input, kind, text) in [
        ("mailto:a@Example.org", AddressKind::Email, "a@example.org"),
        ("tel:+41 44 123 45 67", AddressKind::Phone, "+41441234567"),
    ] {
        let a = Address::parse(input).expect("an address");
        assert_eq!((a.kind(), a.as_str()), (kind, text));
        let json = serde_json::to_value(&a).expect("json");
        assert_eq!(serde_json::from_value::<Address>(json).expect("read"), a);
    }
}

#[test]
fn an_instant_and_a_date_stay_within_years_0000_to_9999() {
    let first = Instant::parse("0000-01-01T00:00:00Z").expect("first");
    let last = Instant::parse("9999-12-31T23:59:59.999Z").expect("last");
    assert_eq!(Instant::from_unix_ms(first.unix_ms()), Ok(first));
    assert_eq!(Instant::from_unix_ms(last.unix_ms()), Ok(last));
    assert!(Instant::from_unix_ms(first.unix_ms() - 1).is_err());
    assert!(Instant::from_unix_ms(last.unix_ms() + 1).is_err());
    assert!(Instant::from_unix_ms(i64::MIN).is_err());
    assert!(first.plus_ms(-1).is_err() && last.plus_ms(1).is_err());
    assert!(last.plus_ms(i64::MAX).is_err() && last.plus_minutes(i64::MAX).is_err());
    assert_eq!(
        first.plus_minutes(1).map(Instant::unix_ms),
        Ok(first.unix_ms() + 60_000)
    );
    let (first, last) = (first.utc_date().0, last.utc_date().0);
    for date in [first, last] {
        assert_eq!(
            Date::from_days_since_epoch(date.days_since_epoch()),
            Ok(date)
        );
        assert_eq!(Date::parse(&date.to_string()), Ok(date));
    }
    assert!(Date::from_days_since_epoch(first.days_since_epoch() - 1).is_err());
    assert!(Date::from_days_since_epoch(last.days_since_epoch() + 1).is_err());
}

#[test]
fn a_refusal_of_an_unknown_type_needs_no_title_or_detail() {
    let wire = serde_json::json!({ "type": "/problems/later", "status": 418 });
    let refusal: Refusal = serde_json::from_value(wire.clone()).expect("kept");
    assert_eq!(
        (refusal.reason.as_str(), refusal.to_string().as_str()),
        ("", "later")
    );
    assert_eq!(serde_json::to_value(refusal).expect("json"), wire);
    let ours = serde_json::json!({ "type": "/problems/invalid", "status": 422 });
    assert!(
        serde_json::from_value::<Refusal>(ours).is_err(),
        "no reason"
    );
}

#[test]
fn a_json_error_becomes_a_refusal_without_the_input() {
    let text = "\n \"s3cret@example.org\"";
    let error = serde_json::from_str::<Effect>(text).expect_err("not an effect");
    assert!(
        error.to_string().contains("s3cret"),
        "the decoder repeats input"
    );
    let refusal = Refusal::from_json(&error);
    assert_eq!(refusal.code, Code::Invalid);
    assert_eq!(refusal.reason, "JSON input refused at line 2, column 21");
    let parsed = serde_json::from_value::<Effect>("s3cret@example.org".into());
    let refusal = Refusal::from_json(&parsed.expect_err("not an effect"));
    assert!(!refusal.to_string().contains("s3cret"), "{refusal}");
}

#[test]
fn an_address_survives_its_text_and_its_uri() {
    // Every printable character at the start, the middle and the end.
    for c in (0x21..0x7f_u8).map(char::from) {
        for local in [format!("{c}a"), format!("a{c}b"), format!("a{c}")] {
            for input in [
                format!("{local}@example.org"),
                format!("mailto:{local}@example.org"),
            ] {
                let Ok(a) = Address::parse(&input) else {
                    continue;
                };
                let text = serde_json::to_string(&a).expect("json");
                assert_eq!(serde_json::from_str::<Address>(&text).expect(&text), a);
                assert_eq!(Address::parse(&a.uri()), Ok(a), "{input}");
            }
        }
    }
}

#[test]
fn actor_other_with_known_tag_is_not_serialized() {
    let id = PersonId::from(AnyId::for_test(1));
    let forged = Actor::Other(format!("person/{id}"));
    assert!(serde_json::to_value(&forged).is_err());
    let f = load("envelopes.json");
    let mut env: Envelope =
        serde_json::from_value(list(&f, "valid")[0].clone()).expect("an envelope");
    env.actor = forged;
    assert!(serde_json::to_value(&env).is_err());
}

#[test]
fn old_percent_mailto_does_not_decode_to_another_address() {
    assert!(Address::parse("mailto:a%2Fb@example.org").is_err());
    assert!(Address::parse("a%2Fb@example.org").is_err());
    assert!(Address::parse("mailto:a/b@example.org").is_err());
}

#[test]
fn other_refusal_rejects_known_problem_type() {
    let invalid = Refusal {
        code: Code::Other {
            kind: "/problems/invalid".into(),
            title: Some("Invalid input".into()),
            status: 422,
        },
        reason: "x".into(),
        approval: None,
    };
    assert!(invalid.check().is_err());
    let not_found = Refusal {
        code: Code::Other {
            kind: "/problems/not-found".into(),
            title: Some("Not found".into()),
            status: 404,
        },
        reason: "x".into(),
        approval: None,
    };
    assert!(not_found.check().is_err());
}

#[test]
fn other_refusal_with_known_problem_type_is_not_serialized() {
    let forged = Refusal {
        code: Code::Other {
            kind: "/problems/invalid".into(),
            title: Some("Invalid input".into()),
            status: 422,
        },
        reason: "x".into(),
        approval: None,
    };
    assert!(serde_json::to_value(&forged).is_err());
    let blank_known = Refusal {
        code: Code::Invalid,
        reason: " ".into(),
        approval: None,
    };
    assert!(serde_json::to_value(&blank_known).is_err());
}

#[test]
fn envelope_with_invalid_source_is_not_serialized() {
    let f = load("envelopes.json");
    let envelope: Envelope =
        serde_json::from_value(list(&f, "valid")[0].clone()).expect("an envelope");
    for adapter in ["", "a b", "name/1.0"] {
        let mut wrong = envelope.clone();
        wrong.source = Source::new("cal", 'b', Some(adapter));
        assert!(serde_json::to_value(&wrong).is_err(), "{adapter:?}");
    }
    let mut bad_family = envelope.clone();
    bad_family.source = Source {
        family: "CAL".into(),
        slot: "b".into(),
        adapter: None,
    };
    assert!(serde_json::to_value(&bad_family).is_err());
    let mut bad_slot = envelope;
    bad_slot.source = Source {
        family: "cal".into(),
        slot: "bb".into(),
        adapter: None,
    };
    assert!(serde_json::to_value(&bad_slot).is_err());
}

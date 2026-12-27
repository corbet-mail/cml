# The house convention: what families share

Families share this document and the example files under
`conventions/examples/`, never a common code library. Each family
implements the convention in its own library piece and loads the example
files in its own tests, under `src/convention/`. That code holds no idea of
its family, so one family's implementation can be compared with another's
line by line.

Every form below is an industry standard where one exists, so that tools and
people already know it. Where a standard has no member for something we
need, we use that standard's own extension mechanism and say so.

## 1. The standards

"Unverified" marks a status not checked against the publisher.

| Form | Standard | What it adds over the older one | Status and version | Our use and extensions | Example file |
|---|---|---|---|---|---|
| Id | UUID version 7, RFC 9562 | over v4: time-ordered, so new ids sort by creation and index well; over RFC 4122: obsoletes it, defines v6 to v8 | RFC 9562, Proposed Standard, May 2024 | we mint v7; we read any RFC 9562 UUID (variant `10`, versions 1 to 8) except nil and max; text form lowercase 8-4-4-4-12; the kind of noun is not in the text (the field says it); no code reads the time out of an id | `ids.json` |
| Time | RFC 9557 (RFC 3339 with a suffix: the IANA zone name in brackets), IANA tz names | over RFC 3339: the zone name travels with the instant in one string, so the wall clock is known, not only an offset | RFC 9557, Proposed Standard, April 2024 | we write `<instant>Z[<zone>]` (UTC instant, millisecond precision); we read offsets too and a critical flag `!`; refused: other suffix tags, leap seconds, finer than milliseconds; instants and dates hold the years 0000 to 9999 only, so that whatever is written can be read. Where only an instant is wanted (the CloudEvents `time` attribute, which must be RFC 3339) the plain RFC 3339 instant in UTC is written | `instants.json`, `zoned.json` |
| E-mail address | RFC 5322 `addr-spec` | | Internet Standard text, RFC 5322 (2008) | plain text form; we accept the dot-atom subset that needs no percent-encoding in `mailto:`, ASCII only, a domain with a dot; the domain is lowercased, the local part kept; `mailto:` (RFC 6068) only inside members that want a URI. We refuse characters that `mailto:` would have to percent-encode and do not decode `%XX` in `mailto:`, so nothing already written without percent-encoding can change its meaning. | `addresses.json` |
| Telephone | E.164 (ITU-T) | | ITU-T E.164 | plain `+` and 2 to 15 digits; `tel:` (RFC 3966) only inside members that want a URI | `addresses.json` |
| Person, organisation | JSContact, RFC 9553, served by JMAP for Contacts, RFC 9610 | over vCard 4: JSON, unambiguous member types, made for JMAP sync | RFC 9553 (March 2024); RFC 9610 Proposed Standard, published 2024-12-18 | owned by the relationships family; others hold a person id = the card's `uid` without `urn:uuid:`. vCard and CardDAV live only inside a border adapter | `parties.json` |
| Party (a maybe-person) | none exists | | | ours: `{"person": "<uuid>"}` or `{"unresolved": {"address", "name"?}}`, member names after JSContact | `parties.json` |
| Calendar data | JSCalendar, RFC 8984, served by JMAP for Calendars | over iCalendar: JSON, no folding or parameter escaping, structured recurrence | RFC 8984 (July 2021); JMAP for Calendars: `draft-ietf-jmap-calendars-35`, NOT an RFC (see limit 1) | the calendar family's nouns use JSCalendar member names; iCalendar, CalDAV and iTIP/iMIP text live only inside a border adapter | (the calendar crate's own tests) |
| Event envelope | CloudEvents 1.0, JSON event format | over ad-hoc webhooks: one envelope many tools already read (brokers, SDKs, gateways) | CNCF specification 1.0 (1.0.2 the latest patch release, unverified) | `id`, `source` `/<family>/<slot>[/<adapter>]`, `type` `<family>.<noun>.<past verb>`, `subject`, `time`, `datacontenttype`, `data`; extensions (lowercase, as the spec requires): `causationid`, `origin`, `correlationid`, `actor`, `contract` (section 2) | `envelopes.json` |
| Signed webhooks | Standard Webhooks | over each product's own signature scheme: one header set and one HMAC scheme for every delivery | community specification v1 (unverified) | the delivery adapter of each family's `e` slot; this library does not implement it | none yet |
| Refusal | Problem Details for HTTP APIs, RFC 9457 | over RFC 7807: obsoletes it; registry of problem types, multiple problems | RFC 9457, Proposed Standard, July 2023 | our codes are problem types `/problems/<code>` (relative until a published base is named); `status` fixed per code; extension member `approval`; a refusal of an unknown type may lack `title` and `detail` (both optional in the RFC) | `refusals.json` |
| Idempotency | IETF `Idempotency-Key` header draft | over ad-hoc retry rules: one key per request, same key and same input = same answer once | `draft-ietf-httpapi-idempotency-key-header-07` (October 2025), expiry April 2026; a later revision unverified (see limit 2) | every changing operation takes a key (1 to 128 printable ASCII; a UUID recommended); same key with other input is `conflict` | in the contract tests |
| Agent interface | Model Context Protocol (MCP) | over a tool list of our own: the protocol agents already speak; tool annotations | dated revisions; 2025-11-25 the latest known (unverified) | the manifest is a `tools/list` result: `name`, `description`, `inputSchema`, `outputSchema`, `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`); our effect class in the tool's `_meta.effect`, family and contract version in the list's `_meta` | `manifests.json` |
| Operation descriptions | JSON Schema 2020-12; OpenAPI 3.x for HTTP | 2020-12 over draft 7: `$defs`, `prefixItems`, dynamic references; OpenAPI 3.1+ uses JSON Schema 2020-12 unchanged | JSON Schema 2020-12 (current release, unverified whether a newer one is out); OpenAPI 3.2.0 (September 2025, unverified) | inputs and outputs of every operation; OpenAPI when an operation is served over HTTP; AsyncAPI only if it earns its place | in the manifests |
| Reference | none exists | | | ours: `{"family", "kind", "id"}`, a pointer to a thing another family keeps, never a copy; `id` is a house id (anything else is an external id); any well-formed family prefix; `kind` is `[a-z][a-z0-9_]*`, at most 32 | `references.json` |
| Paging | none exists for this | over offsets: stable while the list changes | | ours: a page request is `{"after"?, "limit"}`, limit 1 to 500; a page is `{"items", "next"?}`; the cursor is opaque text | `pages.json` |
| Change feed | after the `/changes` method of JMAP, RFC 8620 | over polling a list: only what changed | RFC 8620, Proposed Standard, July 2019 | ours: `{"items": [{"noun", "id", "how", "into"?}], "next", "more"}`; `noun` and `how` are words; `how` is `changed` or `removed` (a family may add, such as `merged`, and `into` then names what the thing answers as); each thing at most once, with its latest change; `next` is always present and is the next `since` | (each family's tests) |

### Limits of the standards

| # | Limit | What it means | What we do |
|---|---|---|---|
| 1 | JMAP for Calendars is not published. `draft-ietf-jmap-calendars-35` sits in the RFC Editor queue, state "blocked: reference not received" (it waits on JSCalendar-bis and the JSCalendar/iCalendar mapping drafts) | The protocol is a draft; members such as `utcStart` / `utcEnd` come from it and may still move. JSCalendar itself (RFC 8984) is about to be revised by JSCalendar-bis | The calendar nouns use RFC 8984 names where they exist and the draft's `utcStart`, `utcEnd` for instants; to be re-checked when the draft is published |
| 2 | The last revision found of the `Idempotency-Key` draft (-07) expired in April 2026 | The draft may stay expired; the practice (one opaque key per request) is common and stable | Only the practice is implemented (a key in the call context); no header handling |
| 3 | CloudEvents has no attribute for cause, run, actor | Our five extension attributes are ours; `causationid` and `correlationid` follow event-store usage, not a CNCF document | They are extensions; the examples mark them |
| 4 | CloudEvents `time` must be RFC 3339; an RFC 9557 string is not one | The envelope cannot carry the zone in `time` | `time` is a plain UTC instant; a zone, where it matters, is in `data` or the noun |
| 5 | Our e-mail and telephone forms are subsets: ASCII dot-atom characters safe unencoded in `mailto:`, a dotted domain | Internationalised addresses (SMTPUTF8, RFC 6531), quoted local parts, and characters needing `%XX` in `mailto:` are refused | Listed in `addresses.json` as invalid with the reason |
| 6 | Strict JSCalendar wants `start` as a local date-time plus `timeZone` and `duration`; computing the local time needs zone rules | Our stored form is the UTC instant plus the zone; the local `start` is written by the store adapter, which has zone rules | The calendar's JSON uses `utcStart`/`utcEnd`/`timeZone` (JMAP for Calendars) for timed events and `start`/`showWithoutTime`/`duration` for whole days |
| 7 | Standard Webhooks is a community specification, not an IETF or W3C one | Fine for the purpose | This library does not implement it |

## 2. The envelope's extension attributes

| Extension | Type | Meaning |
|---|---|---|
| `causationid` | String (a UUID) | the `id` of the event this one reacted to |
| `origin` | String `<system>/<kind>/<value>` | instead of `causationid`: an outside stimulus (a web request, a product's webhook, a stranger's mail). Exactly one of the two is present. The value is an adapter's opaque id, never a Message-ID or an address |
| `correlationid` | String (a UUID) | the run of a process: the same on every event the run causes |
| `actor` | String | `person/<uuid>`, `agent/<uuid of the person>/<agent name>`, `rule/<family>.<slot or noun>.<rule>`, `outside/<system>/<kind>/<value>`; a reader keeps any other tag and grants it nothing |
| `contract` | Integer | the major version of the emitting family's contract |

Rules: `data` is a JSON object of ids and state, never other people's
personal fields; a receiver that needs them reads them through an
authorised operation. A receiver handles each `id` once.

## 3. The agent conventions

| Rule | Form |
|---|---|
| Operation names | `<family>.<slot>.<verb>`, for example `cal.b.book`; a family whose root has no slots names the noun, `cgs.order.submit` |
| Effect classes | `read` < `propose` < `act` < `send-outside` < `spend`; MCP annotations follow from them (`readOnlyHint` = read, `openWorldHint` = send-outside or spend) |
| Acting for a person | a caller acts for a person within a grant (`for`, `effects`, optional `operations`, optional `until`); an agent's actor is `agent/<person>/<name>` |
| Refusal | one shape, RFC 9457, codes `not_allowed`, `needs_approval`, `invalid`, `not_found`, `conflict`, `unavailable` |
| Approval | an ungranted `send-outside` or `spend` is refused `needs_approval` with an approval id; the person gives or refuses it in a call of their own; the run continues caused by that decision |
| Preview | every operation above `propose` offers a preview that changes nothing |
| Safe to repeat | every changing operation takes an idempotency key |

## 4. Using the examples

Each file has `valid` and `invalid` lists; `invalid` entries say why.
A family's test suite reads each file, parses every valid entry, checks its
normal form where one is given, round-trips it through its JSON, and checks
that every invalid entry is refused. `tests/it/conventions.rs` is this
family's reading; it also holds a sum of the files, so that a copy that
drifts is noticed.

## 5. Growth

Within one contract major version a link survives growth on either side.

| Side | Rule |
|---|---|
| Reader | ignores members and event types it does not know; keeps an unknown actor tag (granted nothing) and an unknown problem type; passes unknown words on; never fails on them |
| Sender | sends only what its contract defines, checked strictly |
| Words | whatever may grow is written as one word |
| Rights | on purpose, a grant and an approval with an unknown member, and any unknown effect class, are REFUSED: they give rights |
| States | states and directions are closed: a new one is a new major version |

No error text of this convention repeats a value that can be personal: it
names the rule that failed.

The text of a JSON decoding error is not one of ours and can repeat input
(an unknown word, a value of the wrong type). It must be neither logged nor
returned: turn it into a refusal that gives the position only
(`Refusal::from_json`).

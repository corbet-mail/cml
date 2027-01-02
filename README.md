# cml: the mail family's root

<!-- ccid:security:begin (rendered by ccid render; do not edit by hand) -->
**Security and dependencies:** watched by Renovate (with OSV vulnerability alerts); an update is merged only when its tests pass. See the [security policy](SECURITY.md).
<!-- ccid:security:end -->

`cml` is the root of the mail family and its library. It runs nothing and does
no I/O. It holds what more than one piece of the family, and every system
working with mail, agrees on.

## Four layers

| Layer | What it is | Here |
|---|---|---|
| Our thinking | a family is the keeper of one kind of data; families are woven together by pointers and events, never by copies | this document |
| Our processes | what happens to mail, as plain reactions to events | the event names |
| Common protocols | the standards every form stands on | `CONVENTIONS.md` |
| Open source software | replaceable products behind adapters | never named in this crate |

## The model in one page

```
 standards     UUIDv7 · RFC 3339 / 9557 time · addr-spec / E.164 · JMAP for Mail
               · CloudEvents · RFC 9457 · MCP · JSON Schema
     ^
 cml           convention · shared nouns · event names · paging and changes
     ^
 pieces        cmlb, cmlr, cmlk, ...: each its own trait, stand-in and
               contract tests
     ^
 adapters      only an adapter speaks to a product
```

| Noun | What it is |
|---|---|
| `Owner` | whose mail: a person id, or a shared mailbox; every store belongs to one |
| `EmailAddress` | an address that is a mail address: what a mail is sent as |
| `Folder` | role and path, the path never empty |
| `Message` | everything about a mail but its body; in at least one folder; also the address of ours it was sent to (its tags are a folder path) and whether the sender is proven |
| `Thread` | messages that answer one another |
| `Draft` | a mail written and not yet sent |
| `Correspondent` | someone in a header: a party, or the text as written when it is no address |
| `Outgoing` | a sent mail and its state: queued, sent, delivered, bounced |
| `Reference` | a pointer into another family: family, kind, id (a house id) |

Lists are paged by an opaque cursor; a keeper answers "what changed since this
cursor". Events carry ids and state only:
`cml.message.arrived`, `cml.message.moved`, `cml.message.deleted` (for good,
not the move to the trash), `cml.outgoing.sent`, `cml.outgoing.bounced`,
`cml.draft.created`. Their data is defined in `change::Change`.

A change feed names each thing once, with its latest change: `changed` or
`removed`.

A link survives growth on either side: a reader ignores or passes on members,
event types and kinds it does not know. What is sent is checked strictly. A
reference accepts any well formed family prefix.

Families share the convention (`CONVENTIONS.md` and `conventions/examples/`),
not a code library. This crate implements it in `src/convention/`.

## The slots

The root holds no operations. A letter's interface is written in its own
piece, when something first needs it (`Slot`, `Stability`).

| | meaning |
|---|---|
| a | agent: the AI part (triage, drafting), the interface agents use |
| b | box: mailboxes, folders, reading mail, sharing, who may send as whom |
| c | checks, canary, command line |
| d | desktop: the bar indicator and the small client |
| e | events: mail events for other systems |
| f | filter: spam rules, sieve scripts and blocklists as declared data |
| g | gateway: the inbound path |
| h | hooks: incoming mail that triggers something |
| i | import of old mail |
| j | journal: long-term archive copies and retention |
| k | keys: DKIM keys and certificates, their rotation |
| l | library: code the others share |
| m | monitoring: metrics, message tracing, probes, alert rules |
| n | notify: notices to people about mail |
| o | lists and newsletters |
| p | plan: the declaration turned into the plan, applied, drift reported |
| q | queue: the spool, retries, dead letters, the watchdog |
| r | relay: sending |
| s | secure: encryption and signing for users |
| t | templates, and a send interface for apps |
| u | users: people and groups from the directory, sign-in |
| v | verify: checks from outside (SPF, DKIM, DMARC) |
| w | web: the webmail side |
| x | exchange: which domain and provider carries what |
| y | yard: the concepts and the reasons |
| z | zone: the DNS records for mail |

## Use

```rust
use cml::page::PageRequest;

assert!(PageRequest::first(50).check().is_ok());
```

A piece depends on this crate and keeps its own operations.

## Dependencies

| Crate | Why |
|---|---|
| `serde` | the wire format of the contract is JSON |
| `serde_json` | the same; envelope data and agent inputs are JSON values |
| `getrandom` | the random bits of the UUIDs we mint |

## Licence

LGPL-3.0-only WITH LGPL-3.0-linking-exception; see [LICENSE.md](LICENSE.md).

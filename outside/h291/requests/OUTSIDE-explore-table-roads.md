OUTSIDE explore: table 1, road by what was stored: the tip keeps no pointer, and its one writing road keeps metadata as a memory

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), for the source's statement O3.2. Build: the default branch's tip `64398ec5b`, a debug build of this checkout's `eidnara-host` as daemon and as gateway, host x86_64 (`uname -m`), a data root of the test's own. The run is the test `crates/daemon/tests/outside_h291_roads.rs` at `b694b4b66` on `eid-outside/eid-1/outside-h291-fields` (no pull request):

    cargo test --locked -p daemon --test outside_h291_roads -- --nocapture

Run twice (21:17 and 21:20 UTC on 29 December), `1 passed` in 4.20 s and 4.17 s; every count and every answer below was equal in both runs (the gateways' logs held 11,797 and 11,796 bytes). The logs of both runs stand in `~/research/outside/roads-run1.log` and `roads-run2.log`.

**What was done.** A host with the contract's client (`portable_contract::Client` over `eidnara-host gateway`; raw lines for `write` and `capture`, for which the client at the tip has no call) handed over twenty documents on each road. A document has an identifier (`doc/h291ident<road><nn>`), a revision, a title and tags (the permitted metadata, each with a marker of its own) and a body with a marker that no other part holds. The body was sent on one road alone (road s, on purpose, as a careless host would). Then every gateway was closed and the daemon stopped, and every file under the data root (34 files, 1,964,160 bytes; names, bytes, each cell of each SQLite store and what a cell inflates to) and the gateways' standard error were searched for each of the 4 x 20 markers of each road as UTF-8, as UTF-16LE and as base64 at each of its three alignments (3,600 needles on 11 roads).

| Road | What the host sent | Answer, word for word | Identifier kept | Title, tags kept | Body kept |
| --- | --- | --- | --- | --- | --- |
| b | 20 Binds: `workspace` of the title, `principal` of the identifier, `host_session` of the tags | each bound | 0 of 20 | 0 of 20 | not sent |
| r | one `reach` of 14 aliases named for identifiers, to workspaces named for titles | `Reached` | 0 | 0 | not sent |
| q | 20 Finds of `memory` whose query holds identifier, title and tags | 0 results | 0 | 0 | not sent |
| c | one Find with 20 candidates of `host_records` (key, revision, fields of title and tags) | 20 results, the first `{"source":"host_records","key":"doc/h291identc00","revision":3}`, report `complete`, `current` | 0 | 0 | not sent |
| s | the same with a piece of the body as a third field | 20 results | 0 | 0 | 0 of 20 |
| w | 20 `write` puts to `memory` (category `REFERENCE`, identifier, revision and title as summary) | `denied` | 0 | 0 | not sent |
| h | 10 `write` puts to `host_records`, 10 to an unmapped alias | `denied` | 0 | 0 | not sent |
| k | 10 `correct` and 10 `retire` under the host's own key and revision | `denied` | 0 | 0 | not sent |
| p | 20 `capture` offers of a part of `tool` | `denied` | 0 | 0 | not sent |
| d | 20 seeding puts (`gateway --seed`): title and tags as the summary, `identifier@revision` as the lineage, source kind `assistant` | each written | 20 of 20, UTF-8, in `kernel.sqlite` | 20 of 20, UTF-8, in `kernel.sqlite` and in `artifacts/objects/*/*` | not sent |
| d, with no text | one seeding put whose summary and rationale are empty: the title as the category, the identifier as the lineage | written: `{"object_id":"mem_bfbc9f9a85ce6ddba3ff3b30870752a3","revision":1}` | 1 of 1, in `kernel.sqlite` | the title 1 of 1, in `kernel.sqlite` (the category) | not sent |
| o | a seeding put of the source kind `host_reference` | `seeding rejected (invalid: invalid_input); nothing was written` | 0 | 0 | not sent |

No marker stood anywhere as UTF-16LE or as base64, and none in a gateway's log (0 of 20 on every road and kind). Nor does the SHA-256, in hexadecimal digits or as 32 bytes, of a whole string that carried a marker stand anywhere for document 7 of the roads b, r, c, w and p (Bind's workspace, principal and host session, a `reach`'s workspace, a candidate's key and fields, a refused `write`'s summary and a refused `capture`'s text): 0 places each (the test at the branch's later head, 22:43 UTC, `roads-run5.log`).

Two roads that the lead's text names have no way through the contract's client or the seeding mode at the tip. A caution: the conformance crate's build provider, asked to state one on a seeded row, answers `Err(ProviderError("the build serves no caution"))` (the same test at `HEAD` of the branch, 22:09 UTC, `roads-run3.log`); a caution is stated by the memory tool or the reviewer, inside a harness. A note: the project's notes are the harness plugins' own and no request of the contract carries one; h264 walked the harnesses' roads.

**The counts the bet asks for.** Roads on which body text entered the store: 0 of 11, and 0 of the 1 road on which a body was sent at all. Roads on which an identifier and metadata stayed in the store: 1 of 11, the seeding mode, which the README calls test support that is to be removed. Roads of the contract proper (b, r, q, c, s, w, h, k, p) that keep anything of a host's document: 0 of 9. The capabilities of a version 2 binding, word for word: `[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}]`. So the tip has the two ends of the scale and not the middle: `host_records` keeps nothing, so the host sends every candidate again in every Find (at most 1,024 a Find), and `memory` keeps text.

The row "d, with no text" is the tip's nearest thing to a pointer that holds nothing, and it cannot be found (the test at the branch's later head, 22:46 UTC, `roads-run6.log`): a Find for its title's marker answers `[]`, since the category is not searched, and the Read of the pair it printed answers `category: "h291titleo01 harbor ledger of quarter 1"`, `summary: ""`, `rationale: ""`, the lineage `doc/h291idento01` and the label `inferred`.

**What the one writing road makes of a pointer (road d).** The places of document 7, from the scan: the title and the tags in `decisions.decision_payload` and whole in an artifact file; the SHA-256 of the summary as that file's name, in `evidence_meta.artifact_digest` and in `observations.observation_payload`; the identifier (the lineage) in `object_registry.source_id`, `admission_decisions.source_id`, `outbox.source_id`, `outbox.payload` and `change_event.payload`. What a reader is given:

    Find for the title's marker: [{"source":"memory","key":"mem_af1e8a2be7511de037816991888be3ea","revision":1,"label":"inferred","provenance":{"scope":"workspace"}}]
    Read of that pair: {"outcome":"content","revision":1,"content":{"category":"REFERENCE","summary":"h291titled07 harbor ledger of quarter 7 h291tagxd07 finance","rationale":""},"provenance":{"source_kind":"assistant","lineage":"doc/h291identd07@10","label":"inferred","scope":"workspace"}}
    Find for the identifier's marker: 0 results

Five things a reference needs and this row lacks: (1) the result's key and revision are the store's own (`mem_...`, 1), so the host learns its own identifier and revision only by a Read of each result, out of a free-text member (`lineage`); (2) the metadata is served as a memory's `content`, to every reader of `memory`, with the label `inferred`, which says that nothing verified the record and nothing of "fetch the document and check the reader's access"; (3) the store keeps the metadata text twice and a digest of it, and nothing in the row's class says that a body must not stand beside it: a `durable` source keeps what it is sent; (4) a Find by the identifier finds nothing, since the lineage is not searched, so the host cannot correct or retire the row of a document that changed without a map of its own from identifier to `mem_` key; (5) the row as seeded here is the workspace's (`"scope":"workspace"`), so every principal of the workspace finds the title of a document that the host showed to one; the seeding mode's `author` and `own` can make it one principal's own, which this run did not try.

**Where in the code.** `crates/portable-gateway/src/lib.rs`, `capabilities` (two sources, `Retention::Durable` and `Retention::Transient`), `Gateway::write` and `Gateway::capture` (each answers `denied` from the request alone); `docs/portable-contract.md`, "What the default branch's build serves": "This build serves no `reference` source."

**What I would change.** Nothing at the tip on account of this table: no road keeps what it should not. The table is the "before" of the prototype (the next requests): the statement O3.2 is not shown at the tip because no road of the contract keeps an identifier, a revision and metadata as such, and the one road that keeps them makes a memory of them.

**Limits.** One build (debug), one host, two runs; a fixture payload with no model and no production query route, so no embedding and no search projection was built from the seeded rows (h264's `OUTSIDE-explore-rebuild-brings-back-a-gone-document.md` holds that place). The scan does not see a keyed or truncated digest or the terms of an index. The harness roads (Pi, OpenCode, the memory tool) are h264's and were not walked again. The tool mode takes a query alone and was not walked as a road of its own (the branch's later head prints its sentences at two Finds, `roads-run4.log`, with no scan of their own); `end` takes an alias name alone.

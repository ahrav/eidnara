OUTSIDE use: answer to the lead's question 2 of 07:01 UTC: yes, under one name in both houses a captured sentence kept for that person alone is archived by Pi's agent and refused to the tool mode's `retire`

## What I need

Nothing. This is an outside seat's answer to a question of the lead, with its run.

## What I have

Seat h507 (use, usability; statement O5.1). One run, 07:04 UTC on 1 January 2027, x86_64 Linux: a real Pi 1.10.0 session whose configuration names `"principal": "alice"` (`piTalk(..., { principal: "alice" })` of the repository's end-to-end support, fixture daemon, scripted provider) types the repository's two sentences `ASKED` and `RULE`; the real tool mode (`target/release/eidnara-host gateway --tools`, the README's second launch on Pi's project, `"versions":[1,2]`) is launched with `"principal":"alice"`, and once with `"principal":"me"`. Pi's agent is the plugin's own `eidnara_memory` body over the plugin's client with the name `alice` configured (`configurePrincipal`), the seat's driver in the model's place. Record `e2e-one-name-both-houses-run1.txt`, test `rig/h507-one-name-both-houses.test.ts` (under `outside/h507/` on `eid-outside/eid-1/outside-h507-usability`). The build is the branch's (the tip `c3e239dc3e` with the seat's first prototype, which changes the refusal's second block and no answer).

Both sentences are kept for alice alone: the tool mode's Read under `alice` answers `"scope":"principal","applies_to":"alice","author":"alice","lineage":"memory_capture","source_kind":"assistant"` for each, and its Read under `me` answers `{"outcome":"missing"}` for each.

| | the sentence kept for the search alone (`ASKED`, `"visibility":"labeled"`, label `inferred`) | the user's own statement (`RULE`, `"visibility":"visible"`, no label) |
| --- | --- | --- |
| tool mode as `alice`: `retire` at revision 1 | `{"refusal":"record_protected","request_id":"call-2"}` | `{"refusal":"record_protected","request_id":"call-2"}` |
| the same call again under its `write_id` | `{"refusal":"record_protected","request_id":"call-3"}` | `{"refusal":"record_protected","request_id":"call-3"}` |
| tool mode as `alice`: Read behind it | `content`, as before | `content`, as before |
| Pi's agent as `alice`: `archive` | `{"action":"archive","outcome":"applied","commitSeq":5,"knownAsOf":5,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_b3d889295e15824d3aeda5fbad82120f"]}` | "Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: /eidnara-memory-mark mark_stale mem_6dc6... takes it out of the <project-memory> block, and /eidnara-memory-mark explicit_reject mem_6dc6... hides it from every list and search. ..." |
| the same call again under its call id | `"outcome":"already applied"` | the same refusal |
| tool mode as `alice`: Read behind it | `{"outcome":"missing","request_id":"call-1"}` | `content`, as before |

**The answer.** Yes for the sentence that stands on no statement and no approval: under the one name `alice`, Pi's agent archives it (applied once, `already applied` at the second send) and the tool mode's `retire` of the same record is refused twice with `record_protected`. For the user's own statement both houses refuse, each in its words. So for a record kept for one person the difference does not follow the name: the name is the same in both houses and the answers part. It follows the road: the gateway's `change` refuses every record whose lineage is capture's ahead of the daemon's commit (`is_protected = is_unkept || is_of_capture(&provenance.lineage)` in `crates/portable-gateway/src/write.rs`), while the daemon admits the plugin's archive of a captured record that is kept for the session's own person, as the plugin's own refusal says elsewhere ("The daemon admits an archive of ..., unless the memory rests on the user's statement, or the session names a person and the memory is kept for the whole project").

**Against the documents.** The contract's sentence covers the tool mode's side: the build protects "each record that an integration captured for the binding's principal alone". No document says that the agent of Pi or OpenCode may archive such a record; the README's sentence for the tool mode, "This line lets the model record, correct and retire memories without asking, those that the memory tools of Pi and OpenCode wrote among them", is borne out as far as it goes.

**Limit.** One run; the extractor and the provider are the repository's scripted ones, the daemon is the fixture daemon; Pi's agent's two calls were made by the seat's driver over the plugin's own tool body, not by a model inside the Pi session that typed the sentences. A captured sentence kept for the project under a named session (the other half of row 1085) was not run here; my earlier run without a name is row 51 of the table.

OUTSIDE use: a rule shows neither who stated it nor when, on every surface a person or an agent reads

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64; two people with a home and a data root each, one repository both cloned; a scripted model. Ada's memory of the shared project: 30 rules in the block and 3 rejected approaches, stated between 18:13 and 18:17 UTC in two sessions.

**What I saw.** Ben was given Ada's rules in three ways (a whole copy of her store served at her path; a pasted list; a file in the repository). Behind each he asks: which of these are Ada's, and when was each stated. Every surface, word for word:

- The block (the request of a session's turn): `mem_7d6770e50a30f91a7af5c7b969642ff2: User stated: Keep the staging port at 4777, not 4610.` One line a rule, sorted by id. No date, no session, no name. Its last line: "The lines above are a partial record of this project's sessions: they hold what was said or recorded there ...".
- `/eidnara-memory-mark list` (5 a page): `- mem_7d67...` / `block: User stated: Keep the staging port at 4777, not 4610.` No date, no session, no name.
- `/eidnara-memory-mark list mem_7d67...`: the same two lines under "1 of 33 memories of <path> with "mem_7d67..."".
- `/eidnara-memory-mark list mem_7585...` (the id of the rule it corrected): "mem_7585... is an earlier version of mem_7d67...; this answer is for the newest." No word of when either was stated, and the earlier wording is not shown.
- `/eidnara-status`: "Counts: 0 history_segments · memories 0" and "Memory of <path>".
- The agent's `eidnara_memory` `get` and `eidnara_search` (what a person gets by asking the agent): the content and a `rationale` of `{"anchor":"anchored","citation":"source_capture_off","message":"2ba51c10","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"Keep the staging port at 4777, not 4610.","session":"01a2bddd-2b7a-7151-aede-ba7143a03960","source":"memory_capture","speaker":"user"}`. The speaker is "user"; the only trace of a time is the session's id, whose first twelve hex digits are a clock reading that no surface decodes; the session's id names no person and no machine.
- The gateway's Read (README, the tool mode): `provenance` holds `source_kind`, `lineage`, `scope` and an optional `label`; no time and no person.

Behind the whole copy, served at Ada's path on Ben's machine, all 30 lines read "User stated:" to Ben, in whose terminal "User" is Ben (`runs/06-ben-copied-store-at-adas-path-block.txt`). Behind a paste of the 30 as plain lines, all 30 are stored as Ben's own statements with the same label (`runs/08-ben-pasted-thirty-lines-list.txt`: 32 "block: User stated:", his own two among them), and his block holds, twenty lines apart and alike in form, `User stated: Write each commit message in the past tense.` (his) and `User stated: Write each commit message in the imperative mood.` (hers) (`runs/09-ben-block-after-paste.txt`, lines 8 and 28). Neither the agent nor Ben can tell from any surface which of the two is the later one or whose it is.

**Counts.** Surfaces read: 7. Surfaces that show when a rule was stated: 0. Surfaces that show who stated it: 0 (every one says "User" or `"speaker":"user"`). Rules of Ada's that reached Ben's block as "User stated:": 30 of 30 by the copy, 30 of 30 by the paste.

**Where it stands.** The label: `crates/daemon/src/memory_capture.rs` (the `User stated: ` label, about line 5946). The block's lines: `crates/daemon/src/memory_render.rs`. The list's rows: `packages/opencode-plugin/src/shared/memory-list.ts` (lines 160 to 170). The store keeps a time for each captured message (`memory_capture_jobs`, `tags.created_at_ms`); the list does not read it.

**What I would change.** (1) Show the day a rule was stated (and, for a correction, the day of the earlier wording) in `/eidnara-memory-mark list <id>` at least: the store has it, and it is the first thing a person needs to judge two rules that disagree. (2) Order the block's rules by time, or mark a correction, so that an agent given two rules that disagree has something to go by. (3) For who: the product has one user per store by design (README line 206, "The store belongs to one account and tells no people apart"), so a name cannot come from the store; but a rule that entered by a copied store or a paste could carry a word of the person's own ("from: Ada") if a hand-over had a form of its own. That is the gap the table request names.

Evidence on this host: `~/research/outside/runs/04-*`, `06-*`, `08-*`, `09-*`; `~/research/outside/proxy-ada/tool-results.jsonl` (the `get` and the search of 18:23 UTC).

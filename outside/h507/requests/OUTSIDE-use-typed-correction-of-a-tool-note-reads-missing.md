OUTSIDE use: a correction that the person types in Pi of a note that the tool-only harness wrote leaves that harness's kept pair at `missing`, where a typed correction of a typed rule answers `changed`; no text of the tool mode says to find again

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1). Two research tests of the seat in the real harnesses (a real Pi 1.10.0 session over the repository's fixture daemon with its scripted provider, the real tool mode `target/release/eidnara-host gateway --tools` with the README's second launch on Pi's project), one run each, 1 January 2027 06:00 and 06:22 UTC, on the branch's build (the default branch's `c3e239dc3e` with the seat's first prototype, which changes no answer here). Records `e2e-typed-correction-reaches-tool-run1.txt` and `e2e-typed-correction-of-a-tool-note-run1.txt`, tests `rig/h507-typed-correction-reaches-tool.test.ts` and `rig/h507-typed-correction-of-a-tool-note.test.ts` (under `outside/h507/` on `eid-outside/eid-1/outside-h507-usability`).

**The two walks, side by side.** In both, the tool-only harness holds the pair of a record, the person then types in Pi a sentence that the extractor names as the correction of that record's words, and the tool-only harness reads its kept pair.

| | the record was a rule typed in Pi (`kx42` to `kx43`) | the record was a note that `memory_write` wrote (`kq55` to `kq56`) |
| --- | --- | --- |
| the pair before | `mem_d75b...`, revision 1 | `mem_e47d...`, revision 1 (`"outcome":"written"`) |
| Read of the kept pair behind the correction | `{"key":"mem_d75b...","outcome":"changed",...,"revision":2}`, and a Read there gives "User stated: Name every log file with the prefix kx43." | `{"outcome":"missing","request_id":"call-1"}`, second block: "Drop the key stored for that source; the record is gone, never was that source's, or is hidden from the binding." |
| Find for the old word | no result | no result |
| Find for the new word | the same key, revision 2 | another key, `mem_d64e...`, revision 1, with no label ("User stated: Name every cache file with the prefix kq56.") |
| the note's own put again, under its `write_id` | | `written`, `mem_e47d...`, revision 1: the pair that reads `missing` |

**What holds.** The correction takes effect for the tool-only harness in both walks: the old words are found no longer, the new rule is found by its words. For the statement "corrections work across harnesses" that is the effect asked for, in the direction Pi to tool-only harness, with a real capture.

**Where the path stops.** In the second walk the harness that wrote the note cannot follow the person's correction from what it kept. The README says in the tool mode's section "A `key` is the first id of a memory and stays through its corrections"; here the correction stands under another key and the note's key reads as one never written. The model is told by the description of `memory_read` "For `missing`, drop the saved key without inferring why it is missing" and by the block to drop the key: neither says that a correction can stand under another key and that a Find by the record's words shows it. The contract's own client rule does ("On `missing`, it drops the key for that source ... If it still needs the current fact, it may send a Find with the saved query", `docs/portable-contract.md`, the rule on a task that will start again), and the reference example `resumed_task` follows it; a model of a tool-only harness is given neither. A model that trusts its own earlier `written` and reads `missing` has one obvious next call, a `put` of the note under a new `write_id`, which would set the corrected words beside the person's rule (not run: no model was in the run).

**Where it stands.** `crates/portable-gateway/src/tools.rs`, `next_step`, `"missing"`, and the description of `memory_read` (README, the listing). How capture stores a typed sentence that corrects a record of another lineage than its own is the daemon's (the run shows the outcome alone: a new key and the note hidden).

**What I would change.** The smaller: the tool mode's block at a Read's `missing` adds the contract's own rule, for example "If you still need what it said, search again with `memory_find`: a correction can stand under another key." The larger, for the lead's ruling: whether a typed correction of a tool-written note should continue the note's chain, as a typed correction of a typed rule does, so that `changed` leads from the kept pair to the correction.

**Limit.** One run of each walk; the extractor is the repository's scripted one, told which words the sentence corrects (`replaces`); the daemon is the fixture daemon. What Pi's own surfaces say of the note's id behind the correction was not read.

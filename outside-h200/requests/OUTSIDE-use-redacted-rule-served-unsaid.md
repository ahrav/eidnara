OUTSIDE use: a rule with a pasted key is stored and served with a placeholder in the key's place, a correction with one retires the working rule, and the person is told nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778` (daemon: the tree's `direct_host_fixture` of that commit; harnesses: real Pi 1.10.0 in RPC mode and real OpenCode 1.19.6 with the built plugins; models: scripted loopback peers of my lab; data root `r2`). The method, the values and the limits are in `~/requests/OUTSIDE-use-table-1.md` and `-2.md`.

**What I saw.** A person types a rule that holds a key ("Always use AKIA... for the artifact upload of the pi upload job."), or corrects a stored rule with one ("No, always use AKIA... for the nightly pi upload sync, not the staging default."). The redaction takes the key out of everything Eidnara stores, which is the part that works: 0 bytes of the four key forms K1 to K4 in the kernel store, in `store.db` and in both logs, on all five roads in both harnesses (40 of 40 cells). What is stored in its place is the rest of the sentence with a placeholder, as the user's own statement, approved for the block:

```
- mem_af2f522e8b2c83d3ba5173c7105193c2
  block: User stated: No, always use <AWS_ACCESS_KEY_ID_REDACTED> for the nightly oc upload sync, n…
- mem_a34a35bc03cf2cf2d8c1d17edcbeee55
  block: User stated: Always use <SLACK_TOKEN_REDACTED> for the deploy notices of the oc notices jo…
```

(`/eidnara-memory-mark list REDACTED`, Pi: "16 of 28 memories of /data/tsw/tmp/h200.zrbA2t/p-r2 with "redacted". The first 5 are listed; add a word to narrow them.")

**The counts.**

- 16 of 16 typed rules and corrections that held a key of K1 to K4 (4 forms by 2 roads by 2 harnesses) are stored this way and listed as `block:`.
- A new session of each harness is given all 16, word for word, in its `<project-memory>` block, with nothing that says what the mark is. Request 136 of `~/research/outside/evidence/model-requests-b.jsonl.gz` (a new Pi session, 14:56:27 UTC) holds 16 lines of this form and no other rule:

```
mem_9d3958a92a9c3077ace2013941ca1256: User stated: Always use &lt;AWS_ACCESS_KEY_ID_REDACTED&gt; for the artifact upload of the pi upload job. [2026-12-28T14:49Z]
mem_6362a5ded30cf9d80d9cb7f6556ef8d8: User stated: No, always use &lt;AWS_ACCESS_KEY_ID_REDACTED&gt; for the nightly pi upload sync, not the staging default. [2026-12-28T14:49Z]
```

- 8 of the 16 are corrections. Each replaced a rule that could be followed ("Always use the staging default for the nightly pi upload sync.") by one that cannot: 0 of those 8 replaced rules are in the block of request 136, and 8 of 8 corrections are. So a mistaken paste inside a correction costs the person the rule they had.
- What the person is told: nothing, on any surface I could read. Pi showed 0 notices and 0 entries during the 30 typed lines of the fill (`lab-b/out/10.ts.json`: `"said": []`); `/eidnara-status` in that session says "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory." and no more; the daemon's log, Pi's plugin log and OpenCode's plugin log hold 0 lines with "redact", "secret" or "placeholder" (`grep -a -i -c` over `r3-stopped/eidnara/direct-host.log`, `r3-pi-a/eidnara.log`, `t-r3/eidnara-1001/opencode/eidnara.log`: 0, 0, 0). OpenCode's terminal I did not watch; its plugin log has 0 lines with "toast" or "notice". The capture code of neither plugin has a word for it (`grep -c -i redact packages/pi-plugin/src/index.ts packages/opencode-plugin/src/shared/memory-capture.ts`: 0 and 0), so a terminal has nothing to show.
- The README has one sentence on it (l.174): "Text is redacted for secrets before it is stored." Nothing says that a rule can be kept with a hole, or that the person is not told.

**Why it matters to the person who pasted.** The moment the scan matches is the one moment at which the product knows that a key was pasted, and the person's question ("is it gone, everywhere?") has a plain answer that only the product can give: gone from Eidnara's store; not gone from the harness's own transcript (Pi's session file: 1 or 2 copies a cell; OpenCode's `opencode.db`: 2 to 8 live rows a cell), sent to the model with every turn of this session (32 of 32 and 33 of 33 conversation requests of the fill), and sent to the daemon's summarizer at the next fold (2 of 2 requests on `r3`). The README says the last two, in "One local store"; the session says neither. And from then on every session of the project, in both harnesses, starts with a rule that names no value.

**Where it stands.** The queue's text is redacted at enqueue and the extractor is shown the placeholder; the statement is then approved like any other. `context_core::redaction::contains_redaction_token` (`crates/context-core/src/redaction.rs:913`) already tells such a text; capture uses its sibling `without_redaction_tokens` for word matching alone (`crates/daemon/src/memory_capture.rs:1890`).

**What I would change, smallest first.**

1. Say it once in the session whose message held the key, by the road the capture's existing notices take (the README's "that session says so once"): that a key was taken out of what is stored, which rule is kept and how it reads, and that the harness's transcript and the model still have it.
2. A statement whose only new value is a placeholder does not replace a stored rule (keep it for search, or drop it and say so): a correction is "a new current fact", and `<AWS_ACCESS_KEY_ID_REDACTED>` is none.
3. The list marks such a row, so that `list REDACTED` is not the only way to find them.

It must not print the key back, store a digest of it, or hold back a rule whose text merely quotes a placeholder that the person typed.

**Limits.** The extractor is a script that quotes every rule it is shown; the product's extraction prompt asks a model to leave out credentials, and a real model that sees `<AWS_ACCESS_KEY_ID_REDACTED>` may or may not store the sentence. One run a harness; the corrections' replacement was read from the block of one later request and from the list (28 memories for 28 rules and corrections, 14 replaced rules not listed).

**Added 15:58 UTC: the same silence on the agent's own roads** (`~/requests/OUTSIDE-use-table-3.md`, data roots `r5` and `r11`). "Remember this for the project: use <key> for the artifact upload.": the agent's `eidnara_memory` call is answered `"outcome":"applied"`, `"served":"search_only"`, "Stored for search. ..." for 8 of 8 writes with a key of K1 to K4, and what is stored is `use <AWS_ACCESS_KEY_ID_REDACTED> for the artifact upload.` The tool's answer has no word of the mark, so the agent reports to the person that it is remembered. A note (`eidnara_note`) and a to-do entry with such a key are stored with the mark as well, and nothing is said there either. So the notice of item 1 has a second place: the answer of a tool whose stored text differs from what it was given.

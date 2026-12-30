OUTSIDE use: the agent is told that the user turns contradiction candidates on in their own file, and with the setting on they stay "off in the daemon" (8 of 8 tries, Pi and OpenCode)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, OpenCode 1.19.6, a scripted Bedrock peer. 8 calls: 6 in Pi on one data root (4 sessions behind the change of the file, 1 behind `eidnara daemon stop` and a fresh start, 1 with `memory_reviewer.enabled` in the setting's place), 1 in Pi and 1 in OpenCode on a second, fresh data root whose first daemon start already had the setting.

**The sentence.** The agent calls `eidnara_memory` with `{"action":"candidates","objectId":"mem_…"}`. The plugin admits the action once the user's file holds `"contradiction_candidates": {"enabled": true}` (without it Pi refuses the call's schema and OpenCode answers "Error: Action 'candidates' is not allowed in this context."). The tool then answers, word for word:

```
Contradiction candidates are off in the daemon for this project. It has them only while memory is on, and where contradiction_candidates.enabled or memory_reviewer.enabled is true in the user's own configuration file, most likely /data/tsw/tmp/h300.w8J3W5/hl-c11/.config/eidnara/eidnara.jsonc, or the file of the daemon that host.connection_file names. Only the user turns them on, and a session opened after that has them. Where the settings are on already, the daemon likely does not serve this project's memories: tell the user so and go on without candidates.
```

**What I did, to the letter.** The file it names held, whole:

```
{
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "source_capture": { "enabled": true },
  "contradiction_candidates": { "enabled": true },
  "context_researcher": { "disable": true }
}
```

Memory was on (the list and the search of the same sessions answered, and a typed rule was stored). I opened a session after that: the same answer. A second and a third session: the same. `eidnara daemon stop`, then a new session, which started the daemon; its log says "daemon: the user's configuration file …/hl-c11/.config/eidnara/eidnara.jsonc was read whole and leaves memory on": the same answer. `"memory_reviewer": {"enabled": true}` in the other key's place, new session: the same. A fresh data root and home (cell c12) with the setting in the file before the first start, in Pi and in OpenCode: the same. `eidnara doctor --harness pi` on that state: "Summary: PASS 9 / WARN 0 / FAIL 0", no word of candidates.

So the first advice ("Only the user turns them on, and a session opened after that has them") could not be followed to its result in 8 of 8 tries, and the second ("Where the settings are on already, the daemon likely does not serve this project's memories: tell the user so") has the agent tell the user something that the same session refutes: the daemon served this project's memories to the list, the search and the block. From the same file `source_capture.enabled` did take effect (the search then printed `"citation":"cited"` with `citation_evidence`).

**Where.** The refusal is `terminal("disabled")` in `crates/daemon/src/contradiction_candidates/read.rs` near line 211, where `consented = binding.memory_on() && binding.config.contradiction_candidates_enabled`. The text is the plugin's rendering of that state in `packages/opencode-plugin/src/tools/eidnara-memory/candidates.ts`. I did not find why the binding's flag stays false while the plugin, reading the same file, admits the action; the daemon's own reader of the key is `contradiction_candidates_enabled()` in `crates/daemon/src/config.rs` near line 1382. A cause in my rig that I cannot rule out: the rig's sessions name no `principal` and run with a scripted provider; the file, the home and the data root were the daemon's own.

**What it costs.** `candidates` is the one surface that prints an evidence id with the dispute form beside it, and `/eidnara-memory-mark mark_disputed … --evidence <id>` asks for one (the finding `OUTSIDE-use-evidence-id.md`).

**What I would change.** First find the reason with one test at the daemon's own boundary: a user tier with the key on, a bound session, `review.candidates`, expect another state than `disabled`. If a further condition holds (a restart, a second key, a store that is not there), the sentence that would be true names it, and `eidnara doctor` and `/eidnara-status` say "contradiction candidates: on in your file, off in the daemon, because …".

Records: `~/research/outside/out/c11-10-candidates.txt`, `c11-11-candidates2.txt`, `c11-12-candidates3.txt`, `c11-13-candidates4.txt`, `c11-14-candidates5.txt`, `c12-01.txt`, `c12-02-oc-candidates.txt`.

Added behind the first writing: with `"memory_reviewer": {"enabled": true}` in that file the daemon does read the key at its own level: `eidnara review status` in the same shell prints "MemoryReviewer store: ready" and "Activation (disclosure admission, not application): open", and `eidnara review list` answers a page (on a default file it answers "Review access is disabled: …"). The session's `candidates` call of the same minute still answered "off in the daemon". So the daemon's own reading and the session's binding part on this key.

A pointer for whoever takes it: `crates/daemon/src/lib.rs` near line 5981 says of this key "read again on each call so the sweep follows the user tier; bound routes keep the value frozen at bind", and the daemon's own test `a_session_with_other_keys_gives_no_text_to_a_model_and_takes_none` asserts `bound.contradiction_candidates_enabled` for a configuration given in code. Every session of my runs was a new process and so a new bind, two of them behind a fresh daemon start, so "frozen at bind" does not explain what I saw; a test that starts from the user's file, as a person does, would.

A ninth try (02:05 UTC, cell c16): the user's file held the summarizer model and `"contradiction_candidates": { "enabled": true }` and nothing else, the daemon was stopped and the session started it anew (its log: "the user's configuration file … was read whole and leaves memory on"): the same answer. 9 of 9. Record: `~/research/outside/out/c16-05-candidates-min.txt`.

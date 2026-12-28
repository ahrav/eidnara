OUTSIDE use: a tool's output and the body of a file the agent read are stored under the default settings, and no document says so or says for how long

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h187 (use, ergonomics), host x86_64, build of the default branch's tip `33c196b29` (daemon: the tree's `direct_host_fixture` of that commit; harnesses: real Pi 1.10.0 and OpenCode 1.19.6 with the built plugins; models: the e2e package's scripted peers on loopback; my proxy stood before the first start). `source_capture.enabled` and `memory_reviewer.enabled` were off, as they are by default.

**What a person is told.** Of the eight kinds I walked, these two are the ones for which the product states nothing at all: neither that the text is kept, nor for how long, nor what ends it.

- README, "What it does": the agent "drops spent tool output with `eidnara_reduce`"; the model that summarizes gets "the pieces of a tool's output that it is shown". For a file the agent read, the README speaks of the path alone ("the daemon also records the project files that a user message named ... paths of at most 256 bytes"; "the stored path goes only when all of the store is deleted").
- README, "One local store": deleting an OpenCode session "removes its session rows from Eidnara's Memory Store"; a Pi session's "stored messages and prompt text ... stay in that store until the store is removed". Nothing says that a tool's result is among the stored messages. "Erasing one memory" (l.1220-1225) speaks of a session's "stored history and prompt text", again of what was typed or shown.
- `assets/eidnara.schema.json`, `source_capture.enabled`: "retain the exact bytes of user message text, tool outputs, tool errors, and the configured repository documents ... (default: false)". This is the only sentence of the documents that names tool outputs as kept, and it reads as: off by default, so not kept.
- `eidnara --help`, `eidnara-host --help`, `eidnara daemon status`, `eidnara doctor`, `/eidnara-status`, `/eidnara-memory-mark list`: no word on it (the two help texts hold 0 lines with a day, an hour or a word of keeping; `~/research/outside/evidence/cli-help.txt`, `host-help.txt`).

**What the disk holds.** Each harness ran one shell call whose output holds a made-up word (`h187tooloutpi001`, `h187tooloutoc001`) and one read of a project file whose body holds another (`h187filebodypi001`, `h187filebodyoc001`); the call's own text does not hold the word (`printf 'h187tool%s ...' outpi001`). Raw scan of the data root (`tools/wordscan.sh`) and count of live rows by table (`tools/tablescan.ts`):

| run | settings of the session | copies of each of the four words under `eidnara/` | where |
|---|---|---|---|
| `r1` | no summarizer model in the session's file (Eidnara does not manage the context window) | 0 | nowhere |
| `r2` | a summarizer model named (what `eidnara setup` asks for) | 1 each | `store.db`, table `tags`, `kind='tool_result'`, column `source_bytes`, plain text |
| `r5`: the stopped `r2` with its stamps set back 21 days, daemon started again, 90 s of its maintenance | same | 1 each | the same rows; the table scan is identical to the stopped fill (`diff` of the two scans prints nothing) |
| `r2`, the OpenCode session that I deleted through OpenCode's API with the plugin on (`h187deltooloutoc001`) | same | 0 | rows gone, no copy in a free page or the log |

The rows, read from the 21-day copy:

```
{"s":"01a2bc09-19c1","n":2,"kind":"tool_result","created":"2026-12-07 09:44:03","txt":"h187tooloutpi001 the velkar cache holds 41 rows\n"}
{"s":"01a2bc09-19c1","n":5,"kind":"tool_result","created":"2026-12-07 09:44:03","txt":"h187filebodypi001 the corvane ledger keeps nine shelves of the ostrin mirror.\n"}
{"s":"ses_d43f6d467","n":2,"kind":"tool_result","created":"2026-12-07 09:44:08","txt":"h187tooloutoc001 the marrow pipeline holds 17 rows\n"}
{"s":"ses_d43f6d467","n":5,"kind":"tool_result","created":"2026-12-07 09:44:08","txt":"<path>/data/tsw/tmp/h187.vKv03H/pa/docs/k4-notes-oc.txt</path>\n<type>file</type>\n<content>\n1: h187filebodyoc00"}
```

(`tags` of that copy: 86 rows of kind `message`, 15 of kind `tool_result`.) Nothing in the code ends such a row by its age: a survey of the tree (mine and a helper's, by `grep`) found only the session delete (`delete_session`, `crates/memory-store/src/lib.rs:9634`, which deletes from every table with a `session_id` column and is followed by `truncate_write_ahead_log`) and the removal of the whole store. So on Pi, where no delete reaches Eidnara, the output of every tool call and the body of every file the agent read in a session that Eidnara folds stay in `store.db` for good; on OpenCode they stay until the person deletes that session there.

**The sentence a person will read the other way (added 12:04 UTC).** README l.192-193: "An earlier version kept a second, redacted copy of what was said beside each summary. This one keeps none, and deletes the old copies by itself in the background." `docs/DECISIONS.md` D98 is headed "The store keeps no second copy of what was said" and gives as reasons that "the harness has its own transcript" and that "Pi tells Eidnara of no deleted session, so its users could not be rid of them but with everything". A person who reads the README's sentence takes it that Eidnara keeps no copy of what was said. The table D98 emptied (`chunk_transcripts`) has 0 rows in every scan; the messages themselves stand in `tags`. In the folded Pi session of run `r18` the ten folded turns stand in ten rows of `tags` beside the two rows of `history_segments` that summarize them (`evidence/r18-pi-fold.scan.txt`: "tags rows with h187foldpi0|10", 22 raw copies of that word in `store.db`), each turn whole (5,633 bytes a row in the same fill's OpenCode session), in plain text, and I had removed Pi's session file before the scan. So both of D98's reasons hold for `tags` as they held for the copy it removed, and the README's sentence is true of one table and reads as a statement about the store.

**Why it matters to the person.** A tool's output is where secrets of a machine tend to pass (an `env`, a `cat` of a configuration file). The README says text is "redacted for secrets before it is stored", which covers what the scan knows; the rest is kept in plain text, and the person has no sentence from which to learn that it is kept, and no time after which it is gone.

**The way to shorten it.** OpenCode: delete the session (it works: 0 copies). Pi: none short of "Removing what Eidnara stored". For sessions to come, the switch that decides it is one named for something else: with `"compaction": { "enabled": false }` in the session's file (a summarizer model still named) a shell output `h187nocomppi001` reached the model with no tag and left 0 copies in the store (`lab/steps/v02-nocompaction.ts`), as with no summarizer model in run `r1`. The README's table says of `compaction.enabled` only "Eidnara's management of the context window; with `false` an open session gets no new summary from then on", so a person cannot know that this switch also decides whether every message and tool result of a session is written to the store. `eidnara_reduce`, the one named means of dropping spent output, does not: in a Pi session I had the agent call it on the tag of a shell output (`h187reducepi001`); it answered "Queued: drop §2§. User text is not eligible for a drop.", and behind two further turns the `tags` row of kind `tool_result` still held the 48 bytes of the output (`lab/steps/v01-reduce.ts`).

**What I would change.** One sentence in the README's "One local store", beside the sentence on stored messages: where Eidnara manages the context window, the Memory Store keeps each message of a session with the results of its tool calls, a read file's content among them, in plain text, until the session is deleted in OpenCode or, for Pi, until the store is removed; and a line in `/eidnara-status` that says how many sessions' messages the store holds and since when would let a person see it without the README.

**What this leaves unestablished.** One call of each kind in each harness; small outputs (I did not test a large output or an image); the fixture host and not the installed daemon; `eidnara_reduce` run once, in Pi.

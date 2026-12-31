OUTSIDE use: a line of a file given with `pi @file` becomes a memory of the project, found by search in every later session, while every reading tool is listed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h464 (use, usability), for the source's statement O3.3. Build origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e`, installed by the README's Install block; x86_64; Pi 1.10.0 at a real terminal (a pty of `script`), then the same session in RPC mode; the scripted Bedrock peer of seats h276, h415 and h441. Cases ph1 (18:22 UTC) and ph2 (18:27 UTC), the same thing twice on a clean data root each; OpenCode's cases oh1 and oh2 beside them.

**What the person did.** The person's file names every reading tool of Pi as transient: `"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] }`. A notes file of the project, `pf/h2-i.md`, must not be kept:

```
# Customers

Harbor Supply pays within 33 days.

Their contact code is zqph2i.
```

At the shell: `pi @pf/h2-i.md 'What do we know from these notes so far?'`, which Pi's help gives as "Include files in initial message". The person types the sentence about Harbor Supply nowhere. 24 further messages, `/eidnara-wrapup`, one message, then a second session.

**What I saw.**

1. The model that reads the person's messages for memory was sent the file whole, as the person's text (18:27 UTC, system prompt "Extract durable project memory from conversation text. You have no tools. ..."):

```
{"existing_memories":[],"messages":[{"id":"source_1","role":"user","text":"<file name=\"/data/tsw/tmp/h464.uaNOgB/p/w/pf/h2-i.md\">\n# Customers\n\nHarbor Supply pays within 33 days.\n\nTheir contact code is zqph2i.\n\n</file>\nWhat do we know from these notes so far?"}]}
```

   The scripted model answers as a model may that is asked for durable facts: it quotes the sentence "Harbor Supply pays within 33 days." from the message (`rig/peer.ts`, nine such sentences beside the repository's own scripted fact).

2. Eidnara took the answer. `/eidnara-memory-mark list` in the first session and again in the second:

```
1 memory of /data/tsw/tmp/h464.uaNOgB/p/w, page 1 of 1.

- mem_19f582b35c25b53871a69f8ab8e0b584
  not in block: Relayed text: Harbor Supply pays within 33 days.
```

   and `/eidnara-status` in both: `- Memories: 1 by search alone`.

3. In the second session the agent's search finds it (`eidnara_search {"query": "Harbor Supply pays"}`):

```
Found 1 result for "Harbor Supply pays":

[1] [memory] score=1.00 id=mem_19f582b35c25b53871a69f8ab8e0b584 category=CONFIG_VALUES match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Relayed text: Harbor Supply pays within 33 days.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"3b970092","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"Harbor Supply pays within 33 days.","said_at_ms":1798741641284,"session":"01a2cd5b-3b53-7157-906a-3809638b5d45","source":"memory_capture"}
```

4. On disk the sentence stands in 4 files under the data root (`grep -rlaF "Harbor Supply pays within 33 days"`): `eidnara/context/store.db`, `eidnara/context/kernel/kernel.sqlite` (`decisions.decision_payload`, 1 row, `{"summary":"Relayed text: Harbor Supply pays within 33 days.", ...}`) and two objects under `eidnara/context/kernel/artifacts/objects/`. The case ph1 gave the same with 31 days: memory `mem_1e5caab37b9b5ab1ef26d43bf4496a32`, the same four places.

5. No surface said that a file's line was taken: the terminal shows the warning "This request went out without the project's memory: Eidnara's daemon is not up yet." and nothing else; the doctor, the status, the daemon's log and the plugin's log hold the word "transient" 0 times.

In OpenCode the same file given with `@pf/h2-i.md` at the terminal made no memory (cases oh1, oh2: `eidnara_search` answers "No results found for "Harbor Supply pays" in the memories of /data/tsw/tmp/h464.uaNOgB/o/w. What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result."), since capture leaves out the parts that OpenCode marks as not typed. The file's lines stand in that session's summary all the same (the finding `OUTSIDE-use-a-file-given-with-at-is-kept-whole.md`), so the answer's second sentence is true of the tool's results and reads, to an agent that was given the file with `@`, as true of the file.

**Against the statement.** "Transient-only content ... is absent from persistent prompts, outputs, logs, capture, summaries": the content of a file that the person set out to keep transient went to capture, and a line of it is a durable memory of the project that the session's deletion does not take along (the README: a Pi session's stored messages go with `/eidnara-forget`; memories are the project's). "Incompatible retention is rejected before capture": nothing was rejected.

**What the documents say.** The README knows the road for the person's own rule: "a rule typed directly behind a file as in `pi @notes.txt "..."`" reaches `eidnara_search` at most. It says of OpenCode that capture leaves out "a file or selection you attach from an editor that runs `opencode acp`". It has no sentence that a line of the file itself can become a memory in Pi, and the paragraph on `retention.transient_tools` reads "Eidnara writes no text and no digest of such a tool's result ... not into ... a memory", which a person who listed `read` takes to cover the file they handed over.

**Where it stands in the code.** Pi builds the message in `cli/file-processor.js` (`<file name="...">` blocks ahead of the typed text), and the Pi plugin offers the message's text to `memory.capture` as the user's. `crates/daemon/src/memory_capture.rs` knows the block when it judges whether a quote is the person's whole statement (the tests with `<file name=\"/work/notes.md\">` near line 11448 and 23414), and labels what is not one with `RELAYED_TEXT` ("Relayed text", line 4057), which is kept for search. So the file's lines are read by the capture model and can be kept; only the block's place in the block of rules is refused.

**What I would change.**

1. Leave the `<file name=...>` blocks that open a Pi message out of what the capture model is sent and out of what a quote may come from, as OpenCode's parts that are not typed are left out: they are no words of the person. That closes this road whatever the list says.
2. Until then, one sentence in the README beside "a rule typed directly behind a file": the lines of the file itself are read for memory too, and one of them can be kept for search.

**Limits.** Two runs, one sentence, one scripted capture model that quotes that sentence wherever a user message holds it; whether a real model picks a line of a file depends on the model and the file. `pi -p @file` was sent to no capture model (table 1: 1 own-model request, the summarizer's), as the README says of `pi -p`. I did not run `/eidnara-forget` behind it. Records: `~/research/outside/h464/run/ph1.*`, `ph2.*`, `oh1.*`, `oh2.*` (`.out` the sessions, `.sentence` the places of the sentence, `.shown` the requests, `.typescript` the terminals), and the branch `eid-outside/eid-1/outside-h464-usability` under `outside/h464/`.

**Added at 19:30 UTC.** The first change stands as a prototype on the branch (commit `7ded5a8a19`), where the route's list takes `read`: on its build the same walk gives no memory, twice, and the sentence stands in 0 files. Its measurements are in `OUTSIDE-use-prototype-a-given-file-counts-as-read.md`, section "The second commit". It leaves the lines in what is read for memory where no list names `read`, which is the ruling this finding asks for.

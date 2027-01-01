# Seat h507 (outside, use, usability; statement O5.1): the result table

What was walked: the explicit memory of a harness that can only call tools, as the README of the default branch's tip
gives it since #2496 and #2680, from Install to a record, a correction, a retirement and each of them sent again, and
the same memory seen and changed from Pi and OpenCode. Build: default branch at `c3e239dc3e` (1 January 2027), built and
installed by the README's Install block on x86_64 Linux (96 cores), Rust 1.98.1, Bun 1.3.14, Node v24.24.0, npm 11.21.3.
The eight locked inputs of the payload came from the release `eidnara-2026.12.29` (its `payload/`, each checked against
`release/production-inputs.lock.json`, 8 of 8 OK); a person who follows the README takes them by `bun run inputs:fetch`,
which this seat did not run. Runs 05:06 to 06:00 UTC on 1 January, one run a cell unless the row says more.

Who made the calls: the tool-only harness is the seat's client of the real tool mode (`rig/mcp.ts`, revision 2025-11-25
of the Model Context Protocol over `eidnara-host gateway --tools`), and in one part a real OpenCode 1.19.6 with the tool
mode as its MCP server; Pi and OpenCode are the plugins' own tool bodies and list, show and mark over the plugins' client
(`rig/tool.ts`, after seat h383's) against the installed daemon, and in two parts a real Pi 1.10.0 session. No model
made a call: the arguments are those that each tool's schema gives a model. "count" is the first line of
`eidnara-host workspace show --workspace <id> [--directory <dir>]`.

Records: `outside/h507/records/` on the branch `eid-outside/eid-1/outside-h507-usability`; the file of each part is named.

## 1. From Install to the first `written` (records `logs/`, `a01`, `a02`, `d01`, `n01`)

| # | Step, as the README gives it | What I saw | Note |
| --- | --- | --- | --- |
| 1 | `bun install --frozen-lockfile` | 12 packages, 0.9 s | |
| 2 | `cargo build --release -p daemon --bin eidnara-host --locked` | `Finished` in 1m 52s | |
| 3 | `bun run --cwd packages/shm-native build:native`; `bun run build` | 8.7 s; 6.2 s | |
| 4 | `bun run inputs:fetch` | not run; the eight inputs copied from the release to `target/host-inputs/<sha256>`, `sha256sum -c`: 8 of 8 OK | the lead's road |
| 5 | `bun run payload:release` | `built production payload ... payload-manifest digest 8e0e8643...`, 3.3 s | |
| 6 | `mkdir -p dist-tarballs` and the loop of `npm pack` | five tarballs, 381 MB the largest | wastes nothing, but leaves `?? dist-tarballs/` in `git status` of the clone: the directory is not ignored |
| 7 | `package.json` with `T`, `npm install`, `export PATH` | exit 0 in 1m 52s; `node_modules/.bin/eidnara` | |
| 8 | "Before the first launch": `eidnara daemon start`, `eidnara daemon status` | `Daemon start: running (started)`; `Daemon status: running (healthy)`, `Check readiness.kernel: warn (no_required_consumer)`, exit 0 | as the README says, the warning among it |
| 9 | `eidnara doctor` with no terminal | one sentence: "... A harness with tool access alone needs neither: `eidnara daemon status` says whether the daemon runs, and the README's section \"The gateway's tool mode\" gives the launch.", exit 1 | as the README says |
| 10 | the first launch, as printed (`"versions":[1,2]`, `"operations":["find","read","write"]`, workspace `ws-1`, principal `me`) | `{"event":"answered","request_id":"launch","outcome":"bound",...,"mapped":false,...,"version":2}`; tools `memory_find`, `memory_read`, `memory_write` | 0 steps missing between Install and the first call |
| 11 | `memory_write` put (W1) | `{"key":"mem_8c2f...","outcome":"written","request_id":"call-2","revision":1}`; count 1 | the first `written`: 11 steps, 0 dead ends, with the build of the tip |
| 12 | the second launch (`directory`, `existing_project`) in a project that neither Pi nor OpenCode has opened, a put twice | `written` twice, one key; count 1; Pi's list and search then show it | works with no session of Pi or OpenCode before it |
| 13 | the same walk with the newest release, which Install names ("Build them from the newest release ... `main` holds changes that no release has yet"): the release's five tarballs (5 of 5 OK), its own daemon, the README's launch as the default branch prints it | the launch binds (`"outcome":"bound"`, `"version":2`, capabilities `find`, `read`); tools `memory_find`, `memory_read`; `memory_write` answers `{"code":-32602,"message":"Unknown tool"}` | the path stops here for a person who builds the release and reads the default branch's page: the release (29 December) is older than #2496 and #2680, and no word of the answer says so. The README's own hedge is "in a build from this checkout's source" |

## 2. A record, a correction, a retirement, and each sent again (records `a02` to `a06`, `r01`, `d02`, `d03`, `k01`, `ar01`, `b01`)

All on workspaces that map no project, principal `me`, through new servers unless the row says "same server".

| # | Cell | Answers, word for word | count | Holds |
| --- | --- | --- | --- | --- |
| 14 | the put of W1 again, twice on one server, once more on a new one, once from `host_session` `tools-2` | `written`, key and revision of the first send, 4 of 4 | 1 | once |
| 15 | W1 with another summary | `{"refusal":"write_id_reused",...}`, "Not retryable: do not send it again under this `write_id`, and do not use a new `write_id` to settle the earlier write." | 1 | as the description says |
| 16 | the same text under a new `write_id` (a model that kept no id, or a person who asks again) | `written`, a second key | 2 | two records: by the documents no retry; nearest earlier finding is seat h463's for the plugins |
| 17 | correct at revision 1 (W3), the same call twice more | `written`, revision 2, 3 of 3; Read at revision 1 `changed` to 2 | 2 | once |
| 18 | a correct at the old revision under a new id (W4) | `{"key":...,"outcome":"changed",...,"revision":2}`, "this send changed nothing; read the current pair it names, decide again, and use a new `write_id` ..." | 2 | |
| 19 | the first put again behind its correction (W1) | `written`, revision 1 (the pair of the first send, no longer current); the block says "confirm with Read before relying on the pair as current" | 2 | no further effect |
| 20 | retire (W5), the same call twice more; Read | `written` 3 of 3; Read `missing` | 1 | once |
| 21 | behind the retirement: its put again (W2), a retire under a new id, a correct under a new id | `written` (key and revision 1 of the retired record); `missing`; `missing` | 1 | no further effect; the put's answer names a record that no Read returns |
| 22 | the first put under another principal (`you`), same workspace and `write_id` | `written`, a new key, author `you` | +1 | a first write there, as the README says ("through any other it is a first write and can take effect a second time") |
| 23 | a put whose server is killed 0, 1, 3, 10 and 50 ms behind the call's line, so that no answer is read; then the same call twice on a new server | nothing read before the kill (5 of 5); count behind the kill already +1 in each (the write stood); the resends `written`, one key each, 10 of 10 | +1 each, 5 in all | once in 5 of 5: "where a call ends with no answer, the write may stand all the same" holds, and so does the resend |
| 24 | a running server whose daemon is stopped (`eidnara daemon stop`) between two puts | the second put `{"outcome":"unavailable",...}`, the next call has no answer and the server ends with status 1, `{"event":"daemon_lost"}`; a new launch ends with status 3, `"outcome":"daemon_unreachable"`; behind `eidnara daemon start` both puts again: `written`, and once more `written` | 2 | once; "A lost daemon" holds word for word |
| 25 | a launch with `--deadline-ms 1`: six puts, three sends each | `unavailable` 18 of 18 | 0 | none stood; with the default deadline each `written` once, count 6 |
| 26 | launches with `--deadline-ms` 2, 3, 4, 5 and 6: twenty puts each, one send, then the same twenty again with the default deadline | first sends `unavailable`: 20, 14, 3, 2, 3; records behind them: 11, 18, 19, 19, 20 (so 11, 12, 2, 1 and 3 writes stood though their answer was `unavailable`); second sends `written` 100 of 100 | 20 in each of the five | once for 100 of 100; 29 writes stood behind an `unavailable` and none was doubled by its resend |
| 27 | three servers of one workspace and principal at once (two `host_session`s), each sending the same forty puts under the same forty ids | `written` 120 of 120, 40 distinct keys | 40 | once |
| 28 | one running server, the operator archives the workspace between two puts, then restores it | `denied` twice ("... was made while memory was off, or its workspace is archived; ... a new binding does not lift an archive"), Find: no result; behind the restore the same put `written` twice, one key | 2 | once; "An archive of the workspace and its restore reach a running server at once" holds |
| 29 | memory turned off in the person's own file, then a launch and a put | tools 3; put `denied`; Find: no result | 0 | "a server bound while memory is off finds nothing ... and answers a `write` `denied`" holds |
| 30 | memory on again, a new launch, the same put twice | `written`, one key | 1 | once |
| 31 | one server across the switch: a put, memory turned off in the person's own file, ten seconds, a put twice (record `b02`; an earlier run `b01` with three seconds) | `written`, `written`, `written` (one key for the two sends); a new launch then: `denied`, and only then the daemon's log reads "... was read whole and turns memory off" | +2 | as the README says ("read when the binding is made and holds for the server's life"): a server that runs goes on writing while the person's file says off, and the daemon reads the file at the next binding. "Turning Eidnara off" says "A gateway bound before it keeps the project's memory until ... the gateway ends, so end it as well"; it does not say there that such a gateway also writes |
| 32 | the bounds of the schema, 17 calls: `write_id` of 0, 128 and 129 bytes and absent, a blank category, an empty summary, no rationale, two forms, no form, an argument the tool does not define, `source` `host_records`, a revision as text, revision 0, a key of 513 bytes, content of 131,072 and 131,073 bytes | 11 refused with `malformed_request`, each second block naming the argument or the rule ("The argument `write_id` is out of its range.", "The call holds no form or more than one; ..."); 128 bytes and 131,072 bytes `written`; `host_records` `denied`; revision 0 `missing` | 2 | each bound is where the schema states it |
| 33 | launches that do not authorize: versions 1 and 2 with `find` and `read` alone; `write` with `host_records` and no `memory`; version 1 alone with `write` | two tools listed; `memory_write` `{"code":-32602,"message":"Unknown tool"}`, 3 of 3 | 0 | "The third is listed only where the launch offers version 2 and lists `write` and `memory`" holds |

Of the writes in this table and the next parts, 175 were sent more than once under their `write_id` (2 to 5 sends each:
same server, new server, another `host_session`, behind a dropped answer, behind a stopped daemon, an archive and a
switch, at a deadline, from three servers at once, by `reference_writer`, in a real OpenCode). 173 took effect once; 2
were refused each time (`record_protected`) and took none; 0 took effect twice.

## 3. The same memory from the other side (records `c01` to `c06`, `p01`, `s01`)

One project (a Git checkout of the seat's), the README's second launch for the tool-only harness, Pi and OpenCode with
no `principal` set unless the row names one.

| # | Cell | Answers | count | Holds |
| --- | --- | --- | --- | --- |
| 34 | Pi's memory tool writes a note; the tool-only harness asks Find for a word of it | `eidnara_memory` create `applied`, `mem_a955...`; Find: that key, revision 1, `"label":"inferred"`, scope `workspace` | 1 | across harnesses: found |
| 35 | the tool-only harness corrects Pi's note (CW1), twice | `written`, revision 2, 2 of 2 | 1 | once |
| 36 | Pi behind it: list, search, `get` and `show` under the first id | the corrected text, 4 of 4, under a new id `mem_866d...`; `get` and `show` add "mem_a955... is an earlier version of mem_866d...; this answer is for the newest." | 1 | "Pi and OpenCode list a corrected memory under the id of its newest version" holds |
| 37 | the id that Pi's list shows, taken to the tool-only harness as a `key`: Read at revisions 1 and 2, a correct, a retire | `changed` to the first id and revision 2, 4 of 4; nothing written | 1 | the person can carry Pi's id across: one more call, and no dead end |
| 38 | the tool's `key` (the first id) taken to Pi's memory tool for a revise | "mem_a955... is an earlier version of mem_866d..., which now reads: ... Nothing was written. To change it, revise mem_866d..."; under the id named: `applied` | 1 | one refused call, with the way on in it |
| 39 | the tool-only harness behind Pi's revision: Read at the pair it kept | `changed` to revision 3; Read there: Pi's text | 1 | |
| 40 | the tool-only harness records a fact under the category `FACT` (EW1), twice | `written`, one key | 2 | once |
| 41 | Pi and OpenCode behind it: list, search, `get`, `show` | 7 of 7 reads show it; "not in block (written with the memory tool; a search finds it)"; `show`: "No source is kept: the memory tool or a gateway wrote this memory." | 2 | "found by search, and it gets no line of its own in a session's memory block" holds |
| 42 | Pi's memory tool corrects that fact | 4 refused calls before the applied one (no category; `FACT`; `FINDING`; `REJECTED_APPROACH`), then `ARCHITECTURE` `applied`, and again under the same call id `already applied` | 2 | once, by a path that misleads: finding `OUTSIDE-use-revise-of-a-tool-record-names-seven-categories` |
| 43 | the tool-only harness retires Pi's note (FW1), twice; Pi's list, search, `get`, `show`, a revise and a mark under the id it had listed | `written` 2 of 2; Pi: not listed, not found, `missingObjectIds`, "No memory of ... has \"mem_4c7e...\" ...", "was taken out, as an archive or an erase does, and no version replaced it; nothing was written.", "(invalid:not_found)" | 1 | once; every surface of Pi agrees |
| 44 | Pi's memory tool archives the tool's record, twice under one call id; the tool-only harness behind it: Read, a correct, its own put again (EW1) | `applied`, `already applied`; `missing`; `missing`; `written` with the key and revision 1 of the archived record | 0 | once; the repeated put has no further effect |
| 45 | a named person: Pi under `alice` writes a note for her and one for the project; the tool-only harness under `alice` (versions 1 and 2) reads both, corrects hers twice (AW1), puts one twice (AW2) | Find: both, hers with `"applies_to":"alice","scope":"principal"`; `written` revision 2 twice, still `applies_to` alice; `written` once | 3, of them 1 kept for one person | once; "a `correct` leaves the record for whom it was" and "What a `put` records is for every user of the workspace" hold (Pi under `bob` and under no name find the put and the project's note, 2 each, and not hers) |
| 46 | the tool-only harness under the README's own name (`me`) on that project | Find: the project's two; Read and correct of alice's note by its key: `missing`, `missing`; a correct of the project's note twice: `written`, revision 2 | 3 | her note is not reached under another name; once |
| 47 | a value of a secret's shape (the example access key id of AWS's documents, a made-up token) in an explicit write: Pi's memory tool, then `memory_write` | both write it; Pi's search and list, the tool's Find and Read and 1 file under the data root hold the bytes, 2 of 2 values by both roads | 4 | the two roads agree: neither masks an explicit write. The tool's description says "write no secret"; whether a mask is owed is seat h200's question and not this bet's |

## 4. A rule that the person typed, corrected from the tool-only harness (records `a07`, `a08`, `e2e-*`)

| # | Cell | Answers | count | Holds |
| --- | --- | --- | --- | --- |
| 48 | a real Pi 1.10.0 session types "Name every temporary file with the prefix zq17."; memory holds it as the user's own statement; the real tool mode on Pi's project: Find, Read, a correct, a retire, a Read (the seat's test, three runs at the tip) | Find: the key with no label; Read: `"summary":"User stated: Name every temporary file with the prefix zq17."`, `"lineage":"memory_capture"`; correct and retire: `{"refusal":"record_protected",...}`, second block "Not retryable: this change is not allowed for the requested pair."; Read: the rule as it was. `3 pass, 1 fail` in 3 of 3 runs | 0 written | not met for the person: the correction is refused in 11 words that name no cause and no harness in which it can be made. Finding `OUTSIDE-use-protected-record-says-no-cause` |
| 49 | Pi's own memory tool, asked the same of the same record | "Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, ... or run /eidnara-memory-mark mark_stale mem_d3e1... to take it out. ..." | 0 written | the two harnesses agree in the effect and part in the words (115 against 11) |
| 50 | the same test with the prototype (`a050643fc5`), three runs | the block names the protected records and the two ways on; `4 pass` in 3 of 3 runs | 0 written | request `OUTSIDE-use-protected-record-prototype` |
| 51 | a typed sentence that capture keeps for the search alone (the repository's `ASKED` rule, `"visibility":"labeled"`), real Pi session, real tool mode: a retire twice; then Pi's memory tool in a session that names no person: archive, twice under one call id; then the tool mode again (one run, on the prototype's build) | retire: `record_protected`, `record_protected`; archive: `"outcome":"applied"`, `"outcome":"already applied"`; tool Read: `missing`, Find: no result | 1, then 0 | not met across harnesses: the retirement that Pi's agent makes is refused to the tool-only harness's agent on the same record. Second half of the same finding |
| 52 | the same two calls on two records laid by the seeding mode in the installed build (capture's form; source kind `user`) | `record_protected` 6 of 6 (a correct twice under one id among them); Pi's memory tool: a revise refused with its cause and way on, an archive `applied`; on the `user` record a revise `applied` | | rows, with the seeding mode as their limit |
| 53 | a real OpenCode 1.19.6 with the tool mode as its MCP server (`mcp.tm`, local), scripted provider: the model calls `tm_memory_write` (a put, the same put again, a correct, the put's id with another text), `tm_memory_find`, and the plugin's `eidnara_search` in the same session (one run, prototype's build) | 6 of 6 calls `completed`, 0 questions put to the person; the model is given the contract's answer and, behind an empty line, the second block (and the label's block for Find): `{"request_id":"call-1","outcome":"written","key":"mem_303e...","revision":1}\n\nFor \`memory\`, the write took effect, ...`; the same key for the second send; `written` revision 2; `{"request_id":"call-5","refusal":"write_id_reused"}`; the plugin's search in that session finds the corrected text | 1 | once, in a real harness. The README's "OpenCode 1.19.6 ran it with the settings that let Find and Read run. So under a harness of the last kind a server whose launch lists `write` writes unasked" holds with `memory_write` itself: the first run of that tool in a real harness that I know of (the README: "no run on 2.1.358 has called it") |

## 5. The second reference example (record `w01`)

| # | Cell | Answers | count | Holds |
| --- | --- | --- | --- | --- |
| 54 | `cargo build -p portable-conformance --example reference_writer`, the README's line | `Finished` in 9 s (a debug build, `target/debug/examples/reference_writer`) | | the README gives the build line and no line to run: the path stops until the person starts the program |
| 55 | the program with no argument | its usage, exit 2: `usage: reference_writer [--existing-project <directory>] <workspace> <act> <gateway program> [<argument>...]` and the four acts | | enough to go on, with two things taken from elsewhere: that `<gateway program> [<argument>...]` is `<eidnara-host> gateway` and that `XDG_DATA_HOME` names the data root (both from the reference client's line, 30 lines above in the README) |
| 56 | put, the same command again | `{"request_id":"c2","outcome":"written","key":"mem_b1d5...","revision":1}` twice, exit 0 | 1 | once |
| 57 | correct twice; a correct at the old revision under a new id; read at the old pair | `written` revision 2 twice; `changed`, exit 1; `changed` then `content` (it follows) | 1 | once |
| 58 | the tool-only harness (principal `me`) on the writer's workspace: Find; the writer's put again under the writer's `write_id`; a correct of the writer's record | Find: author `reference-writer`; put: `written`, a new key; correct: `written` revision 3, author now `me` | 2 | the example's principal is `reference-writer`, the README's launch says `me`: the same `write_id` from the other one is a first write, as both documents say |
| 59 | retire twice; read | `written` twice; `missing`, exit 1 | 1 | once |
| 60 | `--existing-project <Pi's project>`: a put twice; Pi's search | `written`, one key; Pi finds it | +1 | across harnesses: found |

## 6. Sentences of the documents held against the runs

Held by a run (rows in brackets): "A call repeated under its `write_id` has no further effect" (14, 17, 20, 23 to 28, 30, 35, 40, 43 to 46, 53, 56 to 60); "For `unavailable`, or where a call ends with no answer, the write may stand all the same" (23, 26); "through any other it is a first write and can take effect a second time" (22, 58); "The third is listed only where the launch offers version 2 and lists `write` and `memory`" (33); "a server bound while memory is off finds nothing, reads `missing` and answers a `write` `denied`, and only a new server follows a switch turned meanwhile" (29 to 31); "An archive of the workspace and its restore reach a running server at once" (28); "A lost daemon" (24); "The result holds the contract's answer whole, as `structuredContent` and as the same JSON in the first text block" (every call: equal after parsing); "for a call refused with `malformed_request` it names the rule that was broken and ... the argument at fault" (32); "Pi and OpenCode list a corrected memory under the id of its newest version ... a revision, an archive and a merge refuse an earlier id and name the newest version" (36 to 38); "What a `put` records is for every user of the workspace; a `correct` leaves the record for whom it was" (45, 46); "What either writes is found by search, and it gets no line of its own in a session's memory block" (41); "This line lets the model record, correct and retire memories without asking, those that the memory tools of Pi and OpenCode wrote among them" (35, 43); "OpenCode 1.19.6 ran it ... writes unasked" (53).

Not borne out, or short of what a run shows:

1. README, "What a call of `memory_write` leaves": "The plugins' `revise` of a record whose category is none of theirs wants one of six names: the seven of their list without `REJECTED_APPROACH`." With `FINDING`, one of the six, the revise is refused ("a FINDING needs 'evidence'"), and the refusal that the agent gets names seven (row 42).
2. The description of `memory_write`: "`correct` and `retire` name the record by the `key` and `revision` that `memory_find`, `memory_read` or an earlier call of this tool gave", and the README's "lets the model record, correct and retire memories": a record that Find and Read give and that capture wrote is refused both (`record_protected`, rows 48, 51), and neither text says which records are.
3. README, "Turning Eidnara off", step 2: "A gateway bound before it keeps the project's memory until its host ends the binding with an `end` or the gateway ends, so end it as well." A server of the tool mode takes no `end` (the tool mode's section says so) and also writes meanwhile (row 31); the step names neither.
4. README, "In Claude Code": "its first turn began after about 2 seconds without the two tools" stands beside "the run goes on without the three tools" of the same paragraph: a count left from before #2680.
5. README, Install: "Build them from the newest release" beside a section that gives a launch with `write` for "a build from this checkout's source": with the newest release's build the tool is an unknown tool (row 13).

## 7. Where the statement was not met

"Explicit authorized memory writes and corrections work across harnesses, and a retried write takes effect once."

- Met in every cell of a retried write: 173 of 173 that were admitted took effect once (2 more were refused each time), by the tool mode, by `reference_writer`, in a real OpenCode, and against Pi's and OpenCode's memory tool on the same record.
- Met for writes across harnesses in both directions: what the tool-only harness writes, Pi and OpenCode list, find, read, revise and archive (rows 41 to 44, 60); what their memory tool writes, the tool-only harness finds, reads, corrects and retires (rows 34, 35, 43, 45).
- Not met, row 48: a correction of a rule that the person typed is refused to the tool-only harness's agent, as it is to Pi's agent; the tool-only harness alone does not say why or where the person can make it.
- Not met, row 51: a retirement of a captured sentence that is no statement of the user's own works from Pi's agent (no `principal` set) and is refused from the tool-only harness, whose Bind must name a principal.
- Met with a detour, row 42: a correction in Pi of a fact that the tool-only harness wrote under a category of its own needs a guessed category and renames the fact's kind.
- Not met with the newest release, row 13: its tool mode has no `memory_write`.
- By the documents no retry, and two records each: the same text under a new `write_id` (row 16), the same `write_id` under another principal (rows 22, 58).

## 8. Limits

One host, one run a cell unless the row says more; no model made a call, and no Claude Code, Codex, Gemini or Qwen was run (none is on this host), so the README's lines for Claude Code were read and not walked. The real Pi and OpenCode sessions ran over the repository's fixture daemon with its scripted provider; every other cell ran over the installed daemon of the README's Install block, whose capture, reviews and ranked search were not in the runs (no summarizer model). The plugins' calls in parts 3 and 4 were made by the seat's driver over the plugins' own tool bodies, not typed into a terminal. The payload's inputs came from the release and not from `inputs:fetch`.

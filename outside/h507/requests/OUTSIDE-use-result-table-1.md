OUTSIDE use: result table, part 1 of 4 (what was walked; from Install to the first written; a record, a correction, a retirement and each sent again)

## What I need

Nothing. This is an outside seat's result table for the lead, part 1 of 4; the parts are `OUTSIDE-use-result-table-1` to `-4`. Parts 1 and 3 were corrected in place at 07:15 and 07:24 UTC on 1 January (the count of writes sent again, which I had not made row by row; row 31's sentence on when the daemon reads the file; and the limits, which said that no Claude Code was run); each corrected place says so.

## What I have

### Seat h507 (outside, use, usability; statement O5.1): the result table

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

### 1. From Install to the first `written` (records `logs/`, `a01`, `a02`, `d01`, `n01`)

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

### 2. A record, a correction, a retirement, and each sent again (records `a02` to `a06`, `r01`, `d02`, `d03`, `k01`, `ar01`, `b01`)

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
| 31 | one server across the switch: a put, memory turned off in the person's own file, ten seconds, a put twice (record `b02`; an earlier run `b01` with three seconds) | `written`, `written`, `written` (one key for the two sends); a new launch then: `denied`. Ten seconds behind the change the daemon's log held no line of it; its line "... was read whole and turns memory off" is stamped 05:56:37Z, the second in which the two puts and the new launch followed, so the record does not say which of them the reading came with | +2 | as the README says ("read when the binding is made and holds for the server's life"): a server that runs goes on writing while the person's file says off. "Turning Eidnara off" says "A gateway bound before it keeps the project's memory until ... the gateway ends, so end it as well"; it does not say there that such a gateway also writes. (Corrected 07:24 UTC: the row first said that the daemon reads the file at the next binding, which the stamps do not show.) |
| 32 | the bounds of the schema, 17 calls: `write_id` of 0, 128 and 129 bytes and absent, a blank category, an empty summary, no rationale, two forms, no form, an argument the tool does not define, `source` `host_records`, a revision as text, revision 0, a key of 513 bytes, content of 131,072 and 131,073 bytes | 11 refused with `malformed_request`, each second block naming the argument or the rule ("The argument `write_id` is out of its range.", "The call holds no form or more than one; ..."); 128 bytes and 131,072 bytes `written`; `host_records` `denied`; revision 0 `missing` | 2 | each bound is where the schema states it |
| 33 | launches that do not authorize: versions 1 and 2 with `find` and `read` alone; `write` with `host_records` and no `memory`; version 1 alone with `write` | two tools listed; `memory_write` `{"code":-32602,"message":"Unknown tool"}`, 3 of 3 | 0 | "The third is listed only where the launch offers version 2 and lists `write` and `memory`" holds |

Of the writes in parts 2 to 5, 178 were sent more than once under their `write_id`, or under the plugin's call id (2 to 5
sends each: same server, new server, another `host_session`, behind a dropped answer, behind a stopped daemon, an archive
and a switch, at a deadline, from three servers at once, by `reference_writer`, in a real OpenCode). By row: 14 (1), 16
with 21 (1), 17 (1), 20 (1), 23 (5), 24 (2), 25 (6), 26 (100), 27 (40), 28 (1), 29 with 30 (1), 31 (2), 33 (1); 35 (1),
40 (1), 42 (1), 43 (1), 44 (1), 45 (2), 46 (1); 51 (1), 53 (1); 56, 57, 59 and 60 (1 each). 176 took effect once; 2 were
refused each time (`record_protected`, rows 51 and 52) and took none; 0 took effect twice. (Corrected 07:12 UTC: this
paragraph first read 175, 173 and 2, a tally that I had not made row by row; by row it is 178, 176 and 2.)


OUTSIDE use: the operator of the tool-only house has no surface that shows what a `memory_write` did: Claude Code's log says "completed successfully" for a refusal as for a write, and the server's own line of a call never reaches it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h509 (use, ergonomics; host x86_64; for the source's statement O1.5). Build `f140f21824`, installed by the README's Install block; Claude Code 2.1.358 with the README's registration (the launch with `write`) and command line; scripted model; 05:56 to 06:05 UTC on 1 January. This is what a person who runs the tool-only house can look at after their agent has written, corrected or retired a memory, beside what the native house shows for the same acts.

**1. The run's own output.** `claude -p "<prompt>" --allowedTools "…"` prints the model's last message and nothing else. Whether a write took place, under which key, and whether it was refused, stands there only if the model says so.

**2. Claude Code's log of the server** (`~/.cache/claude-cli-nodejs/<project>/mcp-logs-eidnara/`, where the README sends the person for a launch that cannot bind). In the 38 files of my runs up to 06:10 UTC, 27 calls of `memory_write` are logged: 23 as `Tool 'memory_write' completed successfully in <n>ms` and 4 as `Tool 'memory_write' failed after 0s: {"request_id":"call-1","refusal":"malformed_request"} …`. The 23 "completed successfully" are every call that was no `malformed_request`: the writes that took effect, and also the two answered `record_protected`, the one `write_id_reused`, the two `changed`, the two `missing`, the three `denied` and the one `unavailable`. No line holds the answer's word, the form or a key.

**3. The server's own log.** `eidnara-host gateway --tools` writes one line for each call to standard error, as a plain client shows (`bash rig/plain.sh '<bind>' '<call>'`):

```
{"event":"answered","request_id":"launch","outcome":"bound","duration_us":3547,"wait_us":0,"mapped":true,"data_root":"…/d/base","capabilities":[…],"version":2}
{"event":"initialize","offered":"2025-11-25","served":"2025-11-25"}
{"event":"answered","request_id":"call-1","outcome":"written","duration_us":4664,"wait_us":3908}
{"event":"answered","request_id":"call-2","outcome":"record_protected","duration_us":2834,"wait_us":39}
{"event":"answered","request_id":"call-3","outcome":"malformed_request","fault":{"what":"missing_member"},"duration_us":83,"wait_us":46}
```

Under Claude Code 2.1.358 only the first of these reaches the log: the 38 files hold 39 `server_stderr` events, and 39 of 39 are the launch's line (`"outcome":"bound"`); 0 hold a call's line. And where the line is read (a plain client, another harness), it names no tool, no form (`put`, `correct`, `retire`) and no key, so "written" does not say what was written or to which record.

**4. The product's commands.** `eidnara projects` printed `…/p/tidepool  directory: here  memories stored: 10  waiting: none`, and `eidnara-host workspace show --workspace ws-1 --directory <project root>` printed `{"memories":10,"kept_for_one_person":0,"state":"open","root":"…"}`: a count. The daemon's log (`<data root>/.eidnara-coordination/eidnara.log`, 42 lines) holds 0 lines of a write. No command of `eidnara` or tool of the tool mode lists a workspace's records: a Find needs a word of the record ("A query with no word finds nothing"), and the tool mode has no list.

**5. The native house, for the same acts.** Pi shows each call of `eidnara_memory` and its answer in the session, and `/eidnara-memory-mark list` lists every memory with its id and its standing, those that the tool-only house wrote among them, word for word: `- mem_45c9a006f41c4b5a9e268d6564fc454f` / `not in block (written with the memory tool; a search finds it): Tag every tidepool release with a petrel number.` (that record was created in Pi and corrected from Claude Code). So a person sees what Claude Code's agent wrote only by opening Pi, or by an operator's `eidnara-host workspace export` into a file.

**For the statement.** The write behaves the same in both houses; the person who operates the tool-only one cannot see it happen or check it afterwards with anything the README gives for that house.

**What I would change, smallest first.** (1) In the server's line of a call, the tool's operation and, for a write, the form and the key that the answer names (the key is no content; the line already holds the request's id and the outcome). (2) In the README's paragraph for Claude Code, where it says where a failed launch shows: that `--output-format stream-json --verbose` prints each call and its answer, that Claude Code's log says "completed successfully" for every answer that is no `malformed_request`, and that the server's lines of calls do not reach that log on 2.1.358. (3) A way to list a workspace's records without Pi or OpenCode (an `eidnara` command, or a Find that takes an empty query under a bound), which is a design for the lead to weigh, since the tool-only person has none today.

**Records.** `out/cc-*.txt`, `out/plain-last.err`, the 38 log files copied to `out/claude-mcp-logs/`, `out/pi-03-cross.txt` (the list), under `outside/h509/` on the branch `eid-outside/eid-1/outside-h509-ergonomics`.

**Limits.** One release of one harness; other clients may keep a server's standard error. I did not read Claude Code's source for why the later lines are dropped; the count is of what its log holds.

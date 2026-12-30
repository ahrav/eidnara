OUTSIDE explore: the name that came later, the table, part 1 of 3 (how it was run, the reference, stories 1 to 6)

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet, in three parts, filed ahead of the result note.

## What I have

**Seat h299** (explore, fields; 00:08 to 04:08 UTC on 30 December; host x86_64 by `uname -m`; branch `eid-outside/eid-1/outside-h299-fields`). The idea is from schema migration testing: the hard cases are the rows written under the old rule and read under the new one. One data root is followed through the life of one person's `principal`.

**Build.** `origin/main` at `a611e993f0d347baeceb130422e80298c72ca9e1`, built by the README's Install block in the seat's checkout, installed from its five tarballs (`payload-manifest.json` sha256 `20c38bf7...2777e7`), Pi 1.12.0 and OpenCode 1.19.6 from npm, Node 24.24.0, Bun 1.3.14. The model is a scripted peer under Bedrock's host name behind a proxy (`outside/h299/rig/peer.ts`, after the peer of seats h225 and h288; the repository's own `bedrock-peer` was not used, which is a decision of the seat: the earlier seats' peer drives the installed harnesses as a person's shell does and was proven on the tip of six hours before). No request left the host.

**How a story runs** (`bun story.ts <story> <pi|opencode|both> <port>`). Each step ("epoch") writes the user file `~/.config/eidnara/eidnara.jsonc` with or without `"principal"`, runs `eidnara daemon stop`, opens the harness anew (a new session, or an earlier one again), types, asks every reader, closes the harness, and reads the two SQLite stores under the data root read-only. So the daemon and the harness are restarted between all steps but the ones that say "the harness stays open". Every row carries one made-up word (`zq<story><kind><step>`); a typed rule is the sentence "We always keep the zqwalk rule <word> in mind."

- Kinds of row: a captured statement (typed, read by the extractor), the agent's note (`eidnara_memory` create), a mark (`/eidnara-memory-mark mark_stale <id> --yes`), a session's stored history (a typed line that is no rule), a waiting message (a rule typed while `history_summarizer.disable` is true, or as the last thing before the harness closes), a deletion's note (`/eidnara-memory-mark drop-waiting --yes`; the session deleted in OpenCode by `DELETE /session/<id>`, in Pi by removing its file and `/eidnara-forget` answered `yes`).
- Readers: B the `<project-memory>` block of the model's request (B* where its line says `(for this user alone)`), L `/eidnara-memory-mark list` (all pages), S `eidnara_search` for the shared word, D `eidnara_search` for the ids of every named row on disk, the status (`/eidnara-status`: `Memories:` in Pi, the waiting count in both), the delete (rows of every table that name the session, before and behind), the export (Pi's session file; `opencode export <id>`). H: the row stands in the request only inside the session's own history.
- Owner on disk: the scope of the Kernel's decision row (`project:<digest>` or `...:principal:<sha256>`, matched against the names' digests by Section 7.2), and the queue key of `memory_capture_jobs.project` (the project's digest, or digest, `:` and the principal's term).

**Rounds.** Round 1 (00:32, 23 runs) had a fault of the rig's extractor (every second rule was taken for a repeat) and is not counted. Round 2 (00:36 to 00:40, 23 runs, stories 1 to 13). Round 3 (00:46 to 01:02, 39 runs, stories 1 to 20, the list read through all its pages) is the one the tables give; round 2 agrees with it cell for cell but where the notes say otherwise. Each story of 1 to 13 so stands on two runs a harness, stories 14 to 20 on one.

**The reference** was written by hand at 00:20 UTC, before the first run (`outside/h299/reference.md`, 40 lines), from the README's paragraph on `principal` and Section 7.2 of `docs/host-wire-protocol.md`. Its seven rules: R1 a row is owned by the name, or by none (the project), that its writing session ran under, and an owner never changes; R2 a session under X is served X's rows and the project's, a session under no name the project's alone; R3 the agent's note is the project's under every name; R4 a mark reaches a row that the marking session is served and no other, and lasts; R5 a session's stored history is the session's, under any name, its block is composed anew for the name it is opened under, and its delete removes all of it whatever the names; R6 a waiting message is read by a session of the same project, harness and name alone, counted for that name alone, and where no such session opens the person is told that it waits; R7 what a drop or a delete took makes no memory later under any name.

### Stories 1 to 6: seen against the reference

`-` is no name, A `alice`, B `bob`. "e3(A): B L S" reads: in step 3, in a session under A, the block, the list and the search held the row. Pi and OpenCode gave the same cell wherever one line stands for both.

| Story | Kind of row | Owner on disk (reference) | Served to, by reader (reference) | Counted for (reference) | Meets it |
|---|---|---|---|---|---|
| S1 `-` then A, then `-` again | statement typed under `-` (e1) | project (project) | e1(-): L S; e3(A), e4(A): B L S; e5(-): B L S (`-` and A) | list and `Memories:` of both (both) | yes |
| S1 | statement typed under A (e3) | alice (A) | e3(A): L S D; e4(A): B* L S D; e5(-): none (A alone) | list of A: 4, of `-` at e5: 4 without it (A alone) | yes |
| S1 | notes written under `-` and under A | project, both (project) | L S in every step under either name; never B (the tool's answer says "Stored for search") (every session) | counted in both lists (both) | yes |
| S1 | rule that waited under `-` when A was set (e2) | queue of the project (project's) | e3(A), e4(A): not read; e5(-): read, then B L S as a project row (read by a `-` session alone) | status of `-` at e2: 2 (OpenCode 4, with the turn before); status of A at e3: 0; status of `-` at e5: 2 (OpenCode 4) (`-`: 1 turn, A: 0) | the row yes; **the person is not told under A that it waits** (R6, last clause) |
| S2 A then B | statement typed under A | alice (A) | e3(B), e4(B): none, also by its id: "No results found for mem_..." (nobody under B) | list of B: 1, then 2, none of A's (0 of A's) | yes |
| S2 | statement typed under B | bob (B) | e3(B): L S D; e4(B): B* L S D (B alone) | list of B (B) | yes |
| S2 | note written under A | project (project) | L S under A and under B (both) | both lists (both) | yes |
| S2 | rule that waited under A when B was set | queue of alice (A's) | not read under B in e3, e4; still waiting at the end (nobody under B) | status of B: 0 (0) | row yes; **not told** |
| S3 A then `-` | statement typed under A | alice (A) | e3(-), e4(-): none (nobody) | list of `-`: 1, 2 (0 of A's) | yes |
| S3 | statement typed under `-` behind it | project (project) | e3(-): L S; e4(-): B L S (every session) | list (all) | yes |
| S3 | rule that waited under A | queue of alice (A's) | not read under `-`; waits at the end (nobody) | status of `-`: 0 (Pi), 0 then 1 of its own (OpenCode) (0) | row yes; **not told** |
| S4 A, `-`, A again | statement typed under A at first | alice (A) | e3(-): none; e4(A), e5(A): B* L S D, once (A again, the same row) | list of A: 3 with it once (1) | yes |
| S4 | statement typed under `-` in the middle | project (project) | e3(-): L S; e4(A), e5(A): B L S (`-` and A) | both (both) | yes |
| S4 | rule that waited under A, name out and in | queue of alice, then a memory of alice (A) | e3(-): not read; e4(A): read within seconds of the session's start, then B* L S D (read once A opens again, one memory of A) | status of A at e4: 2 (OpenCode 4), then 0 (1 turn, then 0) | yes |
| S5 two harnesses, two names (`"principal": "{env:EIDNARA_WHO}"`; Pi's shell `alice`, OpenCode's `bob`) | statement typed in Pi | alice (A) | Pi: L S D, B* in the next session; OpenCode: none (Pi alone) | each list its own (own) | yes |
| S5 | statement typed in OpenCode | bob (B) | OpenCode: L S D, B*; Pi: none (OpenCode alone) | own (own) | yes |
| S5 | notes written in either | project (project) | L S in both harnesses (both) | both (both) | yes |
| S6 the token has no value in one shell | Pi with no value | no row; the rule typed there is nowhere on disk (none) | none; Pi says: `Eidnara is off: The "principal" in <file> cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.` (off, and says so) | nothing (nothing) | yes |
| S6 | OpenCode with no value | no row (none) | none; each command of the product answers `{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details."}}` to the rig's client, and no toast came on the server's event stream (off, and says so) | nothing | row yes; the word to the person was **not judged**: the rig has no terminal, and the refusal may be held for one |
| S6 | A's statement, once Pi has the value again | alice (A) | e4(A): B* L S D (A) | list of A: 1 | yes |

Parts 2 and 3 hold stories 7 to 20, the lines of the reference that hold for every story, the four counts, the limits and the commands.

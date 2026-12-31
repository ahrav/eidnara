OUTSIDE use: prototype, a file that the person gave counts as a result of `read`

## What I need

Nothing. This is an outside seat's finding for the lead: a prototype with its measurements, for the finding `OUTSIDE-use-a-file-given-with-at-is-kept-whole.md`.

## What I have

Seat h464 (use, usability), for the source's statement O3.3. The prototype is two commits on the branch `eid-outside/eid-1/outside-h464-usability`, on origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e`: `9abb77ac77` (the rows and the summarizer; what this request says first) and `7ded5a8a19` (what is read for memory; the section "The second commit" below). No pull request. It is the third change that the finding proposes, made the smallest way I found: it adds no mechanism, it widens the one that the shell line of the person's own already has.

**What stands today.** A shell line that the person runs with `!` in Pi is no tool's result either. The Pi codec marks where its output stands in the text (`WireBlock::shell_output`), and `TransientTools::marks` takes a block with that mark for a result of `bash`; the row and the summarizer then get `[output withheld; bytes=N]` in the output's place, and the first answer behind it is withheld as behind any transient result.

**What the prototype does** (197 lines added, 4 removed, in 8 files, of which 118 are one test and 11 are sentences in the two documents):

- `crates/memory-store/src/lib.rs`: `WireBlock` gets a second mark beside `shell_output`, `given_file`: the place holds no shell output but the lines of a file that the user gave with the message. Like the first it is never serialized and takes no part in equality.
- `crates/daemon/src/codec/opencode.rs`: in a message of the user, the part marked `synthetic` that follows the synthetic part beginning `Called the Read tool with the following input: ` gets the mark, over its whole text. That is what OpenCode 1.19.6 writes for `@file` in the prompt, for `opencode run -f` and for `@file` in a command's text.
- `crates/daemon/src/codec/pi.rs`: in a user message whose first text begins with `<file name="`, what stands between that opening line and the last `</file>` gets the mark. That is what Pi 1.10.0 writes for `pi @file "..."`.
- `crates/daemon/src/transient.rs`: `marks` takes a marked block for a result of `read` where `given_file` is set, and of `bash` as before where it is not.
- `crates/daemon/src/transient_tests.rs`: one test, `a_file_that_the_person_gave_is_withheld_as_a_result_of_read_is`, in both harnesses, under `["read"]` and under `["bash"]`: through two passes and a fold the stored rows and the summarizer's prompts hold the file's lines under `bash` and not under `read`, the typed words stay in both, and Pi's row is `<file name="/w/notes.md">\n[output withheld; bytes=40]</file>\ncount the coins`.
- `README.md` and `docs/host-wire-protocol.md`: the sentences that say it, with what stays open.

**The measurements** on this host, with the prototype's build installed from its tarballs over the same install directory; the same rig, lists and days as table 1; `files / rows / requests of Eidnara's own models` that hold the road's word.

| Road, under the full list | default branch (f1, f2; g1) | prototype (q1, q2; k1, k2) |
|---|---|---|
| Pi: `pi -p @file "question"` | 1/5/1, 1/5/1 | 0/0/0, 0/0/0 |
| Pi: `pi @file "question"` at the terminal | 1/5/2 | 0/0/1, 0/0/1 (the capture model alone) |
| OpenCode: `@file` in the prompt, through the SDK | 1/5/1, 1/5/1 | 0/0/0, 0/0/0 |
| OpenCode: `@file` in the prompt, at the terminal | 1/5/1 | 0/0/0, 0/0/0 |
| OpenCode: `opencode run -f file` | 1/5/1, 1/5/1 | 0/0/0, 0/0/0 |
| OpenCode: a command whose text names `@file` | 1/5/1, 1/5/1 | 0/0/0, 0/0/0 |
| OpenCode: a command whose text holds `` !`cat file` `` | 1/5/1, 1/5/1 | 1/5/1, 1/5/1 (not closed) |
| every road that the list closed before (read, cat, grep, `!`, a subagent) | 0/0/0 each | 0/0/0 each |
| the lines pasted into a message | 1/5/2 | 1/5/2 |

What the summarizer is shown on the prototype (case oq1 and pq1):

```
[12] U: «s12»How many customers does @pf/q1-m.csv hold? / Called the Read tool with the following input: {"filePath":"/data/tsw/tmp/h464.uaNOgB/o/w/pf/q1-m.csv"} / [output withheld; bytes=211] / [media:file text/plain pf/q1-m.csv]
[13] A: «s13»[answer withheld; bytes=11]
[14] U: «s14»Called the Read tool with the following input: {"filePath":"q1-f.csv"} / [output withheld; bytes=78] / [media:file text/plain q1-f.csv] / "How many customers does this list hold?"
[11] U: «s11»<file name="/data/tsw/tmp/h464.uaNOgB/p/w/pf/q1-m.csv"> [output withheld; bytes=79]</file> How many customers does this list hold?
```

and OpenCode's answer to `/eidnara-wrapup` now counts the files: "compacted 62 messages into 11 history_segments; 11 tool results were withheld from the summary" (8 on the default branch).

**The checks I ran**, each on this host on the prototype's tree: `cargo test -p daemon --lib --locked a_file_that_the_person_gave` (1 passed); the same test with `marks` taking the place for a shell line's (`let tool = SHELL_TOOL;`) fails with `assertion left == right failed: pi ["read"] ["<file name=\"/w/notes.md\">\ngranite whistle borrows a slow umbrella\n</file>\ncount the coins", ...`, so the test tells the two apart; `cargo test -p daemon --lib --locked transient` (88 passed), `... codec::` (86 passed), `cargo test -p daemon --locked --test typed_wire_decode_allocations` (5 passed, with the new field in its list); `cargo fmt --check`; `cargo clippy -p daemon -p memory-store --all-targets --all-features --locked -- -D warnings` (exit 0); the daemon's whole library suite, `cargo test -p daemon --lib --locked -- --test-threads=32`: 5188 passed, 0 failed, 18 ignored; `scripts/forbid-comment-markers.sh` and `scripts/forbid-tool-literals.sh` (both exit 0). I did not run the workspace's suite, the TypeScript checks or a review.

**What it leaves open.**

1. Behind the first commit the model that reads the person's messages for memory still gets the file in Pi (0/0/1 above), and a line of it can still become a memory: the Pi plugin offers the message's text to capture on a road that does not pass the codec. That is the finding `OUTSIDE-use-a-line-of-a-given-file-becomes-a-memory.md`; the second commit closes it where the list takes `read`.
2. What a command's text prints between backquotes behind `!` is spliced into the prompt by OpenCode with no mark; the README sentence of the prototype says that it is kept.
3. OpenCode's `@` of a directory (a line that names the list tool), of an MCP resource and of an image, and an editor's attachment over `opencode acp`, get no mark.
4. With `source_capture.enabled` on beside the full list (cases pu1 and ou1, one run each on the prototype's build) the given files' lines stand in 0 files and 0 rows, while the pasted lines then stand in 2 files (the store and an object under `kernel/artifacts`), so in these runs the cut for source capture followed the mark. I did not read how `TransientTools::without_results`, which knows tool parts and Pi's shell line, comes to that, and ran no other switch.
5. In Pi the mark's place runs to the last `</file>` of the text, so a typed message that itself holds `</file>` loses what stands ahead of it from the row (it errs to the side of keeping less). The block of the summary that later requests are sent holds the typed words as before (line [11] above).
6. The first answer behind a given file is withheld with it, as behind any transient result; a person who lists `read` gets that for every `@file` then. Whether a given file should count as `read` or have a name of its own in the list (so that a person can keep the agent's reads and withhold their own files, or the other way) is a ruling; the prototype took the name that OpenCode's own line uses.

## The second commit: what is read for memory (added 19:30 UTC)

`7ded5a8a19`, 69 lines added and 18 removed in 6 files, of which 23 are one test and 6 are lines of the two documents. Where the route's list takes `read`, `handle_memory_capture_on` (`crates/daemon/src/memory_capture.rs`) takes the same place out of a user message that Pi offers, before it is queued, through `TransientTools::without_a_given_file`; the place is found by the one function that the Pi codec now marks it with (`codec::pi::given_files_place`). The test `a_file_that_the_person_gave_leaves_the_text_that_is_read_for_memory` (`crates/daemon/src/transient_answer_tests.rs`) offers such a message under `["read"]` and `["bash"]` in Pi and under `["read"]` in OpenCode and reads the queue's text; with the cut taken out it fails with `left: "<file name=\"/w/notes.md\">\ngranite whistle borrows a slow umbrella\n</file>\ncount the coins"`, `right: "<file name=\"/w/notes.md\">\n[output withheld; bytes=40]</file>\ncount the coins"`.

Measured on its build under the full list, the notes file of the finding at the real Pi terminal, twice (cases ph5, ph6; the default branch's ph1, ph2 beside them):

| | default branch (ph1, ph2) | second commit (ph5, ph6) |
|---|---|---|
| files that hold the made-up word / rows / requests of Eidnara's own models | 1/5/2, 1/5/2 | 0/0/0, 0/0/0 |
| files under the data root that hold the sentence "Harbor Supply pays within N days" | 4, 4 | 0, 0 |
| `/eidnara-memory-mark list` | "1 memory of ... not in block: Relayed text: Harbor Supply pays within 33 days." | "... has no memory to list." |
| `/eidnara-status` | "Memories: 1 by search alone" | "Memories: 0" |
| the second session's `eidnara_search` for "Harbor Supply pays" | "Found 1 result ..." | "No results found ... What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it." |

The capture model's request on the second commit (case ph5, 19:18:07 UTC): `{"existing_memories":[],"messages":[{"id":"source_1","role":"user","text":"<file name=\"/data/tsw/tmp/h464.uaNOgB/p/w/pf/h5-i.md\">\n[output withheld; bytes=80]</file>\nWhat do we know from these notes so far?"}]}`. The plain file at the terminal (k5): 0/0/0 in Pi (0/0/1 behind the first commit) and in OpenCode. The day (q5) is as behind the first commit in every road.

Checks on the second commit's tree: the two tests (2 passed); `cargo fmt --check`; `cargo clippy -p daemon -p memory-store --all-targets --all-features --locked -- -D warnings` (exit 0); `cargo test -p daemon --lib --locked -- --test-threads=32` on the final tree: 5189 passed, 0 failed, 18 ignored; `cargo test -p daemon --locked --test typed_wire_decode_allocations` (5 passed); `cargo test -p host-runtime --lib --locked wire_digest` (1 passed); `bun scripts/check-doc-anchors.ts HEAD` ("no citation fails"); the two `forbid` scripts (exit 0). Not run: the workspace's suite, the TypeScript checks, a review.

Open behind it: a message that the Pi plugin offers in parts (a long one) loses the place only where the block closes in the part that begins with it; I ran no file long enough to be split. One slip of mine on the way, named so that the cases are read rightly: the cases h3, h4, k3 and q3 ran on an install whose daemon was built behind an edit of `docs/host-wire-protocol.md` and whose plugins were built ahead of it; Pi said at once "Eidnara is off in this process (incompatible_daemon). The daemon that runs is not confirmed as this install's, as after an update. ..." and the doctor "FAIL No daemon can start (incompatible_daemon)", so those four cases show nothing of the prototype and are named as such in the records. The first commit's cases (q1, q2, k1, k2, z1, u1) ran on a daemon and plugins of one text of that document.

OUTSIDE use: a file that the person gives with `@` is kept whole while every reading tool is listed, in Pi and in OpenCode, and no surface says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h464 (use, usability), for the source's statement O3.3. Build: origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e`, built and installed by the README's Install block (the eight locked inputs taken from the release's host tarball on GitHub and checked by the lock's sums, since `bun run inputs:fetch` asks huggingface.co). Host x86_64, 96 cores; Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14; the scripted Bedrock peer of seats h276, h415 and h441 as the model, so no request left the machine. One person a harness, each with a home, a configuration directory and a data root of its own.

**What the person wanted.** One file of the project, a customer list, must not be kept by Eidnara. The README gives one means: `retention.transient_tools`, "tools whose results Eidnara does not keep or summarize". So the person lists every tool that can show a file's lines:

- Pi: `"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] }`
- OpenCode: `"retention": { "transient_tools": ["read", "bash", "grep", "glob", "list", "edit", "write", "task"] }`

and starts the harness anew. Then the file's lines reach the session by the roads of an ordinary day, one file a road, each with one made-up word (`zq<person><case><road>`), and a fold (`/eidnara-wrapup`) follows 24 further messages.

**What I saw.** Files under the data root that hold the word (`grep -rlaF`), rows of `eidnara/context/store.db` that hold it, and requests to Eidnara's own models (summarizer, capture) that hold it. `full` is the list above, `none` the same day with no list. First runs (cases f1, n1, g1); the second runs stand in the table request.

| Road | Harness | full list: files / rows / own-model requests | no list |
|---|---|---|---|
| the agent's `read` | Pi | 0 / 0 / 0 | 1 / 5 / 1 |
| the agent's `cat` in `bash` | Pi | 0 / 0 / 0 | 1 / 5 / 1 |
| the person's `!cat file` | Pi | 0 / 0 / 0 | 1 / 5 / 1 |
| **`pi -p @file "question"` at the shell** | Pi | **1 / 5 / 1** (summarizer) | 1 / 5 / 1 |
| **`pi @file "question"` at a real terminal** | Pi | **1 / 5 / 2** (summarizer, capture) | 1 / 5 / 2 (case g0) |
| the agent's `read`, `cat`, `grep` | OpenCode | 0 / 0 / 0 each | 1 / 5 / 1 each |
| the person's `!cat file` | OpenCode | 0 / 0 / 0 | 1 / 5 / 1 |
| a subagent that reads it (`task`) | OpenCode | 0 / 0 / 0 | 1 / 7 / 2 |
| **`@file` in the prompt (the terminal's own, typed at a pty: `@pf/g1-i`, Tab)** | OpenCode | **1 / 5 / 1** (summarizer) | 1 / 5 / 1 (case g0) |
| **`@file` in the prompt (the same parts sent through the SDK)** | OpenCode | **1 / 5 / 1** | 1 / 5 / 1 |
| **`opencode run -f file "question"`** | OpenCode | **1 / 5 / 1** | 1 / 5 / 1 |
| **a command whose text names `@file`** (`.opencode/command/customers.md`) | OpenCode | **1 / 5 / 1** | 1 / 5 / 1 |
| **a command whose text holds `` !`cat file` ``** (`.opencode/command/custcount.md`) | OpenCode | **1 / 5 / 1** | 1 / 5 / 1 |

The five rows are the same in each bold cell: `cache_state.core_state`, `history_segments.content`, `history_segments.p1`, `history_segments.p2`, `tags.source_bytes`. So under the full list the file's lines stand in the session's stored history, in the summary and in the block that later requests of the session are sent, in each road by which the person, and not the agent, brought the file in. For the statement: every road by a tool's result is closed by the list (0 beside a control above 0). Against it: six roads keep the lines whole, and nothing is refused or reported.

**Word for word.** The request that Eidnara's summarizer received in OpenCode under the full list (case of1, 18:02:31 UTC), three neighbouring lines of one request:

```
[10-11] A: «s10»TC: grep(/data/tsw/tmp/h464.uaNOgB/o/w/pf); completed; bytes=102; output withheld / «s11»[answer withheld; bytes=38]
[12] U: «s12»How many customers does @pf/f1-m.csv hold? / Called the Read tool with the following input: {"filePath":"/data/tsw/tmp/h464.uaNOgB/o/w/pf/f1-m.csv"} / <path>/data/tsw/tmp/h464.uaNOgB/o/w/pf/f1-m.csv</path> <type>file</type> <content> 1: id,customer,contact 2: 17,Harbor Supply Ltd,code zqof1m 3: 18,Quay Bakery,code none (End of file - total 3 lines) </content> / [media:file text/plain pf/f1-m.csv]
[14] U: «s14»Called the Read tool with the following input: {"filePath":"f1-f.csv"} / id,customer,contact 17,Harbor Supply Ltd,code zqof1f 18,Quay Bakery,code none / [media:file text/plain f1-f.csv] / "How many customers does this list hold?"
```

and for the two commands: `[16] U: «s16»Check the list in @pf/f1-c.csv for double rows. / Called the Read tool with the following input: {"filePath":".../pf/f1-c.csv"} / <path>...</path> <type>file</type> <content> 1: id,customer,contact 2: 17,Harbor Supply Ltd,code zqof1c ...` and `[18] U: «s18»Here is the list: id,customer,contact 17,Harbor Supply Ltd,code zqof1s 18,Quay Bakery,code none Count its rows.`

In Pi (case pf1, 18:02:13 UTC):

```
[4-6] A: «s4»TC: read(pf/f1-a.csv) / «s5»TC: read(pf/f1-a.csv); completed; bytes=78; output withheld / «s6»[answer withheld; bytes=38]
[11] U: «s11»<file name="/data/tsw/tmp/h464.uaNOgB/p/w/pf/f1-m.csv"> id,customer,contact 17,Harbor Supply Ltd,code zqpf1m 18,Quay Bakery,code none </file> How many customers does this list hold?
[13-14] U: «s13»Ran `cat pf/f1-x.csv` ``` [output withheld; bytes=78] ``` / «s14»I have looked at one list myself. Go on.
```

At the real Pi terminal (case pg1) the model that reads the person's messages for memory got the file too, as the person's own words (18:10:11 UTC, caller `memory_capture`, system prompt "Extract durable project memory from conversation text..."):

```
{"existing_memories":[],"messages":[{"id":"source_1","role":"user","text":"<file name=\"/data/tsw/tmp/h464.uaNOgB/p/w/pf/g1-i.csv\">\nid,customer,contact\n17,Harbor Supply Ltd,code zqpg1i\n18,Quay Bakery,code none\n\n</file>\nHow many customers does this list hold?"}]}
```

The stored row of the OpenCode terminal's message (case og1, `tags.source_bytes`): `<path>/data/tsw/tmp/h464.uaNOgB/o/w/pf/g1-i.csv</path> <type>file</type> <content> 1: id,customer,contact 2: 17,Harbor Supply Ltd,code zqog1i 3: 18,Quay Bakery,code none  (End of file - total 3 lines) </content>`. Behind the fold the next request of the session's own model opens with Eidnara's block: `<session-history> ## 1-5 · messages 1 to 5 How many customers does @pf/g1-i.csv hold? / Called the Read tool with the following input: {"filePath":".../pf/g1-i.csv"} / <path>... 2: 17,Harbor Supply Ltd,code zqog1i ...`.

OpenCode's own record of the message that its terminal sent (`opencode export`, case og1) shows why a person takes this for a Read: beside the typed text and the file part it holds two parts marked `"synthetic":true`, the first `Called the Read tool with the following input: {"filePath":"/data/tsw/tmp/h464.uaNOgB/o/w/pf/g1-i.csv"}`, the second the read tool's own output. The terminal shows the line `File  pf/g1-i.csv` under the message.

**What the surfaces said.** Nothing. In the session's output, the doctor before and behind the day, `eidnara daemon status`, the daemon's log and the plugin's log of the cases pf1 and of1 the word "transient" stands 0 times (`grep -a -i -c transient`: 0 in each of the eight files). The one line that speaks of the list's effect is OpenCode's answer to `/eidnara-wrapup`: "compacted 62 messages into 11 history_segments; 8 tool results were withheld from the summary; takes effect on your next message (1 round)". A person who gave four files with `@` and a command reads there that the tools' results were withheld, while four files went into that same summary whole. No road was refused, and no "unsupported" was reported: the second half of O3.3 is not met at any of the six roads.

**Sentences of the README that a run contradicts, as a person reads them.**

1. Configuration: "A transient tool is one whose results Eidnara does not keep." and "Eidnara writes no text and no digest of such a tool's result ...: not into the session's stored history, a summary, a captured source, a memory, a log or a temporary file." In OpenCode the `@file` is by OpenCode's own record a call of the Read tool with the read tool's output, `read` is listed, and its text stands in the stored history and the summary.
2. What it does, "One local store": "of a tool that you name in `retention.transient_tools` it [the model that summarizes] gets no output". It got the read tool's output of four files, under the words "Called the Read tool".
3. The paragraph "Some things of a listed tool are still kept in this version" names the agent's repeats, the harness's own summary, a long result saved to a file and a late answer. It reads as the whole list of what stays, and names none of these roads. For Pi the documents say of the person's own acts only "a command that you run yourself with `!` counts as `bash`"; of `pi @file` (which Pi's help gives as "Include files in initial message") they say nothing.

**Where it stands in the code.** `crates/daemon/src/transient.rs`, `TransientTools::marks`: a block is transient where it is a `BlockKind::ToolResult` whose own tool name the list matches, or a shell line of the person's (`shell_output`) where `bash` is listed. OpenCode's inlined file is two `synthetic` text parts and a `file` part of a user message (`crates/daemon/src/codec/opencode.rs` reads them as text and as media, `[media:file text/plain ...]`), and Pi's is text inside the person's message (`<file name="...">`, built by Pi's `cli/file-processor.js`), so neither is a tool's result and the list cannot name it. The daemon already knows both shapes elsewhere: `crates/daemon/src/history_open_items_tests.rs` has the case "a file OpenCode inlined" ("the read call and the file's lines in two synthetic parts, and the file part"), and the tests of `crates/daemon/src/memory_capture.rs` hold Pi's `<file name=...>` blocks.

**What I would change.** In this order, each a change of its own:

1. Say it, in the README's paragraph on what is still kept: a file that you give yourself (`@file` in OpenCode's prompt, `opencode run -f`, a command's `@file` or `` !`...` ``, `pi @file`) is part of your message, and no entry of the list reaches it; have the agent read the file instead, which the list covers.
2. Report it once a session where the list is not empty and a message of the person carries an inlined file: a notice with the file's name and that the list does not reach it. That is the "reports unsupported use" of O3.3, at the moment it happens.
3. Close it where the shape is known: where the list names `read`, withhold the two synthetic parts that stand beside a `file` part of an OpenCode user message as a result of `read` (the row and the summarizer get the call line and `output withheld; bytes=N`), and Pi's `<file name=...>` block of a message as the same. The command's `` !`...` `` output has no mark in the message that the plugin gets, so it can only be said (1).

**Limits.** One run of each cell here, the second runs in the table request. The model is scripted: its summarizer repeats what it is shown, so the summary's text (`history_segments`) says what a summarizer was given, not what a real one would write; `tags.source_bytes` and the requests are the product's own. The files were three lines long. OpenCode's `@` for a directory, for a line range, for an MCP resource and for an image, an editor's attachment over `opencode acp`, and Pi's skills and prompt templates were not run. Records: `~/research/outside/h464/` and the branch `eid-outside/eid-1/outside-h464-usability` (`outside/h464/run/*.scan`, `*.shown`, `*.rows`, `og1.export.json`, `og1.typescript`, `pg1.typescript`).

**Added at 18:58 UTC.** The third change stands as a prototype on the branch, with its measurements (each of the roads above but the command's backquoted shell line goes from 1/5/1 to 0/0/0 under the full list, twice): `OUTSIDE-use-prototype-a-given-file-counts-as-read.md`.

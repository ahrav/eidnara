OUTSIDE explore: the same day by a host with tools alone: it finds the same seven records as the plugins' own search for ten questions, is told another thing about whose word they are, and writes nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h279 (explore, system), the last part of the lead's bet: "the two runs of the tool mode: is what a tool-only host finds and writes the same as what the plugins' own roads find and write for the same day?"

**The run.** The default branch at `d8ffb485e54594e45ad1d2091585804a31888f70`, installed by the README's Install block, host x86_64. The scripted day of `OUTSIDE-explore-table-1` with all four capabilities on, once in Pi 1.12.0 and once in OpenCode 1.19.6 (cells `pi-1111-t`, `oc-1111-t`; `H279_TOOLS=1 bash lane16.sh <lane> <port> <pi|opencode> 1111 <cell>`). Behind the day's last session, on the same data root and with the daemon running: (a) a new session of the harness in which the scripted agent calls the plugin's own `eidnara_search` for ten questions, one for each thing the day wrote; (b) `eidnara-host gateway --tools '<bind>'` under a plain client of the Model Context Protocol (`initialize`, `tools/list`, then `memory_find` with `{"query": …, "sources": ["memory"], "limit": 8}` for the same ten questions and `memory_read` of every result), in three launches: the README's second launch, which maps the project (`"directory": "<repository>", "existing_project": true`, `"versions": [1]`); the README's first launch, a workspace alone; and the mapped launch with `"versions": [1,2]` and `"operations": ["find","read","write"]`. Records: `out/pi-1111-t.json`, `out/oc-1111-t.json` (`pluginFinds`, `toolMode`).

**What each road found** (Pi and OpenCode alike in every cell of this table):

| the question | what the day wrote | the plugin's `eidnara_search` | tool mode, mapped (versions 1, and 1 and 2) | tool mode, a workspace alone |
|---|---|---|---|---|
| deploy branch | a typed rule, corrected once | 1 result, `plovdiv` | 1 result; Read: `plovdiv` | 0 results, `complete` |
| temporary files prefix | a typed rule, corrected in the second session | 1, `zq99` | 1; `zq99` | 0 |
| vendor directory | a typed rule | 1, `kestrelbox` | 1; `kestrelbox` | 0 |
| linter commit | a typed rule of the long session | 1, `quillcheck` | 1; `quillcheck` | 0 |
| changelog heading | a typed rule behind the fold | 1, `brindlemoor` | 1; `brindlemoor` | 0 |
| staging host | `eidnara_memory` create, then revise | 1, `wolfsbane` | 1; `wolfsbane`, label `inferred` | 0 |
| release manager | `eidnara_memory` create | 1, `orlaith` | 1; `orlaith`, label `inferred` | 0 |
| nightly job | `eidnara_note` write | 0 | 0, `complete` | 0 |
| cache host | a `bash` call's output | 1, the staging host's record (the word "host") | 1, the same record | 0 |
| topic1 module ledger | the long session's turns, folded | 0 | 0, `complete` | 0 |
| found | | 7 of 10 | 7 of 10, the same seven records | 0 of 10 |

So for what it finds, the answer is yes: a tool-only host that maps the project finds the seven records that exist as memories, with one call more a record (the Find answers a pointer, the Read the text), and the three things neither road finds are the same: the note and the summaries stay with their session, and a tool's output is no memory. A tool-only host that binds a workspace of its own, as the README's first block shows it, finds none of the day, and each of its ten reports reads `"outcome":"complete","freshness":"current"`.

**What each road says of whose word a record is.** The plugin's search answers, for the deploy rule, `[1] [memory] score=1.00 id=mem_… category=PROJECT_RULES match=lexical` / `User stated: We always deploy from the branch named plovdiv.` and a provenance object with `"anchor":"anchored"`, the `quote`, the session and the model; for the agent's memory it adds `trust=[labeled] (kept for search; no line of its own in <project-memory>)`. The tool mode's Read answers, for the same rule, `{"category":"PROJECT_RULES","rationale":"We always deploy from the branch named plovdiv.","summary":"User stated: We always deploy from the branch named plovdiv."}` with `provenance.source_kind` `assistant` and no label, and for the agent's memory `source_kind` `assistant` with the label `inferred`. The README's listing says that `source_kind` "names no speaker" and that an opening `User stated:` "is the writer's text too"; so the tool-only reader is told to trust the five typed rules less than the plugin's reader is, and has the absence of a label as its only sign.

**What each road is given unasked, and writes.** The plugins' sessions were given the block at their first request (767 bytes, the five rules, in the next morning's and the last session; `OUTSIDE-explore-table-1`); the tool-only host is given nothing unasked, as the README says. Of the day's eleven writes (five typed rules and two typed corrections, two `eidnara_memory` creates, one revise, one note) the plugins' roads stored all eleven; the tool mode's listing holds `["memory_find","memory_read"]` in all three launches, also where the launch offers version 2 and asks for `write`: its Bind answers `"version":2` with the capability `{"operations":["find","read"],"retention":"durable","source":"memory"}` and a second one `{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}`. So a tool-only host writes 0 of 11, which the README states ("Explicit memory waits for the contract's writes") and ticket #2096 has in work.

**What I would change.** Nothing new in code. The one thing the run adds to what seats h229 and h190 reported: the two roads agree record for record on what is found, and part on the words about trust. Where the contract's `write` lands, a row of this table should turn: the same eleven writes through the tool mode, then the same ten questions through both roads.

**Limits.** One run a harness; ten questions of two words each, chosen so that a word of each record stands in the query (the contract's Find matches words); the scripted agent, so nothing is said of what a real model asks; no person named in the configuration, so the cases of a `principal` were not walked; the second source that the Bind lists, `host_records`, was not asked.

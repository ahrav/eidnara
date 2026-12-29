OUTSIDE use: at the tip "keeps nowhere" does not hold once the agent repeats the result; the ticket in work #2073 takes the first answer, so this is a baseline for it and asks for no ticket

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build origin/main d8ffb485e installed by the README's Install block, host x86_64, Pi 1.10.0 and OpenCode 1.19.6, a scripted model, a tool server `crm`. The list of transient tools (#2123) stands on the default branch and in no release yet (`eidnara-2026.12.28.4` does not hold its merge `ba46d9455`).

**Read this one against #2073.** After I had the run I looked at the open branches: `eid/eid-1/2073-transient-answer` (head `d75f72b75`, 15 commits ahead of the default branch) keeps "the model's first answer to a request that carried" a transient result nowhere, and its README adds "If a later answer or a later tool call repeats the content, Eidnara keeps that as it keeps any text." That is the cure for what I saw, and it is a ticket in work, so I ran nothing against that branch and ask for nothing. What follows is the tip's state as a person meets it today, with the counts, for whoever checks that ticket against a real session.

**The sentences at the tip.** README, Configuration, from line 1559: "A transient tool is one whose results Eidnara keeps nowhere. … Eidnara does not keep out what it does not write: your harness's own transcript holds each result and the whole conversation, and the provider of your model received both." The second names two other keepers and not the third, which is Eidnara itself.

**What I saw.** The listed tool prints a customer record, and the agent says what it found. Run 16, Pi with `["mcp__crm__*"]`, OpenCode with `["crm_customer_lookup"]`, each session long enough for a fold:

```
[7.1s] PI-TOOL mcp__crm__customer_lookup isError=false result={"content":[{"type":"text","text":"customer record: CUSQzqp16eQEND, Jane Example, 12 Sample Street"}], …}
[7.1s] PI-MSG assistant: The tool printed this:  customer record: CUSQzqp16eQEND, Jane Example, 12 Sample Street
```

What the summarizer was sent (peer record, caller `history_summarizer`):

```
[17-19] A: «s14»TC: mcp__crm__customer_lookup / «s15»TC: mcp__crm__customer_lookup; completed; bytes=63 / «s16»The tool printed this: customer record: CUSQzqp16eQEND, Jane Example, 12 Sample Street
```

Where the record's text stands afterwards (`bun rig/rows.ts $XDG_DATA_HOME/eidnara TEXT`, and the peer's record by caller):

| | rows in `context/store.db` | requests to the summarizer | requests of memory capture |
|---|---|---|---|
| Pi, the result repeated in the agent's first answer (`zqp16e`) | 5: `tags.source_bytes`, `history_segments.content`, `.p1`, `.p2`, `cache_state.core_state` | 3 | 1 |
| OpenCode, the same (`zqo16e`) | 4: `tags.source_bytes`, `history_segments.content`, `.p1`, `.p2` | 6 | 1 |
| control: the same tool, list and session, not repeated (`zqp16a`, `zqo16a`) | 0 | 0 | 0 |

The scripted extractor made no memory of it; whether a real one would, I did not establish.

**What #2073 does not take, by its own README text, and I saw kept at the tip.** A `!` line of the person's own in Pi with `bash` listed, and a tool of a listed server called from a `codemode` script in Pi: each is a finding of its own (`OUTSIDE-use-pi-own-shell-line-kept`, `OUTSIDE-use-pi-codemode-server-prefix`), and neither is an "answer". The branch's paragraph keeps the four sentences that the other findings hold against the runs ("by the name your harness reports", "`mcp__github__*` in Pi", "holds from the next start of your harness", "the session and `eidnara doctor` say so once"), so those findings stand behind its landing as well.

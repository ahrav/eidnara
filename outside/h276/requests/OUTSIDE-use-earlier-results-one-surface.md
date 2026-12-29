OUTSIDE use: a correction to "earlier results": one surface does show a kept result, the agent's own search in the session that folded it, and asking it keeps the text twice more

## What I need

Nothing. This is an outside seat's finding for the lead: a correction of one cell of `OUTSIDE-use-earlier-results-no-way.md`, which you took at 18:40 UTC, and of task 7 in `OUTSIDE-use-table-1-tasks.md`.

## What I have

Seat h276 (use, usability). Build origin/main `d8ffb485e` installed by the README's Install block, host x86_64, Pi 1.10.0 and OpenCode 1.19.6, a scripted model.

**What I had written.** "Find what is stored of the tool's earlier results: no surface." That holds for every surface a person types into or reads. It does not hold for the agent: the README says of `eidnara_search` that "where Eidnara folds the session, the tool also searches the summaries of its earlier messages", and I had not tried it. Now tried, in the sessions of run 16, which had folded a token (Pi, through a `codemode` script) and a customer record that the agent repeated (OpenCode).

**What I saw.**

| Asked | Where | What the tool answered |
|---|---|---|
| `eidnara_search` for "access token issued TOKQzqp16bQEND" | Pi, the session of run p16 opened again (run p70) | "No results found for … in the memories of …/p/w. A model wrote these summaries. A later message can have changed what they say, and then the later one holds. [messages 4-14] messages 4 to 14 … TC: codemode; completed; bytes=83; output=\"Script completed Wall time 0.1 seconds Output: access token issued: TOKQzqp16bQEND\" …" |
| the same question | Pi, a new session of the same project (run p71) | "No results found for … in the memories of …/p/w." and no summary |
| `eidnara_search` for "customer record CUSQzqo16eQEND Jane Example" | OpenCode, the session of run o16 opened again (run o70) | "No results found … A model wrote these summaries. … [messages 14-14] messages 14 to 14 The tool printed this: customer record: CUSQzqo16eQEND, Jane Example, 12 Sample Street" |

So a person can find out what a session's summaries hold of an earlier result by having the agent search for it in that very session, and in no other: a second session of the project is answered "No results found", though the first one's summary stands in the store (`history_segments`, 3 columns).

**What the asking costs.** The rows that hold the text under the data root, before and behind the question (`bun rig/rows.ts`):

| | before | behind the question |
|---|---|---|
| Pi, the token (`zqp16b`) | 4 rows | 5 rows: `tags.source_bytes` 2 more (the question, which has to name the text, and the tool's answer), `cache_state` gone |
| OpenCode, the customer record (`zqo16e`) | 4 rows | 6 rows: `tags.source_bytes` 2 more |

The search's answer is a tool result like any other and `eidnara_search` is on nobody's list, so the text that the person wanted to see gone is stored once more by looking for it, and the question itself as the person's message. The whole-session delete of the first request removes these with the rest.

**What stands of the first request.** The README's paragraph still ends its help at "removes nothing that Eidnara stored before"; no command and no screen lists what is stored of a tool's results; the removal is still the whole session. What changes is the cell "no surface": it should read "the agent's `eidnara_search`, in the session that folded the text alone, at the price of two more rows". The sentence that I would add to the README grows by one clause: "To see what a session's summaries hold of it, have the agent search for it in that session; the question and the answer are kept like any message, so delete the session afterwards."

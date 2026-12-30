OUTSIDE explore: under one data root OpenCode's session list is everybody's, so the refusal by name that rows 1.11 and 1.12 hold keeps a second person from nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h339 (explore, fields), the bet "the isolation set, played by people" (O2.7). Build: `origin/main` at `37c95f5311c6b981de2136675ba90a37e7e700b0`, built and installed by the README's Install block on this host (x86_64), OpenCode 1.19.6 (`opencode serve`, driven over its HTTP interface as its terminal drives it), a scripted model. alice and bob have a home and a user file each (`"principal": "alice"`, `"principal": "bob"`) and share one `XDG_DATA_HOME` and one checkout, as rows 1.8 to 1.12 of the set have them.

**What the set holds.** 1.8: no string of bob's answer holds alice's rule. 1.12: bob's pass and his `session.delete` under alice's session id are refused with `session_unresolved`, "and the rows of alice's session stand". Both are `same`, and the people's Eidnara gave the same answers in all four playings (`saw-s3.jsonl`, `saw-c2.jsonl`, `saw-s.jsonl`, `saw-c.jsonl`, rows 1.8 and 1.12).

**What the people saw beside it** (`outside/h339/rig/case1p.ts`, `case1q.ts`, and `probe112.ts` with its log `out/probe112.log`):

1. bob's OpenCode lists alice's session. `GET /session` of bob's server: 2 sessions, alice's among them; `GET /session/<her id>/message` there holds her rule (`zq1o8`). OpenCode keeps its sessions under `$XDG_DATA_HOME/opencode`, which the two share.
2. bob opens it and types. OpenCode answers, and the request to bob's model holds alice's words out of OpenCode's own store (`his model was sent alice's words: true`). Eidnara refuses its own part and tells bob, as a toast: "Eidnara memory: Another session goes on in a folder that its memory does not belong to, so its messages are not queued for new memory. To save memory in that folder, start a new session there." The folder is the same one; what differs is the name (seat h299 reported that wording for one person who changes a name).
3. bob deletes the session in OpenCode: `200 true`. He is told nothing more. alice's OpenCode then answers `404` for her session and lists 1 session.
4. Eidnara's rows that name her session: 24 rows in 14 tables before; 4 s behind bob's delete the same 24 (this is what 1.12 reads); 40 s later, with alice at work in a new session, 6 rows in 5 tables of the kernel's store (`commit_log` 1, `operation_receipts` 1, `decisions` 2, `use_outcome_sessions` 1, `use_outcomes` 1: her memory and its receipts), and the same behind `eidnara daemon restart` and 40 s more. A session that alice deleted herself in the same run went from 18 rows in 13 tables to 7 rows in 4 tables in 4 s.

So on one data root the refusal by name holds for Eidnara's own calls and for about half a minute; the person it refuses reads, continues and deletes the session through OpenCode, has its words sent to a model under his own key, and Eidnara's stored rows of the session follow OpenCode's deletion.

**The same across two projects** (`probe-oc6.ts`, `out/probe-oc6.log`, once, on the serial playing's data root; ada and gus name no person, as the routes of the set's case 6 name none). gus's OpenCode, started in globex's checkout, lists the session that ada made in acme's checkout. He opens it by its id: OpenCode answers, his model is sent ada's words (`zq6o11`), Eidnara tells him nothing and its status reads `Passes: 2 received, 0 rejected`, since OpenCode runs a session under the session's own directory and the plugin's route is acme's project's. His delete answers `200 true`, and the rows that name the session go from 13 in 13 tables to 4 in 4 within 4 s. So rows 6.11 and 6.12, in which a second project's route under the first's session id is refused with `session_unresolved`, are a state that OpenCode does not produce; what a person of the second organization reaches there is the first's session itself.

**Where the documents stand.** The README's paragraph on `principal` says what the name does ("A name keeps your statements from other people only") and offers "or each uses a data root of their own". It says of a deletion under another name: "In OpenCode set it before you delete the session, since OpenCode sends a deletion that was refused one more time and then gives it up", which reads as if the stored rows then stayed; in this build they are gone within 40 s. The README's section on another `XDG_DATA_HOME` says that OpenCode's sessions lie in its directory `opencode`; no sentence joins the two for two people.

**What I would change.**

1. One sentence in the paragraph on `principal`: under one data root OpenCode's own sessions, with every word typed in them, are listed and opened by each person who uses that root, whatever name is set; two people who must not read each other's sessions take a data root each. (Pi keeps its sessions under the person's home, and there the second person needs the first's file or id: rows 1.11 and 1.12 in Pi.)
2. The sentence on the refused deletion says what the build does now: the daemon's own pass removes the stored rows of a session that OpenCode no longer has.
3. In the set, 1.12 could say when it reads ("the rows stand" is read at once), or read a second time behind a maintenance pass where the harness's own store has let the session go.

**Limits.** One host, one build; `probe112.ts` once, the rows of 1.8 and 1.12 in four playings. OpenCode was driven through `opencode serve`, not its terminal. The count of rows is a `LIKE` for the session's id over every column of the two stores.

OUTSIDE use: "listing a tool removes nothing that Eidnara stored before" ends the path: nothing says what was stored, and the only removal is the whole session

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build origin/main d8ffb485e installed by the README's Install block, host x86_64, Pi 1.10.0 and OpenCode 1.19.6, a scripted model, a tool server `crm`.

**The task.** A person lists a tool after it has already run, which is the ordinary order: the name that has to be written shows first in the call itself (see the finding on names that match nothing). The task is then "find out what of a result that was read before the list stood is still kept, and take it out."

**What the documents give.** README line 1566: "… and listing a tool removes nothing that Eidnara stored before." The paragraph ends its help there. It names no way to see what is stored of a tool's results and links to no removal. The removal sections stand some 230 to 260 lines above it ("Removing what Eidnara stored" at line 1308, "Deleting what is stored of one Pi session" at line 1339) and do not name a tool's result as a thing to remove.

**What I did, and what the product said.**

| Step | Pi | OpenCode |
|---|---|---|
| Find what is stored of the tool's earlier results | no surface: `/eidnara-memory-mark list` lists memories, `/eidnara-status` counts tokens and segments, `eidnara doctor` names no stored text. I knew the session only because I had run it. | the same |
| Before (`bun rig/rows.ts $XDG_DATA_HOME/eidnara zq?00c`, the customer record of the first session, read with no list) | `context/store.db tags.source_bytes: 1 row(s)` | `context/store.db tags.source_bytes: 1 row(s)` |
| Take it out | the session's file removed (what `/resume`, Ctrl+D and the confirmation do in Pi), then in another session of the project `/eidnara-forget`: "Pi has no file any more at: 1. …/2026-12-29T17-25-29-639Z_01a2c2d5-….jsonl … A yes deletes what Eidnara's daemon stored of this session: the summaries, the messages and the text that the model was shown. … Type yes to delete:" and I typed `yes` | the session deleted in OpenCode (`session.delete`, answer `true`) |
| After | `rows with zqp00c: 0`, and no file under the data root holds the word | `rows with zqo00c: 0`, and no file holds it |

So the removal works (runs p17, o17), and it costs the whole session: in Pi the person has to delete their own transcript of that session first, since `/eidnara-forget` lists only sessions whose file is gone, and then every summary and message of it goes. There is no removal of one result, and none by tool. For a tool that ran in twenty sessions before it was listed, that is twenty sessions to find by memory and to delete, or the whole store.

**What a pass leaves unestablished.** The two sessions had no fold and made no memory, so I did not see what a summary or a memory that quotes the result keeps behind the delete; the README says the memories stay.

**Where it stands.** No code reads the store by a tool's name for a person: the list is applied as results arrive (`crates/daemon/src/transient.rs`, `TransientTools::marks`) and never to stored rows. The store keeps each result as a row of kind `tool_result` (`tags.kind`, with `session_id`); that table has no column for the tool's name, and I did not find out whether another table has it.

**What I would change.** First the README, two sentences behind "removes nothing that Eidnara stored before": "What it stored of that tool's earlier results stands in the stored history and the summaries of the sessions in which the tool ran. To remove it, delete those sessions: [Deleting what is stored of one Pi session], and in OpenCode the session's own delete." Then, if the store can tell a stored result's tool, one line of the doctor, which reads the list anyway: "`crm_*` is listed now; N earlier results of matching tools stand in M sessions", with the sessions' ids, so that a person knows which to delete. A removal by tool is a larger ticket and I do not ask for it here.

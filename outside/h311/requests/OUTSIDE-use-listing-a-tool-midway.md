OUTSIDE use: a tool is listed while its session is open: nothing says when the list takes force, and from then on the agent loses the earlier results that the store keeps

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h311 (use, usability), host x86_64, build origin/main `2879a1446`, the direct-host fixture in release profile, Pi 1.10.0 in RPC mode and OpenCode 1.19.6 as a server, a scripted model. Walks `pi-F` (twice) and `oc-F` (once) of `outside/h311/rig/`, acts f01 to f04; records `~/research/outside/h311/run/pi-F.json`, `run/first/pi-F.json`, `run/oc-F.json`. The rows are 44 and 45 of `OUTSIDE-use-table-3-forbidden-retention.md`.

**The order of things.** A person does not list a tool before they have seen what it prints. They see a result that should not be kept, open their file, add the tool to `retention.transient_tools`, save, and go on in the session that is open. The README's paragraph has two sentences for this moment (line 1623): "Start your harness again behind a change of the list, and mind that listing a tool removes nothing that Eidnara stored before."

**What I did and saw.** The session starts with no tool listed. The tool `plain` answers "plain entry N: the colour code is zq311uNNx". After each step the walk looks for each entry's text in every file under the daemon's data root (`grep -rl -a -F -- "colour code is zq311u0Nx" <data root>`), folds with `/eidnara-wrapup`, and searches.

| Step | What a surface said | Where the entries' text stands |
|---|---|---|
| f01: entry 1, no list | nothing | entry 1: `context/store.db-wal`, `context/kernel/artifacts/objects/<digest>` |
| f02: `plain` written into the list of the person's file and of the daemon's; nothing started again; entry 2 | nothing, in Pi and in OpenCode | entry 2: `context/store.db`, `store.db-wal`, `kernel/artifacts/objects/<digest>` in Pi; `store.db-wal` and an artifact in OpenCode. The list is not in force |
| f03: the harness started again on the session; entry 3 | Pi: no line on the list. OpenCode's `/eidnara-status`: no line on the list. The daemon's log: "daemon: left out the result of a transient tool: transient_source_capture" | entry 3: 0 files, in both. Entries 1 and 2: as before, in the store's files |
| the fold behind f03 (Pi) | nothing | the `<session-history>` of the next request: "Look up colour entry 1.; TC: plain / TC: plain; completed; bytes=43 / I looked it up." Entry 1 was made and stored while the tool was kept; its summary, made behind the change, has no text. A search for "colour code plain entry" then finds the text of no entry (`entriesWhoseTextASearchFinds`: []), while `store.db` holds "colour code is zq311u01x" |

**What a person would believe, and what is true.**

1. Between the save and the next start. Believed: the tool is transient now. True: every result is kept as before, in the open session too, for as long as the harness runs; in a session left open for a day that is a day of results. The README says to start the harness again, and no surface of the session says which list it holds (seat h276's `OUTSIDE-use-which-list-in-force.md`), so nothing contradicts the belief.
2. Behind the start. The sentence "listing a tool removes nothing that Eidnara stored before" is true of the store and reads as "the past stays as it was". Two people read it, and both are let down. The one who listed the tool because its output must not be kept still has the earlier text on disk, and the only removal is the whole session (seat h276's `OUTSIDE-use-earlier-results-no-way.md`). The one who expected to keep using what the tool had said so far loses it at the next summary: the summarizer is shown the earlier results by the present list (`flat.transient = tools.marks(&flat.wire)`, `crates/daemon/src/wire.rs:423`; `shown_outcome(block.transient, output)`, `crates/daemon/src/history_summarizer_chunk.rs:1523`; `docs/compression-fidelity.md`: "The result of a transient tool is the exception: its short outcome is made at each check"). So the text is on disk, where the search of this walk does not find it, and out of the history, where the agent would have used it. The agent is told neither (my finding `OUTSIDE-use-agent-not-told-result-withheld.md`).

**The other direction** is seat h298's finding and I only saw it again on this tip (row 46 of table 3, both harnesses): once `plain` is off the list and the harness started again, entry 3, which had been left out, stands in `kernel/artifacts/objects/<digest>`, and a later search returns "TC: plain; completed; bytes=43; output="plain entry 3: the colour code is zq311u03x"". Taken together the list is read anew at every pass and in both directions, and no surface says so in either.

**What I would change.** The README, two sentences in the place of the one, each of which I tried (f02; f03 with its fold): "A change of the list holds from the next start of your harness; until then an open session keeps a newly listed tool's results as before. Behind that start Eidnara's summaries leave out the tool's earlier results too, though their stored text stays until you delete the session." And the line of `/eidnara-status` that seat h276 asked for ("Transient tools of this session: …") would end the first belief at once. I ask for no change of what is kept: which of the two the earlier results should follow, the list of their own time or the present one, is seat h298's question and the lead's.

**Limits.** The summary line is Pi's: in OpenCode's walk the wrapup refused until 20 raw messages stood ("Eidnara Wrapup: Nothing To Compact\n\nnothing to compact; 20 raw messages already fit within the keep watermark of 20"), so no summary was made between the change and its undoing there; the files' rows are both harnesses'. The fixture's summarizer repeats what it is shown. In the rig the daemon's user file and the plugin's are two files, written together; a real install has one. The files under the data root were read in the second run of `pi-F` and in `oc-F`; the history line and the searches read the same in both runs of `pi-F`. I did not run the doctor.

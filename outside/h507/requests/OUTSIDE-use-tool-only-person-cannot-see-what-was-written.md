OUTSIDE use: a person whose only harness calls tools has no command that shows what its agent recorded, corrected or retired; the one road is the operator's archive, export and restore, which the README names for another purpose alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1), build of the default branch at `c3e239dc3e`, installed by the README's Install block, x86_64 Linux, 07:24 to 07:25 UTC on 1 January 2027. Record `l01-what-did-it-write.txt` (under `outside/h507/records/` on `eid-outside/eid-1/outside-h507-usability`). The project is the one in which a real Claude Code 2.1.358 had recorded a fact, corrected it and retired it through `memory_write` by the README's command line (rows 70 and 71 of the table), beside one rule in capture's form.

**The question a person has.** The README's line for Claude Code "lets the model record, correct and retire memories without asking". A person who uses Claude Code alone, with neither Pi nor OpenCode, then asks: what has it recorded? What the install gives her:

| Step | Command | What it says |
| --- | --- | --- |
| 1 | `eidnara --help` | `setup`, `doctor`, `daemon ...`, `review ...`, `projects`: no command that lists memories |
| 2 | `eidnara projects` | 27 lines of the form `project:16a05cb4...  (no path is kept for it)  memories stored: 3  waiting: none`: a count for each, and for none of them a path or a workspace's name, also not for the project that Claude Code's launch maps by its directory |
| 3 | `eidnara-host workspace show --workspace ws-1 --directory <project root>` | `{"memories":1,"kept_for_one_person":0,"state":"open","root":"..."}`: a count |
| 4 | `eidnara-host workspace export --workspace ws-1 --directory <project root> --operator me --to <file>` | `eidnara-host workspace: archive the workspace first; nothing was written`, status 1 |
| 5 | `eidnara-host workspace archive ...` | `{"state":"archived","at":"2027-01-01T07:25:01Z"}`, "its people are served as with memory off" |
| 6 | the export again | `{"records":2,"revisions":3,"retired":1,"kept_for_one_person":0,"left_out":{...},"state":"written"}` |
| 7 | `eidnara-host workspace restore ...` | `{"state":"open"}` |

The file of step 6 answers the question whole, in 5 lines of JSON: each revision with its `summary` and `rationale`, its `lineage` and `source_kind`, its `state` (`corrected` for the fact's first text, `retired` for its second), and the writer as a digest of the name (`"author":"principal:3b73..."`). So the road exists and takes seven steps, three of them with memory out of use for everyone on the project (a `memory_write` in between is answered `denied`, row 28), and it is found only by the refusal of step 4: the README gives `workspace export` under "Handing one workspace's memory to another data root" and in no sentence as a way to look. The tool mode itself has no call that lists: a Find needs a word of the record ("A query with no word finds nothing"), so what the agent wrote under words that the person does not guess stays unseen, and a retired record is found by no Find at all.

With Pi or OpenCode on the same project the answer is one command, `/eidnara-memory-mark list`, which shows the tool's records as "not in block (written with the memory tool; a search finds it)" (row 41); it shows no retired record and no earlier text.

**For the statement.** The writes are authorized by the person's launch and her command line; she cannot review what was written under that authority from the harness that wrote it.

**What I would change.** The smaller: one sentence in the README's bullet "What a call of `memory_write` leaves": "To see what the tool recorded, corrected and retired: in Pi or OpenCode on the same project `/eidnara-memory-mark list` shows what stands; without them, `eidnara-host workspace archive`, `export` and `restore` write every revision to a file, and the workspace's memory is out of use between the first and the last." The larger, for the lead's ruling: a read of an open workspace for its operator (an export that needs no archive, or the list that `eidnara projects` lacks), since the file's content is what the person asks for and the archive is what it costs.

**Limit.** One walk on one project of 2 records; the export's leaving out of marked and erased records was read in the README and not run. Whether an earlier seat filed the missing list for the tool-only person before the tool could write I did not find on the branches of h190, h229, h245 and h319; h229's nearest ("a harness with tool access alone can neither store nor correct a sentence") is from before #2680.

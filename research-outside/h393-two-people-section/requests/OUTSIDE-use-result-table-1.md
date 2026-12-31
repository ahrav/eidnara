OUTSIDE use: result table, part 1: the section "Two people on one machine", sentence by run

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3), 01:37 UTC on 31 December onward, host x86_64. Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host; Pi 1.10.0, Node.js 24.24.0, Bun 1.3.14; a scripted model behind a proxy a person (seat h239's rig, with this seat's changes). Two people, mira and otto, are one uid under ONE login: one `HOME`, one `~/.config` (one user file), one `TMPDIR`, one install directory. A person has of their own only what an arrangement names. The folder is one for both in every run: `$S/work/harbor` (a git checkout). Each cell ran once unless a count says otherwise. Evidence: `~/research/outside/` (`shots/` screens, `runs/` command outputs, `proxy-*/` every model request, `shots/typed.log` every typed line with its second), pushed to the seat's branch.

### The arrangements

| tag | data home | Pi directory | `principal` | session ids |
|---|---|---|---|---|
| K | one each | one each | none | both `standup-notes` |
| N0b, N0c | one for both (`$S/sd`) | one each | none | both `standup-n0`, then both `standup-n0c` |
| N0a | one for both (`$S/sd`) | Pi's default for both | none | both `standup-n0a2` |
| N1, N1d, N1f | one for both (`$S/sn`) | one each | `{env:EIDNARA_WHO}`: mira, otto | both `standup-n1`, and ids that Pi made |
| N1w, N0w | one for both (`$S/sn`) | one each | a name each, then none; no summarizer model | ids that Pi made |
| N1u | one for both (`$S/sn`) | one each | otto's `EIDNARA_WHO` unset | `standup-n1`, then a new one |

### The section's sentences (README.md line 461 to 487 at `74b2e19ffc`)

| # | sentence (cut) | run | verdict | what showed it |
|---|---|---|---|---|
| S1 | "Two people who each have a login ... share nothing of Eidnara: each login has its own data home, and so its own daemon and its own store." | not reachable: the worker gives one uid. Read instead: modes of what the product made | not contradicted as far as modes reach | under the data home 4 of 1,672 entries have a group or other bit: the data home itself (mine, 755) and 3 `opened-pi/*.json` at 644 below directories at 700; plugin log directory 700, log 600, issue report 600; nothing of the product in `/dev/shm` |
| S2 | "Whoever attaches to the OpenCode server of another login uses the store of that login." | not run | not reachable | one uid |
| S3 | "Two people under one login have one store where one daemon serves both: with one `XDG_DATA_HOME` and no `host.connection_file` ..." | N0b, N1 | held | one daemon, one `store.db`; `eidnara daemon status` names `Data root: .../sn` for both. The `host.connection_file` half was not run |
| S4 | "Eidnara tells them apart only by a `principal` that each sets" | N1 | held, with a gap in the document | `/eidnara-status`: `Name: mira (from .../eidnara.jsonc, read at ...)`, `Name: otto (...)`. Under one login there is one user file, and the section does not say how each of two people sets a name in it: a literal `"principal": "alice"`, as Configuration shows it, names both. `"{env:EIDNARA_WHO}"` worked; the README names `{env:}` only in a clause on white space |
| S5 | "Where neither sets one, they are one user to Eidnara: a rule that either states for a project is given to both ..." | N0c, N0a | held | otto's first request held mira's rules (`quillfeather`, `saltmarsh`) |
| S6 | "`/eidnara-memory-mark drop-waiting all` then drops what waits of both ..." | N0w | held | 4 rows waited (2 of each); otto's command asked `Drop 4 messages of all your projects in Pi ...?`; after his yes 0 of the 4 were left. The count is the one sign that half are another person's |
| S6' | (line 791) "under the `principal` that you have set" | N1w | held | 4 rows waited (2 under each name); otto's command asked `Drop 2 messages`; mira's 2 still waited |
| S7 | "`eidnara-host workspace delete-memory` takes a project's memories whoever stated them, with a name or without." | N1 | held | `workspace show` before: `{"memories":5,"kept_for_one_person":5,...}`; otto's delete: `{"joined":[],"state":"done"}`; after: `{"memories":0,"kept_for_one_person":0}`; mira's next list: `... has no memory to list.` `show` counts "kept for one person" and not for how many people (here 3 of mira, 2 of otto), and nothing tells mira |
| S8 | "With no name set, a session id ... is one name in the whole store: where the other opens a session of that id in the same folder, and Pi keeps the sessions of both in one directory, as it does by default, it goes on in the first one's session." | N0a | held as written | otto's screen at the open showed mira's messages (2 of her words) |
| S8 | the same, where each has a Pi directory (the case the last paragraph leads to) | N0b, N0c | the sentence is silent; O2.3 not met | finding `OUTSIDE-use-equal-session-id-no-name-second-person-reads-the-first-ones-note` |
| S9 | "With a `principal` each, what was captured under a name is given to sessions of that name alone" | N1, N1f | held for statements; contradicted for the files a message named | statements: otto's first request 0 of mira's words, his list `0 for the project`, `get` by her id `missingObjectIds`. Files: finding `OUTSIDE-use-named-file-of-one-name-is-sent-to-the-other-names-sessions` |
| S10a | "what was captured before the names were set ... stays the project's and reaches both" | not run | not walked | h239 and h299 walked it before #2533 |
| S10b | "and what the agent writes with `eidnara_memory`, stays the project's and reaches both" | N1 | contradicted | finding `OUTSIDE-use-readme-sentence-on-eidnara-memory-reaching-both-is-contradicted` |
| S11 | "OpenCode keeps one database for a data home ..." | not run | not walked | Pi alone in this bet |
| S12 | "To keep two people apart, give each ... an `XDG_DATA_HOME` of their own ...; for Pi set another `PI_CODING_AGENT_DIR` as well ..." | K | incomplete as an instruction | finding `OUTSIDE-use-keep-apart-paragraph-leaves-pi-without-eidnara` |
| S13 | "Under one login this keeps the memories and sessions of the two from mixing, and each can still read the other's files." | K | held for memories and sessions; the operator's records mix | memories: each one's new session held 0 of the other's words (mira: her 3 rules; otto: his own). Records: finding `OUTSIDE-use-one-plugin-log-for-two-data-roots` |

### The sentences of "Configuration" that the section points to

| # | sentence (cut) | run | verdict | what showed it |
|---|---|---|---|---|
| C1 | "Eidnara saves captured statements under that name and delivers them only to sessions of the same project that name the same principal." | N1 | held | as S9 |
| C2 | "What the agent creates with `eidnara_memory` in a session that names you is kept for you alone ...; the tool's answer says which." | N1 | held | `"note":"Kept for mira alone: no other person's session lists or finds it ..."` |
| C3 | "`/eidnara-status` says which name its captures go by, and the list of `/eidnara-memory-mark` says which name the memory commands read as." | N1 | held | `Name: otto (from ...)`; `This session reads as "otto": 2 of them are kept under that name, 0 for the project.` |
| C4 | "In the memory block the line of a statement that is kept for you says `(for this user alone)`" | N1 | held | `mem_2a1b...: (for this user alone) User stated: Every commit message ...` |
| C5 | "A name that cannot be read turns Eidnara off in that harness ..., and it says so." | N1u | held in a new session | `Warning: Eidnara is off: The "principal" in .../eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.` The advice names the file alone; under one login "take the name out" takes it out for the other person too. In a session that Pi went on with (a long history on the screen) the warning was not in the 50 lines shown |
| C6 | "A session that Eidnara served under one name is refused under another, and so is its deletion: set the earlier name, or none, to go on with it." | N1, N1d | held; the words on the screen say something else | refused: `(session_unresolved): this session is not open on this route; start a new session.`; deletion: `Not confirmed ... Eidnara's daemon did not say that it is deleted.` (rows before and after: 11 and 11). On 5 surfaces (two warnings, the note tool's error, the status, the footer) the cause "another name" stands 0 times and "another folder" 2 times, in the same folder; the advice is "start a new session" 3 times and "fork this session" once, the README's "choose another id" 0 times. The words are in work under #2421 (its branch has "under another name than the one it has now, or under none"); seat h239 filed the same on 29 December |
| C7 | (Deleting what is stored of one Pi session) "What it lists: each session of this project whose file is gone from every place where Eidnara has seen it." | N1d | held to the letter; O2.3 not met by it | finding `OUTSIDE-use-forget-lists-the-other-persons-deleted-sessions-and-an-equal-id-blocks-ones-own-delete` |

### The cases in which O2.3 was not met

| # | arrangement | what the second person received, or what one did to the other | count | documents |
|---|---|---|---|---|
| 1 | one store, no name, a Pi directory each, equal id (N0b, N0c) | the first one's session note by `eidnara_note`; his note in her session; her note then reads "taken back" | 1 word each way, 1 false line each, 2 runs; notices 0 | S8 is silent on this case |
| 2 | one store, a name each (N1d) | `/eidnara-forget` lists her deleted sessions with file paths and ids to him; his `yes` is refused with no cause | 2 of 2 entries held a path of hers | no sentence |
| 3 | one store, a name each, equal id (N1d) | his refused file of the id keeps her from deleting her own session | 1 of 2 of her sessions; 63 rows stayed until he deleted his file | no sentence |
| 4 | one store, a name each (N1f) | the path of a file that her message named, in his block, as "a message of the user" | 1 word each way, 1 run each way | S9 reads the other way |
| 5 | a data home each, equal id (K) | no content; her session's passes under his `session 1` in his issue report, her last log line in his `doctor` | 7 of 12 facts, 3 of 6 passes | S13 |

With a data home each and a Pi directory each (K), no word of either person reached a model request, a list, a search or a status of the other in this walk: the statement held there for content.

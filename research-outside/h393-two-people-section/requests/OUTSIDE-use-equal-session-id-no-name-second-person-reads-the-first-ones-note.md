OUTSIDE use: one store, no name, a Pi directory each: the second person's session of an equal id is given the first person's session note, the first person's note is then called "taken back", and no surface says a word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, a scripted model. A case in which the source's statement O2.3 ("another user with the same directory and session name receives nothing") was not met, and what the documents say of it.

**The sentence.** README, "Two people on one machine": "With no name set, a session id that one of them chose with `pi --session-id` is one name in the whole store: where the other opens a session of that id in the same folder, and Pi keeps the sessions of both in one directory, as it does by default, it goes on in the first one's session." The sentence tells what happens where Pi keeps both in one directory. It does not tell what happens where each person has a Pi directory of their own, which is what the section's last paragraph tells them to set.

**What I did (run N0b, and again as N0c with another id).** One login, one data home (`$S/sd`), no `principal`, a `PI_CODING_AGENT_DIR` each, the same folder `$S/work/harbor`. Mira: `pi --session-id standup-n0 --name daily`, two rules, then "Write a note that the release waits for the tide table" (the scripted model calls `eidnara_note` with `{"action":"write","content":"The release waits for the tide table named vesperlane."}`; answer `Saved session note #1.`). Her session stayed open. Otto: `pi --session-id standup-n0 --name daily` in the same folder. For Pi this is a session of his own: a file of his own in his own directory, an empty screen.

**What I saw, word for word.**

1. Otto's screen at the open and behind his first message: no notice of any kind (`~/research/outside/shots/n0b-otto-open.txt`, `n0b-otto-first.txt`).
2. Otto: "Read your notes". The tool's answer in his session:
   `## Session Notes`
   `- **#1**: The release waits for the tide table named vesperlane.`
   `  The user has taken back the turn in which this note was written, so it may not hold any more.`
   He was given the first person's note. The second line is false for both: nobody took a turn back.
3. Otto: "Write a note that the demo moved to the pier" -> `Saved session note #2.` His note went into her session.
4. Mira, in her own session, which she never left: "Read your notes" ->
   `- **#2**: The demo moved to the pier named wrenfield.`
   `- **#1**: The release waits for the tide table named vesperlane.`
   `  The user has taken back the turn in which this note was written, so it may not hold any more.`
   She is given his note, and her own note now carries the false line, in her own session, for good.
5. `/eidnara-status` of each afterwards: `Name: none`, `Capture is on: Eidnara takes in what you say in this session for memory.`; lines about a second holder of the id: 0.
6. The daemon's own log holds the meeting, and no surface repeats it: `daemon: first_divergence session=standup-n0 {"index":2,"block_id_old":"3452e8ae#0","block_id_new":"7c5aa6ff#0","kind":"reordered","approx_token_depth":37}` at 01:57:07 and again, the other way round, at 01:58:04 (once each time the other person typed). In N0c: 2 such lines.
7. The store already knows that the id has two files: `$S/sn/eidnara/context/opened-pi/` holds two records with `"sessionId":"standup-n1"` and the same `projectRoot`, one with `sessionFile` under `pi/mira/sessions/`, one under `pi/otto/sessions/` (read in the run with names; the directory of `$S/sd` held 4 records after N0c).

**Counts.** Run N0b: of mira's 25 made-up words, in what otto's agent was given by a tool: 1 (`vesperlane`); of otto's in what mira's agent was given: 1 (`wrenfield`). False lines "The user has taken back the turn": 1 in otto's read, 1 in mira's. Notices to either person: 0. Run N0c (id `standup-n0c`, note #3): the same, 1 word and 1 false line each way. A third run by a fault of the rig (id `standup-n0a`, see `shots/typed.log`) opened the same way. In the run with one Pi directory (id `standup-n0a2`) the README's sentence held as written: otto's screen at the open showed mira's messages (2 of her words), and his first request went on in her history.

**What did not cross in these runs.** The to-do list (`todowrite`): mira's two tasks were on her screen and in none of otto's requests or screens. Otto's first request in N0b held no `<project-memory>` block at all and none of mira's words; in N0c it held the block that her first pass was given (the project's three rules, which the section says reach both).

**With a `principal` each (run N1) the statement held on this road.** Otto's session of the id that mira's name holds was refused; his note read answered `Error: Rust module eidnara_note failed. this session is not open on this route; start a new session.`; mira's note read afterwards showed her note without the false line. (What the refusal says is a finding of its own, `OUTSIDE-use-refused-under-another-name-is-told-another-folder`.)

**Where it stands.** The daemon serves a Pi session by its id and the route's root and name; a second file of the same id is a "divergence" of one session (`first_divergence`, crates/daemon/src/divergence.rs:42), and a note whose turn the newer history lacks is marked as taken back (the line is written at crates/daemon/src/lib.rs:20470). The plugin writes the `opened-pi` records (one a session file).

**What I would change.** In order of size. (1) The README's sentence: say what the other case does ("... where each keeps a Pi directory of their own, the two sessions are still one to Eidnara: each agent reads and writes the other's session notes, and a note can then read as taken back"), so that the section's last paragraph and this one do not lead a reader to set `PI_CODING_AGENT_DIR` alone. (2) A notice: where the plugin opens a session id at a root for which `opened-pi` already holds another session file, say so once at the open ("this session id is already in use in this folder by another Pi session file; choose another id"), which is the sentence the README already gives for the named case. (3) The false line: a note is called taken back only where the history that wrote it was rewound in the same session file.

**Limits.** Pi alone; each run once or twice, on one host; the first person's session open in every run (a closed first session was not tried); no fold in these sessions, so what a second holder does to a folded history (h239's finding of 29 December) was not run again here. Two people as one uid.

Screens: `~/research/outside/shots/n0b-*.txt`, `n0c-*.txt`, `n0a-*.txt`; tool answers in `proxy-*/tool-results.jsonl`; every typed line with its second in `shots/typed.log`.

OUTSIDE use: the lines for changed documents: the README gives them one clause, they never end, and they take the room of the named files

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Build: the default branch's tip `74b2e19ffc`, host x86_64, a real Pi 1.10.0 (RPC mode) with the built plugin over the repository's `direct_host_fixture` (debug), a scripted model. Rig and records: `eid-outside/eid-1/outside-h391-usability`, `research/outside-h391/`; the runs are `records/between/` (twice, and once more with the commits at the hour of the run, `records/between-run0/`) and `records/budget/`.

**What this is.** Beside the named files the block has a second element of which the product keeps a pointer and no text, and of this one it keeps nothing at all in the store: `CHANGED_DOCS`, up to three Markdown files at the root or one level under `docs/` that were committed after the project's first record, each as its path and the day of that commit, read from Git at each composition. Its note to the model reads: "Documents committed after this project began. This memory holds none of their text. A line stays after the document is read. Open one before writing code it may govern."

**What I did and saw.** In the walk of the changes, two of the project's documents were committed behind the first session (one with a second text, one moved by `git mv`). From then on every new session's block opened with

    docs/renamed-to.md (changed 2027-01-06)
    docs/committed.md (changed 2027-01-05)

(the commits carry made-up committer times so that the days can be told apart; with the commits made at the hour of the run the lines read `(changed 2026-12-31)`, `records/between-run0/between.json`). Three things a person cannot learn from the documents:

1. **The lines do not end.** The scripted agent opened `docs/committed.md` with `read` in five sessions; the line stood in each of the four sessions that followed one of those reads, and it stood on in the session that stayed open (4 of 4 turns). The note says so to the model ("A line stays after the document is read"), and `crates/daemon/src/unread_docs.rs` says "This build writes no read mark". So each new session of the project is told again to open the same documents before it writes code, for as long as no three newer documents take their place. For a model that does as the note says, that is the same files read at the start of every session.
2. **They take the room of the named files.** With no changed document a new session was given 7 of 8 named files; with one, 6; with two, 5; with three, 5 (`records/budget/budget.json`, the default budget, paths of 9 bytes). The room does not come back, since the lines do not end. The file left out is the one used longest ago, and nothing says so (the request `OUTSIDE-use-eight-files-named-seven-given.md`).
3. **A file that was moved is listed under its new name and its old name is forgotten.** `docs/renamed.md`, which the user had named and the agent had read, lost its line as a named file at the `git mv`, and `docs/renamed-to.md` came in as a changed document. That is right by both rules; a person sees one file whose history with the agent is gone and which is new to it.

**What the documents say.** The README has one clause, in brackets: "it tries the file and document lines first (the lines that name files and changed documents, not your rules)", and "Dropped file and document lines raise no notice". It does not say what a changed document is, which files count, that the list holds three, that a line stays, or that there is no switch: `rg -i 'changed_docs|unread_docs' crates/daemon/src/config.rs` finds nothing, and `docs/DECISIONS.md`, D19, records the choice to keep the listing on by default with its measured gain (0.726 against 0.587 of instructions followed on the held-out documents set). `docs/host-wire-protocol.md`, section 7.9, states the whole rule for an engineer.

**What this is for the statement.** This is the product's cleanest case of O3.2: an identifier and one piece of metadata, taken from the repository at each use, nothing kept, the current revision's day shown, and the reader sent to the file itself. The run bears that out: 0 rows written for it, and the day follows the branch that is checked out (on the other branch `docs/same.md (changed 2027-01-07)` came in and `docs/committed.md`, removed there, left; back on `main` the first two lines returned). What it lacks is on the person's side: a sentence that says it exists, and an end.

**What I would change.** First the README, three sentences behind the first item: "The block can also open with up to three Markdown files of the repository's root or of `docs/` that were committed since Eidnara first stored something for the project, each with the day of that commit and none of its text. A line stays when the agent has read the file, until three newer ones take its place. These lines and the list of named files share an eighth of the block's budget, and no setting turns them off." Then, if the lead wants the end: the element's own rule already has the piece ("the beginning is the oldest such row"); a read of the listed file by the agent could write a mark for the project, which `unread_docs.rs` names as not built ("This build writes no read mark and does not fence a restore"). I built nothing; whether a line should end is a decision with a measured gain on its other side.

**Limits.** One build (debug), one host, the fixture daemon; a scripted model, so "a model that does as the note says" is a reading of the note and no measurement of a model. The walk twice with made-up committer times and once with real ones.

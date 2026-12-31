OUTSIDE use: `eidnara projects` reads an archived workspace as any other, with a count that nobody is served, and holds no line for an archive of an empty id or for a deleted workspace (a run of what seat h407 read from the ticket's diff)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. Release build of the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f, installed by the README's Install block (`eidnara-host --version`: `sha256: 8e3b9013a4280825619f03c939216f13fd5b4e3d93eb837c9c8fe23c7a9b9811`); one daemon under a data root of the seat's own, memories by the README's seeding statement. Seat h407 wrote, from the diff of ticket #2212 before it landed, that "a deleted workspace and an id that was archived and never written still stand in no list, and a listed project does not say whether it is archived". This is the run of those three on the landed command; the lead took h407's finding at 05:18 UTC, so this adds the lines and nothing else.

**What I saw, word for word (`acts.log` E05 to E07, `looks.log` L06 to L08).**

1. Archived, with memories. `eidnara-host workspace archive --workspace w-arch --operator opr-h439` printed `{"state":"archived","at":"2026-12-31T13:17:44Z"}`, exit 0. Behind it the list's line for `w-arch` is, as before, `project:340736f0e76d2fe6f296b34142d271d05802d0622b857077f785450ba9a5334d  (no path is kept for it)  memories stored: 3  waiting: none`, and `--json` holds `{"digest":"340736f0…","memories":3,"waiting":{}}`. `workspace show` prints `{"memories":3,"kept_for_one_person":0,"state":"archived","operator":"opr-h439","at":"2026-12-31T13:17:44Z"}`. A Find of the workspace names 0 results with `"outcome":"complete"`. So the list says 3 where the workspace's people are served 0, and of 8 lines none says which are out of use.
2. Archived, with nothing under the id. `archive --workspace w-never` printed `{"state":"archived","at":"2026-12-31T13:17:45Z"}`, exit 0. The list holds no line for it (8 digests before, the same 8 behind). `show --workspace w-never` prints `{"memories":0,"kept_for_one_person":0,"state":"archived","operator":"opr-h439","at":"2026-12-31T13:17:45Z"}`: the archive stands, and the first write under the id will be refused (README, line 1514), and the only way to find it is to know the id.
3. Deleted. `delete-memory --workspace w-del --operator opr-h439` printed `{"joined":[],"state":"done"}`, exit 0. The line of `w-del` (`8ec8b2a8…`, `memories stored: 3` before) is gone, and `show --workspace w-del` prints `{"memories":0,"kept_for_one_person":0,"state":"open"}`, the same 53 bytes as for an id never written. The count followed the delete, which is for the statement; what the list cannot give is the line "this was here and was deleted".

**The documents.** The README's seven sentences on the command (lines 872 to 879) and Section 7.24 of `docs/host-wire-protocol.md` say what is counted ("the count of the live rows … rejected and quarantined rows among them") and do not hold the word `archive`. Nothing that the run printed contradicts a sentence; the sentences are silent on the state.

**Where it stands in the code.** `read_stores` in `crates/daemon/src/projects.rs` takes its projects from the session roots, the waiting sources and `projects_with_decisions` (`crates/kernel/src/envelope.rs`, line 767, live rows alone). The daemon holds the archive state of every digest in memory (`crates/daemon/src/kernel_routes/archive.rs`), and `host.projects` does not read it.

**What I would change.** `host.projects` adds, for each object, `archived` where an archive stands, and one object for a digest that is archived and holds nothing; the command prints `archived` on the line. That is one more member of Section 7.24 and its TypeScript peer, so it is a wire change and a ticket's work, not a prototype of mine.

**Limits.** One host, one build, one data root, one run of each line. Records on the seat's branch `eid-outside/eid-1/outside-h439-ergonomics` under `outside/h439/out/`: `acts.log`, `looks.log`.

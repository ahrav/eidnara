OUTSIDE use: the export's own advice archives a mistyped id, and then writes an empty file with exit 0

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6. Build: a release build of the default branch at e39478d2bd6974257ac84d897780a223775d3544 by the README's Install block (`sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`), a data root of the seat's own (`$S/a`) with six workspaces, memories by the README's seeding statement. The document: the README's section "Handing one workspace's memory to another data root".

### What I saw

The workspace is `alpha`; the person types `alhpa`. Records X03, X04 and X05 of `walk.log`, three lines in a row, word for word:

```
$ host workspace export --workspace alhpa --operator op-h370 --to $C/alhpa.mem
stderr: eidnara-host workspace: archive the workspace first; nothing was written
exit: 1

$ host workspace archive --workspace alhpa --operator op-h370
stdout: {"state":"archived","at":"2026-12-30T20:29:37Z"}
stderr: eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
exit: 0

$ host workspace export --workspace alhpa --operator op-h370 --to $C/alhpa.mem
stdout: {"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
stderr: eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
exit: 0
```

The file is 136 bytes, its two frame lines and no revision:

```
{"form":"eidnara-workspace-memory","version":1}
{"lines":0,"sha256":"f985fe2e19f35bf21ac79b49c6631192cf2acdecc7f19c37ae6e90dd69f7c224"}
```

Three things are wrong for the person in these three lines.

1. The first refusal reads the same for an id under which nothing is stored as for a workspace that holds memory and is open (record H02, the right id before its archive, printed the same line). It tells the person to archive, and the person who does what it says archives an id that is no workspace. The README's archive paragraph warns of this for the archive ("An id under which nothing is stored is archived as well, so read the workspace first with `eidnara-host workspace show`"); the hand-over's section has no such sentence, and here it is the command, not the person's slip alone, that leads there.
2. The export of nothing answers `written` with exit 0 and a file, under a line that speaks of "this workspace's memories". A script that checks the exit status carries an empty file to the other data root, where (at the head of the open branch of ticket #2304, 960b51ea0, record R07 of `replay-2304.log`) it reads in as `{"records":0,"revisions":0,"carried_for_one_person":0,"left_behind":0,"state":"done"}`, exit 0. The hand-over then reads as done on both roots, the real workspace `alpha` was never archived or written, and if the person goes on to the delete that ends a hand-over, with the right id this time, the memory is gone and no file holds it. The file does not name its workspace (finding `OUTSIDE-use-the-file-names-no-workspace`), so nothing later shows the slip but the count 0 in a line that has scrolled away.
3. The archive stays on the mistyped id. Seat h357 filed what that does later: a first write under that id is refused with `admission_policy` (its finding "done for nothing and pending for all"). In this walk a seeding `put` to the id `alpha`, left archived behind its hand-over, answered `seeding rejected (invalid: admission_policy); nothing was written` (record E03) until a `restore`.

Counts: 1 of 1 export of an id that holds nothing was written with exit 0; 1 of 1 refusal of an open id that holds nothing advised the archive; 0 lines of the three name the count of memories before the act.

### What it means for O2.6

No neighbour's row changed in these three acts (the rows of the six workspaces of the data root were equal before and behind each). The statement's "transferred" is not met in the sense that the person believes a transfer was made and none was.

### Where it stands in the code

- `crates/portable-gateway/src/export.rs`, `held`: `Some(None) => return Err("archive the workspace first; nothing was written")` is taken for every `available` answer whose `archive` is open, whatever `rows` would hold; and an answer with no row goes on to `written(&rows)` and `place`.
- `docs/host-wire-protocol.md`, Section 7.23: `kernel.project.export` answers a project "of which the store holds no such row" with empty `rows`; the method has no word for "nothing is stored here".
- The file of nothing is held by a test, so it is a decision and no slip of the code: `an_export_of_an_open_workspace_is_refused` in `crates/daemon/tests/workspace_lifecycle/export.rs` archives an id `never-written`, exports it and asserts the line with `"records":0 ... "state":"written"`, status 0 and the two-line file. What I would change below asks the lead to weigh that decision against these three lines; the first refusal's advice (point 1) is held by no test for an id that holds nothing.

### What I would change

1. An export that would carry 0 revisions writes no file and exits 1: "nothing is stored under this workspace; nothing was written" (with the left-out counts where records exist and all were left out, since that case is a real workspace).
2. The refusal for an open workspace reads the count first: where `kernel.project.show` (or the export's own answer) holds no record, it says "nothing is stored under this id" and does not advise the archive.
3. The section gets the archive paragraph's sentence: read the workspace with `workspace show` before you archive it for a hand-over, and compare `records` minus `retired` in the export's line with the `memories` that `show` printed.

### What shows it

`~/research/outside/out/walk.log`, records H02, X03, X04, X05, E03; `~/research/outside/out/replay-2304.log`, record R07; `~/research/outside/files/alhpa.mem`; the same under `outside/h370/` on the branch `eid-outside/eid-1/outside-h370-usability`.

### Limits

One host, one build of the default branch and one of ticket #2304's head; each of the three lines typed twice, the second time on a fresh data root (`replay.log`, the same words and statuses). Seat h357's records hold the same slip for `archive`, `restore` and `delete-memory`; this finding adds the export and its advice.

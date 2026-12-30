OUTSIDE use: the hand-over's file does not say whose memory it holds, when it was written or what was left out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred ... without touching another workspace"). Build: a release build of the default branch at e39478d2bd6974257ac84d897780a223775d3544 by the README's Install block (`eidnara-host --version`: `sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`); data roots of the seat's own; memories by the README's seeding statement; no harness and no model. The documents: the README's section "Handing one workspace's memory to another data root" and `docs/portable-contract.md`. A replay of the far side ran on a build of the head of the open branch `eid/eid-1/2304-workspace-import` (960b51ea0), which has the command that reads a file; I built it, typed lines against it and read its README change with git, and read no page of a pull request.

### What I saw

The file that `eidnara-host workspace export` writes has a first line `{"form":"eidnara-workspace-memory","version":1}`, one line a revision, and a last line with the count of lines and a digest. It holds no workspace id, no project root, no data root, no time, no operator, no build, and none of the counts that the command prints. Four runs show what that costs a person who carries it.

1. Two files of one workspace, written 2 minutes 44 seconds apart (records H04 and H08), are the same bytes: `sha256sum` gives `7cb88904b97dc77afe9d3e351a23883df7dcd104f6f46e8dc8657616741dd088` for both. Nothing in a file says which of two exports of a workspace is the later one.

2. A file named for one workspace can hold another's memory, and neither the file nor the line says so. Record X06: the neighbour's id beside the directory of the archived project (the README: the directory "then names the project in the id's place"):

```
$ host workspace export --workspace beta --directory $P/alpha --operator op-h370 --to $C/beta.mem
stdout: {"records":7,"revisions":7,"retired":0,"kept_for_one_person":1,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
stderr: eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
exit: 0
```

`beta.mem` holds 7 of 7 made-up words of the project `p/alpha`, 0 of beta, and `cmp carry/beta.mem carry/p-alpha.mem` finds them equal (2,443 bytes, `b5d441597d49...`). The workspace `beta` holds 7 other memories and was open. Seat h357 filed that the id beside a directory "names nothing" for `archive` and `delete-memory`; for the export the consequence is a file that leaves the data root under a wrong name, and it is the file that a second person reads.

3. What was left out stands in the command's line alone. Record H04: `"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0}` is printed once on standard output; the file's last line reads `{"lines":18,"sha256":"2eb66ab2..."}`. A receiver cannot tell from the file that one memory of the workspace did not come, nor (for a workspace with marked memories) how many stale or disputed ones stayed behind. The line counts and names no key, so the person who typed it cannot tell which memory was left out either.

4. The one thing the command makes the person type beyond the workspace and the place is recorded nowhere. Record X10: without `--operator` the export answers `eidnara-host: workspace export requires --operator` and the usage, exit 2. The export "changes nothing in the store" (its usage line), the file does not hold the operator, and `crates/daemon/src/bin/eidnara-host.rs` says of `parse_export`: "The operator is asked for as by every act that takes one, and is sent nowhere."

On the far side, at the head of ticket #2304's branch (records R05 and R07 of `replay-2304.log`, a data root `d` served by that build, with a workspace `alpha` of another organization that holds 4 memories):

```
$ host workspace import --workspace alpha --operator op-h370 --from $F/p-alpha.mem
stdout: {"records":6,"revisions":6,"carried_for_one_person":0,"left_behind":1,"state":"done"}
exit: 0
show moved: d:alpha=4/0o->10/0o
```

A Find for "opens" under `alpha` then answers 10 results, 6 of the project that was handed over and 4 of the other organization's own. The import had nothing to compare the id with, since the file names none, and it said nothing of the 4 memories that stood there. Taking the 6 out again is six erases by key: `delete-memory` would take the other organization's 4 as well. And the empty file of a mistyped id (finding `OUTSIDE-use-export-advice-archives-a-mistyped-id`) reads in as `"records":0 ... "state":"done"`, exit 0, under the line "each memory stands here as a seeded statement does".

Counts: 0 of 7 files written in the walk name their workspace; 2 of 2 pairs of files compared were byte-equal where a person would expect them to differ (two times, two names); 1 of 1 import into an id that held another organization's memory was taken with no word.

### What it means for O2.6

On one data root the export touched no neighbour: in the 17 acts of the walk that ran an export, the rows of every other workspace of the data root were equal before and behind (but for the 200 memories that the neighbour itself wrote in the one act that had it work meanwhile), and the 7 files, and the 60 of that act, hold 0 made-up words of a workspace other than the one that the line resolved to (table requests). But "without touching another workspace" has a second half on the root that receives, and there the file gives the command and the person nothing to hold the id against: the natural id is the old one, and where another team uses it the two memories are joined.

### Where it stands in the code

- `crates/portable-gateway/src/memory_file.rs`: `HEAD` (form and version alone), `Revision` (`deny_unknown_fields`, no member for a workspace), and `written` (the last line: `lines` and `sha256`).
- `crates/portable-gateway/src/export.rs`: `Exported` (the line's counts, which `written` does not get) and `WorkspaceExport` (the comment on `to`; no operator is kept).
- At 960b51ea0: `crates/portable-gateway/src/import.rs` and `memory_file.rs` `revisions` read the same form, version 1.

### What I would change

1. A second line in the file, ahead of the revisions: the workspace's id as the route resolved it (for a mapped project its root, or a digest of it where the path should not travel), the time of the export, the build, and the line's counts (`records`, `revisions`, `retired`, `kept_for_one_person`, `left_out`). The digest of the last line then covers it. A version 2 of the form, or a member that version 1's reader ignores, is the lead's to choose while no release has the file yet.
2. The import prints what that line says before it stores, and where the target id already holds memory it stops unless the person says so (`--into-existing`), as `delete-memory` has the person check an id with `show`.
3. The export's line on standard error says which workspace it wrote where a directory was given ("the project at <root>"), as seat h357's prototype does for archive, restore and delete.
4. Either `--operator` is written into the file's new line (who made it), or the export stops asking for it.

### What shows it

`~/research/outside/out/walk.log` (records H04, H08, X06, X10), `~/research/outside/out/replay-2304.log` (R05, R07), the files under `~/research/outside/files/`, and the same on the branch `eid-outside/eid-1/outside-h370-usability` under `outside/h370/`.

### Limits

One host; the lines of the default branch typed twice, the second time on fresh data roots (`replay.log`: the two exports byte-equal again, `beta.mem` and `p-alpha.mem` byte-equal again); workspaces of at most 207 memories but for the one of 8,193. The lines against ticket #2304's head were typed once. The import is a ticket in work: its head can have changed since 18:42 UTC, and I ran it for these lines alone.

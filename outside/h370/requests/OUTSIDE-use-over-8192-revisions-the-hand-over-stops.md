OUTSIDE use: a workspace of more than 8,192 revisions cannot be handed over, and the README names no bound

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at e39478d2bd6974257ac84d897780a223775d3544, made by the README's Install block (`eidnara-host --version`: `sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`). The documents in hand: the README's section "Handing one workspace's memory to another data root" (on the default branch since #2303 landed at 18:23 UTC on 30 December) and `docs/portable-contract.md`. No harness and no model: a daemon under a data root of the seat's own (`$S/c`), memories by the README's seeding statement.

### What I saw

A workspace `big` with 8,193 memories of about 60 bytes each, every one a seeding `put` (8,193 of 8,193 answered with exit 0). I followed the section's first sentence: look, archive, write the file. Record X01 of `walk.log`, word for word:

```
$ host workspace show --workspace big; host workspace archive --workspace big --operator op-h370; time host workspace export --workspace big --operator op-h370 --to $C/big.mem
stdout: {"memories":8193,"kept_for_one_person":0,"state":"open"}
{"state":"archived","at":"2026-12-30T20:29:04Z"}
stderr: eidnara-host workspace: read; nothing was written
eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
eidnara-host workspace: the workspace holds more than one export can carry (8192 revisions at most); nothing was written
real	0m0.139s
exit: 1
```

So the path stops at its second step, behind an archive that already serves the workspace's people as with memory off. The line names a bound and no way on. The README's section names no bound at all: `grep -n '8,192\|8192\|8 MiB' README.md` finds one line, line 120, on the list of a project's memories, and none in the section. `docs/portable-contract.md` does not name the export. The bound stands in `docs/host-wire-protocol.md`, Section 7.23 ("`rows` is held to the bounds of a page of `kernel.read`, 8,192 rows and 8 MiB"), which the section does not point to.

The bound counts revisions, not memories: a memory corrected twice is three, and a retired one is carried and counts (in the walk's first file, 15 records were 18 revisions). So retiring does not bring a workspace under it. The one act of the documents that does is an erase, which the export leaves out and counts. Record X02: I erased one memory by its key and typed the same export again:

```
stdout: {"joined":[],"state":"done"}
{"records":8192,"revisions":8192,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0},"state":"written"}
real	0m0.217s
exit: 0
```

The file is 2,585,496 bytes for 8,192 revisions of about 60 bytes of text each (about 316 bytes a line). At that weight a line, the second bound (8 MiB) is reached first by a workspace whose revisions average more than about 750 bytes of text. The second bound by a run (`out/export-over-8-mib.log`): a workspace `wide` of 29 memories of 300,000 bytes of text each (29 of 29 seeding statements taken, each in parts behind a `--seed` of its own) reads `{"memories":29,...}`, is archived, and is refused with `the workspace holds more than one export can carry (8 MiB of revisions at most); nothing was written`, exit 1.

Counts: 1 of 1 export of 8,193 revisions refused with nothing written; 1 of 1 export of 8,192 written; 0 sentences of the README or the contract name the bound; 0 documented ways to hand over the larger workspace whole, other than the whole data root moved with its daemon stopped, which takes every other workspace along (seat h342's finding "no move of one workspace").

### What it means for O2.6

"The memory of a workspace can be ... transferred ... without touching another workspace" is not met for a workspace over the bound: its memory cannot be transferred alone at all, and the attempt leaves it archived. A person learns the bound only from the refusal, after the archive, and `workspace show` prints memories, not revisions, so the look that the README advises cannot tell beforehand (8,193 memories here; a workspace of 5,000 memories each corrected once would read 5,000 and be refused).

### Where it stands in the code

- `crates/portable-gateway/src/export.rs`: `EXPORT_BOUNDS: [usize; 2] = [8_192, 8]`, and in `held` the answer's `over` turned into the line "the workspace holds more than one export can carry".
- `docs/host-wire-protocol.md`, Section 7.23: `kernel.project.export` answers "in one page"; "where the rows of the carried records pass either, the answer carries `archive` and `over`".
- The head of the open branch `eid/eid-1/2304-workspace-import` (960b51ea0, the import; read with `git diff` for these two files alone, no page of a pull request) leaves `EXPORT_BOUNDS` and the one page as they are, and its README adds no sentence on a bound.

### What I would change

1. Page the export as `kernel.read` pages its matches: the file's form already ends with a count of lines and a digest over all of them, so a file of several pages needs no new form. Then no workspace is too large to hand over.
2. Until then, three small things. The README's section states the bound ("at most 8,192 revisions or 8 MiB of them; a correction and a retired memory count") beside its first sentence. The refusal says how many revisions the workspace holds and that the archive it asked for still stands (`workspace restore` ends it). And `workspace show` prints `revisions` beside `memories`, so that the look before the archive tells.
3. The order of the section's first sentence ("archive the workspace and write it to a file") makes the refusal cost an archive. A dry run (`export` without `--to`, or the bound checked by `show`) would let a person learn it while the workspace is open.

### What shows it

`~/research/outside/walk.log`, records X01 and X02 (the line typed, both streams, the exit status); the same on the branch `eid-outside/eid-1/outside-h370-usability` under `outside/h370/out/`. `rig/bigput.sh` made the 8,193 memories.

### Limits

One host, one build; each line typed twice, the second time on a fresh data root with 8,193 new memories (`replay.log`: the same words, the same statuses, the same 2,585,496 bytes); the bound of rows with memories of one small size, the bound of bytes once with 29 large ones. I did not time or size an export of a page in a second process that reads it.

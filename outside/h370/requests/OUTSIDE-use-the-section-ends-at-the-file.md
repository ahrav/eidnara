OUTSIDE use: the hand-over's section ends at the file: the way in changes every key, and nothing says how the giving root ends

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at e39478d2bd6974257ac84d897780a223775d3544 by the README's Install block (`sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`), two data roots of the seat's own, memories by the README's seeding statement, and a small host of the contract of my own (`rig/ask.ts`). The far side is in work as ticket #2304 (open branch `eid/eid-1/2304-workspace-import`, head 960b51ea0 of 18:42 UTC, which I built and typed against; no page of a pull request read). This finding says what a person meets on the default branch until that lands, which part the branch's head changes by a run, and which part it leaves.

### The path as the documents give it, and where it stops

The README's section "Handing one workspace's memory to another data root" has three steps: archive, write the file, "carry the file from there". Then: "This build writes the file; the command that reads one into another data root is not in it yet." Steps one and two went as written (records H03, H04: 15 records, 18 revisions, 1 retired, 2 kept for one person, 1 erased and left out). Step three's end is not written: no sentence of the README or of `docs/portable-contract.md` says what the receiving root does with the file, and the contract's own sentence on a transfer knows two kinds and not this one ("A transfer is the host's change of who reaches the id, or a whole data root moved to another place while its daemon is stopped. In both, keys and revisions are unchanged").

1. The receiving root. Record F01, the command a person tries:

```
$ host workspace import --workspace alpha --operator op-h370 --from $F/alpha.mem
stderr: eidnara-host: workspace takes erase-record ..., or export --workspace <id> [--directory <dir>] --operator <id> --to <file>
exit: 2
```

The one documented way to bring memories into a data root is the put-back sentence under "Deleting one project's memory" (README line 1613): a seeding `put` for each memory, in a mode that the README calls "test support" that "is to be removed", behind a marker file. I followed it with the file as the record (`rig/putback.sh`, records F03 to F05). In its fullest form (F05: the two people's names asked of them, every revision sent in its order, the retired record retired) it took 19 statements for 15 records, and a host on root `b` is then served what a host on root `a` was (a Find for "alpha": 11 results as `op-host`, 12 as `alice`, 12 as `bob`, on both roots; the corrected memories at revisions 3 and 2 on both).

2. The keys. The section says: "The file holds each memory that it carries under its key with every revision". Nothing in the build brings a key to the other root: a seeding `put` prints a new `object_id`. I read each of the file's 15 keys on root `b` behind F05, as alice and as bob: 30 of 30 Reads answer `missing` (`keys-read-on-the-far-roots.txt`). A host that saved a key from a Find on root `a`, as the contract has it save keys, holds 15 keys that name nothing after the hand-over. With the plainer put-back (F03, one `put` a live text) the revisions are lost too: `zqAa08v3 the crane of alpha lifts eleven tons` is served at revision 1 where root `a` served revision 3.

3. The giving root. The section does not say how the root that gave the memory ends its copy, though "handing" a workspace to another root means that it is gone from the first. What I typed, by the sections around it (records E01 to E05):

```
$ host workspace delete-memory --workspace alpha --operator op-h370
stdout: {"joined":[],"state":"done"}                                   exit: 0
$ host workspace show --workspace alpha
stdout: {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-h370","at":"2026-12-30T20:26:17Z"}
$ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"second-life-1", ...}}}'
stderr: eidnara-host gateway: seeding rejected (invalid: admission_policy); nothing was written      exit: 1
$ host workspace restore --workspace alpha --operator op-h370
stdout: {"state":"open"}
$ host gateway --seed '{... the same statement ...}'
stdout: {"object_id":"mem_987d5b4bc3e96e7d3e6268b59eea3f7e","revision":1}      exit: 0
```

The delete answered `done` at its first run. The id stays archived behind it, and the next writer under that id is refused with a word that names no archive. The right order (delete, then restore; a restore first would serve the memory again) is in no document, and the restore's line then reads "the workspace is open again; the memory that it holds is served as before the archive" over a workspace that holds none. The file itself keeps every text: behind the delete, `alpha.mem` still holds 18 of 18 made-up words of the workspace, as the section says it will ("An erase or a delete does not reach this file"); the section does not say when to delete the file.

### At the head of ticket #2304's branch

Records R01 and R02 of `replay-2304.log`: `eidnara-host workspace import --workspace alpha-from-a --operator op-h370 --from $F/alpha.mem`, then the same with `--principal alice=alice --principal bob=robert`, answered `done`, and the 15 keys read as alice and as robert answer 22 `content`, 4 `changed` (the two corrected records, asked at revision 1) and 4 `missing` (the retired record twice, and each person's own record asked by the other): every key that should answer does. So points 1 and 2 are closed there by a run. Point 3 is not: the branch's README adds one sentence on the giving root ("The file is no way back under the data root that it came from") and none on how the hand-over ends there. The import of the largest file that the export writes (8,192 revisions, 2,585,496 bytes, record R06) took 53.2 seconds and printed nothing until its last line.

### What it means for O2.6

On the default branch a workspace's memory cannot be "transferred" by one workspace's own path: the path writes a file, and the way in is a test mode that changes every key. The neighbours were not touched by any step of it: the rows of the other workspaces of root `a` and of root `b` were equal before and behind each of H03, H04, F03, F04, F05 and E01 to E05, and the neighbour `beta`, which holds the same sentence as `alpha` under the same name, is still served it behind alpha's delete (`served-a-beta-after-delete.txt`).

### What I would change

1. With #2304: the section gets a last paragraph for the giving root: once the file is read in and checked on the other root, `delete-memory`, then `restore` to free the id, then delete the file and its copies; and until then the archive stays.
2. `delete-memory` on an archived workspace says in its line that the archive still stands and that `workspace restore` ends it; a seeding statement and a `kernel.commit` refused for an archive say `archived` and not `admission_policy` alone (seat h357 filed the refusal's word for a mistyped id).
3. Until #2304 lands, the section's sentence "the command that reads one into another data root is not in it yet" says what that means for a person today: the file is a record to keep, and a put-back by seeding statements gives new keys.
4. `docs/portable-contract.md` names the third kind of transfer; the candidate branch `eid/eid-1/2304-candidate-transfer` has such a sentence.

### What shows it

`~/research/outside/out/walk.log` (H03, H04, F01 to F05, E01 to E05), `out/keys-read-on-the-far-roots.txt`, `out/served-a-alpha-before.txt`, `out/served-b-names.txt`, `out/served-b-texts.txt`, `out/replay-2304.log` (R01, R02, R06), `rig/putback.sh`; the same under `outside/h370/` on the branch `eid-outside/eid-1/outside-h370-usability`.

### Limits

One host, 15 records; the lines of the default branch typed twice, the second time on fresh data roots (`replay.log`: the same words and statuses, and 135 of 135 Reads of the file's keys `missing` over the three put-backs and three readers); the lines against ticket #2304's head once. What a Pi session of the receiving root is given of a harness's project is the finding `OUTSIDE-use-a-harness-projects-rules-arrive-in-no-block` (0 of 681 bytes of block behind the put-back).

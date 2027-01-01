OUTSIDE explore: answer to the lead's question 1: on the branch of ticket #2669 the row T7 brings ten of ten memories to the renamed folder, each under a new key and with its label unchanged; the ten kept pairs answer `missing`

## What I need

Nothing. This is an outside seat's answer to the lead's first question of 06:59 UTC.

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027, 07:17 to 07:19 UTC. Build: `cargo build --locked -p daemon --bin eidnara-host` (debug profile, stripped) at `fa8c42963b`, the head of `eid/eid-1/2669-import-under-another-id` as my fetch of 07:03 UTC held it; sha256 `216bb1e7d35c...`. A fresh data root of that build's own (`$S/k2669`). For the Pi process the checkout stood at `fa8c42963b` with `bun install --frozen-lockfile` and `bun run build` run there, since the packages of that branch's base differ from the tip's in 51 files. The lines stand whole in `~/research/outside/records/runs.log` under the headings `Q1 ...`, and on my branch in `outside-h515-fields/runs.log`; the script is `q1.sh` there.

**The run, as T7 was.** Ten memories by the seeding statement under a mapped statement at `$S/p2669/alpha` (the names and texts of the row T7). Q1-T0, nothing moved: bound, Find `complete` with 10, 10 Reads `content` (4,062 bytes). Then `mv alpha alpha-renamed`, `mkdir -p alpha`, and:

```
$ host workspace archive --workspace ws-alpha --directory $S/p2669/alpha --operator op1
{"state":"archived","at":"2027-01-01T07:17:51Z"}
$ host workspace export --workspace ws-alpha --directory $S/p2669/alpha --operator op1 --to $S/alpha-2669.export
{"records":10,"revisions":10,"retired":0,"kept_for_one_person":0,"left_out":{...all 0...},"state":"written"}
  the file's first line: {"form":"eidnara-workspace-memory","version":1,"workspace":"project:f6a8b28063141dab..."}
$ host workspace import --workspace ws-alpha --directory $S/p2669/alpha-renamed --operator op1 --from $S/alpha-2669.export
{"records":10,"revisions":10,"carried_for_one_person":0,"left_behind":0,"state":"done"}
eidnara-host workspace: each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred; data root: $S/k2669
```

At the tip the same import ended "import stopped at line 2: this data root already holds that memory's id ...; 0 lines are stored" (row T7 of `OUTSIDE-explore-table-1`).

**The answer.**

| Reader at the new path | Finds | Keys | Labels |
| --- | --- | --- | --- |
| a mapped Bind (version 2, the same workspace id, principal and session), Find of "rule" | 10 of 10, `complete` | ten new keys, revision 1 | `"label":"inferred"`, `"provenance":{"scope":"workspace"}`, as before the rename |
| the same Bind, Read of the ten pairs that the Find gave | 10 `content`, the ten texts | the new keys | `{"source_kind":"user","lineage":"eidnara_memory","label":"inferred","scope":"workspace"}`, as before the rename |
| the same Bind, Read of the ten pairs kept before the rename | 0: 10 `missing` | the old keys | |
| a real Pi session (principal alice), `eidnara_memory` `get` by the ten old ids | 0: `"memories":[]`, 10 `missingObjectIds` | the old keys | |
| the same session, `get` by the ten new ids | 10 of 10 | the new keys | `"labeled":true` on each |
| the same session, `eidnara_search` for "alpha rule berth" | "Found 10 results", 10 distinct ids, all new, 0 old | the new keys | `source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)` |

The ten new keys are the ticket's rule and nothing else: for each old id I worked `mem_` and the first 32 digits of the SHA-256 of the tag `eidnara.import.key.v1`, the receiving term `project:e20a3961...` and the old id, each behind its length as eight big-endian bytes, with `sha256sum`, and 10 of 10 stand among the Find's results (heading `Q1-D`; first pair `mem_97094ca1319619a2bc72a6c33bcb03d2` to `mem_7290c3666b4cf13111013b3e62bd836d`).

**Beside the answer, from the same run.**
- The import sent again printed the same line, and `workspace show` still read 10: nothing stood twice.
- The ten stood twice in the data root until the old place was ended: `workspace show` at the old path read `{"memories":10,...,"state":"archived","operator":"op1",...}`. Behind `workspace delete-memory` there (`done`), the new path's Find and Reads were equal by `cmp` to those before it (4,062 bytes), and a mapped Bind at the old path, as another workspace id, principal and session, was given 0 (on the tip that Bind was given all ten, row T3). I did not run the `workspace restore` that the branch's README names as the last step, so the old path stayed archived.
- The road is a copy: behind the import 44 new rows held the new folder's digest (4N+4, in the same eight tables; the census read 48 with the 4 of the Pi session) and the old folder's 44 stood with 4 more of its archive (`Q1-F`).
- The road is six acts of the operator (an empty folder at the old path, archive, export, import, delete-memory, restore) and a file to remove. The branch's README says of it what the run shows: "an export and an import bring them to the new folder, for a search and not for the `<project-memory>` block", and "each memory gets a key of the workspace that receives it, the same at every run, and a key that a host saved for it ends there."

**For O2.1, against my prototype's row P2.** With #2669 a renamed project's ten texts reach the new folder by the documents' road, where the tip stored none. Its identity does not: the ten pairs that a host kept answer `missing`, and a task that resumes with a saved pair is told that its record is gone while the text stands under another key. The prototype's one act kept the ten pairs (`content`, equal by `cmp`), wrote 4 rows and left no second copy; it has the five faults that row 1097 lists, which this road does not have.

**Limits.** One run. Debug build. The ten memories were seeded, so each was `inferred` before and behind; a captured statement's label across this road was not run. Pi's view before the rename was not taken on this build. OpenCode was not run. No kill inside the import.

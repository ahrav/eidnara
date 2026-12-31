OUTSIDE use: the import asks for each person's old name; no line of the hand-over holds one, and a wrong name is answered word for word as no name (both streams and the exit status equal)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`), data roots of the seat's own, the README and `docs/portable-contract.md` alone. Records: W1 = `~/research/outside/h482/out/walk.log`.

### What the section asks for

"A memory kept for one person follows only where you name the new person for the old one with `--principal <old>=<new>`; the others are left behind and counted". So the operator at the receiving root needs, for each person, the name that the person had under the giving root.

### Where a person looks for it, and what stands there

The workspace `alpha` of root a keeps two memories for `ana` and one for `ben`, and `ana` wrote one that all read.

| The line or file of the hand-over | What it says of the people | Record |
| --- | --- | --- |
| `workspace show` on the giving root | `"kept_for_one_person":3` | W1-R001 |
| `workspace export` | `"kept_for_one_person":3` | W1-R004 |
| the file | `"own":"principal:a1530a7e69398f5c4c2727b807f34eb300245893a877a11d2f1f537a7e109003"` and the same string as `author` on three lines, `principal:8b9388fd...` on one | `files/a-alpha.mem` |
| `workspace import` with no `--principal` | `"carried_for_one_person":0,"left_behind":3` and "left behind are records kept for a person whom no --principal named" | W1-R010 |

0 of the 4 names a person, and none says how many people the 3 records belong to (two). The README says of the file's string: "a memory that is kept for one person, or that was written under a person's name, carries a digest of that name, by which someone who guesses the name can confirm it." Neither the README nor `docs/portable-contract.md` says how. `printf ana | sha256sum` gives `24d4b96f...`, not the file's string. The rule stands in a third document, `docs/host-wire-protocol.md` (the paragraph "The daemon keeps a record for one principal alone under a scope of two terms"): the SHA-256 of the 20 bytes `eidnara.principal.v1`, the name's length as eight big-endian bytes, and the name. By that rule `{ printf 'eidnara.principal.v1'; printf '\0\0\0\0\0\0\0\3'; printf 'ana'; } | sha256sum` printed `a1530a7e69398f5c4c2727b807f34eb300245893a877a11d2f1f537a7e109003`, the file's string. No command of the product prints it for a name.

### What a guess is told

The person's other way to confirm a name is the import itself. A wrong name (`Ana` for `ana`):

```
$ eidnara-host workspace import --workspace alpha --operator op-h482 --from $S/carry-d/alpha.mem --principal Ana=anna
stdout: {"records":11,"revisions":12,"carried_for_one_person":0,"left_behind":3,"state":"done"}
stderr: eidnara-host workspace: each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred; data root: $S/d
eidnara-host workspace: left behind are records kept for a person whom no --principal named; data root: $S/d
exit: 0
```

(W1-R012). Both streams and the exit status are the same bytes as those of the import with no `--principal` at all (W1-R010; `cmp` of the two records' three parts: equal). The line does not say that `Ana` is nobody of the file, though the file's strings let the import tell. With the right name the count moves (`"carried_for_one_person":2,"left_behind":1`, W1-R014), so a person confirms a name by an import that writes, and each such import is one that decides for good what it stores (the findings `OUTSIDE-use-a-hand-over-gets-one-try-under-a-data-root` and `OUTSIDE-use-the-sections-import-line-drops-who-wrote-each-memory`).

Two smaller things on the same lines:

- An import that names one person alone (`--principal ben=benny`, W1-R016) behind one that named another (`ana=anna`, W1-R014) is taken, exit 0, and answers `"records":12,...,"carried_for_one_person":1,"left_behind":2` while the workspace by then holds all 14 records and all 3 kept for one person: on root m, which no line had been typed under, the same two imports were followed at once by `workspace show`, which printed `{"memories":13,"kept_for_one_person":3,"state":"open"}` (`walk3.log`, R010 to R012). So the answer's `left_behind` counts what this line did not name, not what is missing under the data root, and a person who lays it beside the export's line reads two records as lost that stand. The section's sentence "A later import names each person that an earlier one named, by the same new name" reads as a rule that this line would break; the line is not refused.
- The seat h370 filed on 30 December that the file carries a digest and no name (`OUTSIDE-use-a-persons-memories-carry-a-digest-and-no-name`), before the import stood on the default branch; this finding is what the import's option makes of it.

### Where in the code it stands

`crates/portable-gateway/src/import.rs`, `send`: `people.insert(principal_term(old), new)` and the filter over `row.own`; a term of `people` that no line of the file holds is not looked for. `crates/portable-gateway/src/identity.rs`, `principal_term`.

### What I would change

1. The import says, ahead of its first write, which `--principal` named nobody of the file (by its place on the line, since the name may not go into a log), and stores nothing then: a wrong name is a slip, and the first import decides for good.
2. The export's line, or the import's, says how many people the records kept for one person belong to, and the README's sentence on the digest points to the rule or gives the one line that computes it.
3. The import's `left_behind` says what the name says, or the answer says what the workspace holds behind the run.

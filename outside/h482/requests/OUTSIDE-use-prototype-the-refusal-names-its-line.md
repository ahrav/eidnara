OUTSIDE use: prototype: an import refused over one unlike memory names the file's line ("import refused at line 6", where the tip names none)

## What I need

Nothing. This is an outside seat's finding for the lead: a prototype for the finding `OUTSIDE-use-a-refused-import-names-no-memory`, with a README prototype for four findings beside it. It stands on a branch of the seat's own, opens no pull request and changes nothing of a ticket.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`. Branch `eid-outside/eid-1/outside-h482-usability`, cut from the default branch at ef6c644f22; its first two commits and its fourth are the prototype, and the seat's records stand in the others:

- `5f6e8f4c4a` "Prototype: an import refused over one unlike memory names the file's line": 14 lines added and 8 removed in `crates/portable-gateway/src/import.rs`, 43 added and 20 removed in `crates/daemon/tests/workspace_lifecycle/import.rs`.
- `9ed678e2d2` "docs(readme): what the first import under a data root decides (prototype of seat h482)": 14 lines added and 4 removed in `README.md`, in the section "Handing one workspace's memory to another data root".
- `78d07f8325` "docs(readme): an ending of the hand-over that keeps the way back (prototype of seat h482)": 4 lines added and 1 removed in the same section, behind the records' first commit.

### The code

`compared` already walks the file's lines with each line's number. It now returns the number with the reason, and the operator's line is written by a second form of `because`:

```
before: eidnara-host workspace: import refused: the workspace holds a memory of the file with another text; nothing was written
after:  eidnara-host workspace: import refused at line 6: the workspace holds a memory of the file with another text; nothing was written
```

The same for "the workspace keeps a memory of the file for another person" and "... with another history", which leave `compared` the same way. A line's number is no text of a memory, so the rule that no line of the command holds a value stands. Not changed: the refusal "a memory of the file has a longer key or lineage than this build stores", which names no line either; no run of mine reached it, and I left it as a line for whoever takes this up.

### The run on this host

`rig/both.sh`, on two data roots that no line had been typed under, each time: four memories handed over; the fourth corrected on both roots in other words; one new memory on the giving root; the second file read in.

| Build | Roots | The second file's import (standard output empty, exit 1) | Record |
| --- | --- | --- | --- |
| the default branch's tip, as installed (`sha256: dc1dfb51...`) | n to o | `import refused: the workspace holds a memory of the file with another text; nothing was written` | `both-tip.log` R007 |
| the prototype (`eidnara-host --version`: `sha256: 2117d4dac3eda1ace3021fb7202236c1a90fcd3b36625d3bda08f335596852d0`), started with `eidnara-host start --payload-dir` | p to q | `import refused at line 6: the workspace holds a memory of the file with another text; nothing was written` | `both-prototype.log` R007 |

The number is held to the file and not to the program: `grep -n` of the correction's id (`mem_4a2eefcd74a3624e59fa628919d9e43c`, equal on both roots) in the second file gives line 6 of 8 in both runs. `workspace show` of the receiving root reads 4 memories behind the refusal in both runs, so nothing was written.

### The test

`a_file_that_is_not_whole_is_refused_with_nothing_written` held thirteen refusals of this kind to the reason alone. They now carry the line: 4, 4, 4, 20, 7, 19, 18, 4, 4, 19, 5 for the eleven cases of another history or text, and 9 for the two of another person. The numbers are worked by hand from the layout that the export's own test (`an_export_holds_every_record_with_its_keys_and_revisions`) states for the scene: the head is line 1, the seven memories of the workspace 2 to 8, hers 9 to 12, his 13 to 16, the correction 17, the retired one 18, and what a case adds follows from 19.

What the test rejects, by a run: a refusal that names the first line of every file. With `because_at` made to print 2, the test failed at its first such case, "another second id": left "import refused at line 2: ... another history", right "at line 4". It also rejects a refusal with no line (the old words) and one that names the line of the memory that a refused line follows (the cases at 19 and 20 name the added line, not line 5 or 18).

One thing for whoever takes it up: the campaign's open branch `eid/eid-1/2304-anew-probe-tests` (head 858da75494, a ticket in work, which I did not touch) adds a case to the same test and a clause to its comment, so a merge of the two conflicts in `crates/daemon/tests/workspace_lifecycle/import.rs` (`git merge-tree`); its new case is one of the form's and takes no line number.

Checks run on this host at the prototype's head: `cargo test --locked -p daemon --test workspace_lifecycle -- import::` (18 passed, 0 failed, 60.6 s), `cargo clippy --locked -p portable-gateway -p daemon --all-targets --all-features -- -D warnings` (clean), `cargo fmt --all -- --check`, `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`, `bun scripts/check-doc-anchors.ts HEAD^1` (no citation fails), `bun test scripts/readme-search-claim.test.ts` (13 pass). Not run: the workspace's whole test set, the other lanes of `.github/workflows/ci.yml`.

### The README prototype

Five additions to the section, each held to a run on the release build of ef6c644f22 (the records named in the findings):

1. Behind "Each memory keeps its key and its revisions.": "A key is taken once under a data root and stays taken behind an erase and a delete, so the first import under a data root decides, and no later one mends it. Read the id there first with `eidnara-host workspace show`: an id that holds memory takes the file's memories beside its own, and the line does not say so. Name each person in that first import." (`OUTSIDE-use-a-hand-over-gets-one-try-under-a-data-root`)
2. On the author: "one that a first import stored without its author stays so, also behind a later import that names the person." (`OUTSIDE-use-the-sections-import-line-drops-who-wrote-each-memory`)
3. On the stop: "It stops as well at a memory whose key another workspace of this data root holds or held, as one of the same id that wrote under the same name: the lines ahead of that one are stored and served, a search reads `complete` over them, and the same command stops there again. Where the workspace holds a memory of the file with another text, as one that both data roots corrected since an earlier file, the import stores nothing and names the file's line: go on as for a memory that the daemon refused." (`OUTSIDE-use-a-root-that-holds-the-same-id-and-names`, `OUTSIDE-use-a-refused-import-names-no-memory`; the last clause needs the code commit)
4. At the end of that paragraph: "For the same reason a file is not read in under the data root that wrote it, under another id or at another path, and not a second time under a data root where what it stored was deleted or erased."
5. Behind the section's last sentence (`78d07f8325`): "The delete closes the way back, as above. Where the memory may come back, leave the workspace archived here in the delete's place: behind a `workspace restore` a file that the other data root writes later is read in here under the same id, and stores what is new in it." (`walk4.log`, R028 to R033: root d, which gave and kept its memory, took root i's later file under the same id and served root i's correction)

These sentences say what the build does. They do not give a person a second try, name the people of a file, or stop the import ahead of its first line; those are the changes that the findings ask for.

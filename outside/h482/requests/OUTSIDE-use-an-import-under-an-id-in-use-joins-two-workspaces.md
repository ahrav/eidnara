OUTSIDE use: an import under an id that holds another workspace's memory joins the two and answers `done` with no word of what stood there (4 memories became 7; the way apart is one erase a record)

## What I need

Nothing. This is an outside seat's finding for the lead. It is the one case of the seat's runs in which a neighbour was touched, and it takes one slip of the operator's hand, as the seat h357's cases of 30 December did for the other lines of a workspace.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred ... without touching another workspace"). Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`), data roots of the seat's own, memories by the README's seeding statement, the README and `docs/portable-contract.md` alone. Records: W2 = `walk2.log`, W1 = `walk.log`, RP = `replay-r1.log` under `~/research/outside/h482/out/`.

### What I typed and saw

The file of the giving root's workspace `Alpha` (3 records) was read in on root h under `gamma`, the id of a neighbour that holds 4 memories of its own:

```
$ eidnara-host workspace import --workspace gamma --operator op-h482 --from $S/carry2-h/Alpha.mem
stdout: {"records":3,"revisions":3,"carried_for_one_person":0,"left_behind":0,"state":"done"}
stderr: eidnara-host workspace: each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred; data root: $S/h
exit: 0
```

(W2-R029; the second pass on root k: RP-R025, the same bytes.) `workspace show --workspace gamma` then printed `{"memories":7,"kept_for_one_person":0,"state":"open"}` (W2-R030, RP-R026), and a gateway bound to `gamma` found the three foreign sentences beside its own four (`h-gamma-before.txt` against `h-gamma-after.txt`: 4 results, then 7). The answer is the same as for an import into an id that held nothing: neither stream says that the id held memory, or how much.

The same joint without a slip, by the README's own example: on two data roots where the README's seeding statement had been typed as printed (`"workspace":"ws-1"`, `"name":"first"`), the file of the first root's `ws-1` (2 records) read in under `ws-1` on the second answered `{"records":2,"revisions":2,...,"state":"done"}` and the second root's own `ws-1` then showed 2 memories (W1-R036, R037). The line counts 2 records; one of them stood there before.

### The way apart, and what it costs

No line takes an import back. What a person has is the file, which lists the keys: one `workspace erase-record --workspace gamma --key <key>` for each record of the file (3 lines here, one of them `pending` first on root k; up to 8,192 for a file at its bound). Behind them `gamma` showed 4 memories again and its gateway's answers were the bytes of before the slip (W2-R031 to R034, `h-gamma-apart.txt` equal to `h-gamma-before.txt`; RP-R027 to R030). Its rows are not as before: 36 rows before, 42 behind (`looks-w2h.log`, N02 to N04).

Then the file was read in under the id that was meant, `Alpha`: `import stopped at line 2: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored` (W2-R035, RP-R031). The slip has used the data root's one try for this file (the finding `OUTSIDE-use-a-hand-over-gets-one-try-under-a-data-root`).

### What the documents say

The section gives the import's line with `--workspace <id>` and does not say whose id, or that the id should be read first; it asks for `workspace show` ahead of the archive and the export alone. The contract's Deployment section says "The operator names the workspace or the existing project that takes the memory under the receiving data root, and it can have another id". Neither says that an id which holds memory takes the file beside its own, nor what the line prints then. For a folder below a project's root the import does refuse and says why: "... and the import would mix all memory of $S/q-w2h/proj with the file's; give that folder if you mean it" (`walk4.log`, R023). For an id it has no such word.

### Where in the code it stands

`crates/portable-gateway/src/import.rs`, `send_on`: `page_of(route)` reads what the workspace holds, `compared` passes over a held record that the file does not name, and `Imported` counts the file's lines alone.

### What I would change

1. The smallest: the import's answer says what the id held ahead of this run that is no record of the file (a member such as `stood_here`, 0 for an id that held nothing), and one line on standard error where it is not 0.
2. Better for a person, as the directory's case already does: where the id holds memory that the file does not name, the import stores nothing and says so, unless the line states that a joint is meant.
3. In the README's section: "read the id first" for the far side too (the seat's README prototype has the sentence).

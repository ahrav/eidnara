OUTSIDE use: a person's memories in the hand-over's file: the file gives a digest, and no document leads from it to the name

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at e39478d2bd6974257ac84d897780a223775d3544 by the README's Install block (`sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`), two data roots of the seat's own, memories by the README's seeding statement, and a small host of the contract of my own (`rig/ask.ts`: one gateway, one Bind of versions 1 and 2, one Find with a Read of every result). The replay of the far side ran on a build of the head of the open branch `eid/eid-1/2304-workspace-import` (960b51ea0); I read no page of a pull request.

### The workspace and the file

The workspace `alpha` of root `a` held 14 live memories, 2 of them kept for one person (`a10` for alice, `a12` for bob) and 1 written under alice's name for the whole workspace (`a11`). A Find for "alpha" answered 11 results to a host that binds as `op-host`, 12 to `alice` and 12 to `bob` (`served-a-alpha-before.txt`). The export's file holds the three lines with these members and no name:

```
"summary":"zqAa10 alice of alpha wants her logs in metric", ... "own":"principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5","author":"principal:87e9eb5e..."
"summary":"zqAa11 alice wrote that alpha ships on fridays", ... "author":"principal:87e9eb5e..."
"summary":"zqAa12 bob of alpha wants tabs", ... "own":"principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b","author":"principal:7ad01cc4..."
```

The README says of them: "a memory that is kept for one person, or that was written under a person's name, carries a digest of that name, by which someone who guesses the name can confirm it." It does not say how. `grep -c 'eidnara.principal.v1'` reads 0 for the README and 0 for `docs/portable-contract.md`; the recipe stands in `docs/host-wire-protocol.md`, Section 7.2 alone, and a plain `echo -n alice | sha256sum` gives `2bd806c9...`, another value. With the wire document's recipe a guess is confirmed in one line, which I ran:

```
$ printf 'eidnara.principal.v1\0\0\0\0\0\0\0\005alice' | sha256sum
87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5  -
```

### On the default branch: three ways to follow the put-back sentence, and what each one serves

The build has no command that reads the file (record F01: `workspace import` answers the usage). The one sentence of the README that brings memories into a data root is the put-back: "send each memory's text in a seeding `put` under a new `name`, with the `author` and the `own` that it had". With the file as the record, I wrote that as a loop over the file's lines (`rig/putback.sh`) three ways, each to an id of root `b` that held nothing:

| record | what the person does with `author` and `own` | statements, exit 0 | `show` on `b` | Find "alpha" as op-host / alice / bob |
|---|---|---|---|---|
| root `a`, before | | | `14 / 2` | 11 / 12 / 12 |
| F03 | leaves them out, since the file names nobody | 14 of 14 | `14 / 0` | 13 / 13 / 13 |
| F04 | copies the file's two terms as the `author`, with `own` | 14 of 14 | `14 / 2` | 11 / 11 / 11 |
| F05 | asks alice and bob for their names; every revision in its order | 19 of 19 | `14 / 2` | 11 / 12 / 12 |

- F03: what alice kept for herself and what bob kept for himself is served to everybody: `zqAa10 alice of alpha wants her logs in metric` and `zqAa12 bob of alpha wants tabs` come back to `op-host`, to `alice` and to `bob` with `"scope":"workspace"`, and `a11` has lost its `author`. 2 of 2 memories kept for one person became the workspace's; no line of the 14 answers says so.
- F04: every statement is accepted, and `workspace show` reads `14 / 2`, the figures of root `a`. But alice is served 11: her memory is kept for a person whose name is the 74 bytes `principal:87e9eb5e...`, and only a Bind with that string as its `principal` finds it (12 results, `"author":"principal:87e9eb5e...","applies_to":"principal:87e9eb5e..."`). The look that the README advises reads right while 2 of 2 personal memories are served to nobody.
- F05: the served answers equal root `a`'s only where the person learned the two names outside the file and the documents, and sent 19 statements for 15 records.

### At the head of ticket #2304's branch

The import there takes `--principal <old>=<new>`, and `<old>` is the name, not the file's term. Records R01 and R02 of `replay-2304.log`:

```
$ host workspace import --workspace alpha-from-a --operator op-h370 --from $F/alpha.mem
stdout: {"records":13,"revisions":16,"carried_for_one_person":0,"left_behind":2,"state":"done"}
stderr: ... 1 of them without their author, since no `--principal` names that person
eidnara-host workspace: left behind are records kept for a person whom no --principal named

$ host workspace import --workspace alpha-from-a --operator op-h370 --from $F/alpha.mem --principal alice=alice --principal bob=robert
stdout: {"records":15,"revisions":18,"carried_for_one_person":2,"left_behind":0,"state":"done"}
```

That is the safe default (nothing personal is served to others), and the second run carried both. Three things stay with the person. The lines count records and name no term and no count of people, so the person learns from neither run that two names are wanted, nor which. A wrong guess of a name is not told apart from no guess. And the first run is not undone by the second for `a11`: behind R02 a Find for "fridays" as `op-host` answers `zqAa11 alice wrote that alpha ships on fridays` with `"scope":"workspace"` and no `author` (1 of 1), where root `a` served `"author":"alice"`. The first run's line invites the second ("since no `--principal` names that person"), and the second cannot give the author back, since "the same command sent again stores nothing twice".

### What it means for O2.6 (and O2.5)

A transfer that the documents of the default branch allow turns a person's own memories into the workspace's (F03) or into nobody's (F04), each with every answer reading success. The neighbours were untouched in all three (rows of the three other workspaces of root `b` equal before and behind each act).

### Where it stands in the code

- `crates/portable-gateway/src/memory_file.rs`, `Revision::own` and `Revision::author`: "The term of the one person that the record is kept for"; `docs/host-wire-protocol.md` Section 7.2 for the term's recipe.
- `crates/portable-gateway/src/seed.rs`: a seeding statement's `author` is taken as a name, so a term given there is hashed once more.
- README, lines 1625 to 1641 (the section; the sentence on the digest is at line 1635) and the put-back sentence under "Deleting one project's memory".

### What I would change

1. The export's line, and the file (finding `OUTSIDE-use-the-file-names-no-workspace`), list the people: each distinct term with how many records it keeps and how many it wrote. The operator then knows how many names to ask for before the file leaves.
2. The README's sentence gives the check, or a command does: `eidnara-host workspace person-term <name>` printing the term, so that "someone who guesses the name can confirm it" is one line a person can type.
3. On the default branch, the put-back sentence says that a file names no person and that a `put` without `author` and `own` makes a personal memory everybody's; and the seeding mode refuses an `author` of the form `principal:` and 64 hexadecimal digits, which today is accepted 14 of 14 times and stores a memory for nobody.
4. For the import in work: its lines name the terms that no `--principal` named, with a count each; and a run that names a person gives a record carried earlier "without its author" that author back, or the first run stops and asks, unless the person says `--without-people`.

### What shows it

`~/research/outside/out/walk.log` (F01 to F05), `out/served-a-alpha-before.txt`, `out/served-b-texts.txt`, `out/served-b-terms.txt`, `out/served-b-names.txt`, `out/replay-2304.log` (R01, R02), `out/served-d-import.txt`, `out/served-d-import-named.txt`, `rig/putback.sh`, `rig/ask.ts`; the same under `outside/h370/` on the branch `eid-outside/eid-1/outside-h370-usability`.

### Limits

One host, 15 records, two people; the three put-backs ran twice, the second time on fresh data roots (`replay.log`: 14, 14 and 19 statements, `14 / 0`, `14 / 2`, `14 / 2`, and 13/13/13, 11/11/11, 11/12/12 results again); the lines against ticket #2304's head ran once. The put-back loop is my reading of one README sentence; another person can write it otherwise. The import is a ticket in work, read at its head of 18:42 UTC.

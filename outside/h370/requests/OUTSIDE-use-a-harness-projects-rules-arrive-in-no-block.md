OUTSIDE use: a harness project's rules, handed over, are given to no session; stated again each stands twice, and a mark on one leaves its twin live

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: the default branch at e39478d2bd6974257ac84d897780a223775d3544, built and installed by the README's Install block (five tarballs, `npm install`, `pi install`, `eidnara setup --harness pi`), Pi 1.12.0 over the scripted model of the seats h339 and h342 (it makes a rule of each typed sentence that begins "We always"). Two data roots, each started by a Pi session: `e`, the machine that gives, with the projects `$W/alpha` and `$W/beta`; `f`, the machine that receives, with a neighbour `$W2/delta` and the project's new place `$W2/alpha`. The documents: the README's section "Handing one workspace's memory to another data root" and its put-back sentence. The command that reads a file is ticket #2304 in work; what its branch says of this case is quoted at the end, and I ran no session against it.

### The project before

In one Pi session at `$W/alpha` a person typed seven sentences: four rules, a fifth that corrected the second of them ("deploy from the main branch", then "from the release branch"), and two sentences that are no rule. One rule was then marked stale with `/eidnara-memory-mark mark_stale`. `workspace show` read 4 memories. A new session there was given a `<project-memory>` block of 681 bytes with 3 rules (`probe-e-alpha-0`). The neighbour `$W/beta`: 4 rules, a block of 753 bytes.

### The hand-over, as the documents give it (records G01 to G06 of `harness-walk.log`)

```
$ host workspace archive --workspace alpha --directory $W/alpha --operator op-h370
$ host workspace export --workspace alpha --directory $W/alpha --operator op-h370 --to $C/w-alpha.mem
stdout: {"records":3,"revisions":4,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":1,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
```

The file holds the 3 rules in 4 revisions, each as capture wrote it (`"lineage":"memory_capture","source_kind":"assistant","category":"PROJECT_RULES"`, the summary "User stated: ...", and a rationale with the session's id, the message's id, the model's name and the quotation). It holds 0 of the 2 typed sentences that are no rule, as the section says. The rule that the person marked stale is left out and counted, as the section says; no option carries it, so the record that this rule was dropped does not travel.

On root `f` the project stands at another path. The build has no reading command, so I followed the put-back sentence with the file as the record: each line's members as the file has them, the directory of the new place, `existing_project: true`, the correction as a `correct` (record G04, 4 statements, 4 answers with exit 0). Then:

| moment on root `f`, project `$W2/alpha` | `workspace show` | the next Pi session's block | `/eidnara-memory-mark list` |
|---|---|---|---|
| before | 0 | 0 bytes | |
| behind the put-back (G04) | 3 | 0 bytes (681 on root `e`) | 3, each "not in block: User stated: ..." |
| behind stating the 3 rules again, one typed sentence each | 6 | 681 bytes, 3 rules | 6: 3 "block", 3 "not in block" |
| behind a correction of one rule ("from the hotfix branch") | 5 | 680 bytes, 3 rules | the scripted model named both copies of the old rule, and both were replaced |
| behind `mark_stale` on the stated copy of another rule | 5 | 585 bytes, 2 rules | "stale, not in block: ... zq1a04" and "not in block: ... zq1a04" |

1. 0 of 3 rules reach the next session unasked (0 of 681 bytes). `show` reads 3, the figure a person expects, and the list says "not in block" of each without a reason or a way in: its legend explains "block" and how to take a rule out of it, not how one comes into it. Seat h342 measured the same for a put-back from a person's own notes (0 bytes for 8 rules) and found "no value of the statement's members that puts a rule into the block"; the file's own lineage, source kind, category and rationale do not change that.
2. The way that is left is to type each rule again. The project then holds every rule twice: `show` reads 6 for 3 rules, and the list shows each sentence in two entries with two ids.
3. A mark on one copy leaves the other in force. The person marks the stated copy of "We always tag a release on a friday" stale ("it no longer holds"). The block drops it. A Find for "friday" by a host that maps the project (`rig/ask.ts`, version 2) then answers two results (`far-find-friday-after-a-stale-mark.txt`):

```
found [outdated] mem_f1dfc9bf1ebc8ba9e15e22a9fcd58103 r1: content PROJECT_RULES | User stated: We always tag a release on a friday zq1a04. | ... "label":"outdated"
found [inferred] mem_79f656aa3b0cf281deb3d491ba88343d r1: content PROJECT_RULES | User stated: We always tag a release on a friday zq1a04. | ... "label":"inferred"
```

The handed-over twin still reads as a rule of the user's that nobody withdrew. A harness with tool access alone, which the README has ask Find before it acts, gets the withdrawn rule back as a live claim. To withdraw a rule the person has to mark, erase or correct it twice, and only the list tells that there are two.

### The neighbours

Not touched. Root `e`: the rows of `$W/beta` were equal before and behind each of G01 to G06, its next session's block was the same 753 bytes at three probes (SHA-256 `4ed5100fa2babe6b`: before, behind the export, behind the delete and the restore), and a rule typed in its open session behind the hand-over was stored (4 to 5). Root `f`: the rows of `$W2/delta` were equal before and behind the put-back, and its block the same 658 bytes. On root `e` the delete answered `done` at its first run and the project's next session had 0 bytes of block.

### What the open branch of ticket #2304 says of this (read with git, not run with a session)

Its README: "A memory stands in the new place as a seeded statement does: a read labels it as inferred, also where it was approved before. A search finds it. It stands in no session's `<project-memory>` block, also where it stood there before; state a rule again in a session to have it there." Its import's line says the same at each run (record R01 of `replay-2304.log`). So points 1 to 3 are what the hand-over of a harness's project will be once the import lands, unless the restated rule and the imported one are made one.

### What it means for O2.6

For a project that a harness works in, "transferred" carries the texts and not their standing: what was the person's rule on one root is a search result of no standing on the other, and the documented repair makes two memories of each rule.

### Where it stands in the code

- The block's line for a rule needs capture's own record beside the memory (the statement that `record_statement` in `crates/daemon/src/memory_capture.rs` stores under `stm_...`, read by `approving_statement`); a seeding `put` and the import write the memory's row alone.
- `docs/host-wire-protocol.md`, Section 7.23: the export's rows are "decision rows of the domain `memory`"; the statements' domain is not among them.

### What I would change

1. Decide whether a hand-over carries a rule's standing. If it should: the export carries, for each captured rule, the fact that the user stated it (the statement record, without the session's text), and the import writes it, so that the rule stands in the block of the new place as it did. If it should not: say so in the section's first paragraph, not in its last, since for a harness's project it is the main thing a person loses.
2. Whichever is chosen, a rule that is stated again where an imported copy of the same sentence stands should take that copy's place (capture already compares a new statement with the existing memories; an imported row of lineage `memory_capture` with an equal quotation could be replaced, as a correction replaces its predecessor), so that no rule stands twice and a mark reaches the one that is there.
3. `/eidnara-memory-mark list` says of an imported or seeded row why it is not in the block and what brings it there, as it does today for a memory "written with the memory tool".
4. An option of the export to carry the marked ones (stale, disputed) with their mark, for a person who wants the history to travel.

### What shows it

`~/research/outside/out/harness-walk.log` (G01 to G06), `out/harness-probes.txt` and the block of each probe (`out/probe-*.block.txt`), `out/far-list-after-put-back.txt`, `out/far-list-after-stating-again.txt`, `out/far-list-after-a-correction.txt`, `out/far-list-after-a-stale-mark.txt`, `out/far-find-friday-after-a-stale-mark.txt`, `out/stage.jsonl` (every operation of the sessions with its answer), `files/w-alpha.mem`; the same under `outside/h370/` on the branch `eid-outside/eid-1/outside-h370-usability`.

### Limits

One host, one run, one project of 3 live rules, Pi alone (no OpenCode), a scripted model that follows the capture instructions to the letter (a real model may or may not name both copies in a correction), no principal, search not set up, source capture and memory review off. The put-back is my reading of one README sentence. I ran no session against the import of ticket #2304.

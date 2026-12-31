OUTSIDE use: said again in each project, one preference becomes copies that a correction or a mark leaves in disagreement, and nothing names the other copies

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h438 (use, usability; statement O2.5), host x86_64, build of the default branch's tip `92e7843059`, Pi 1.10.0, scripted model, direct host fixture; the world of the finding `OUTSIDE-use-preference-stops-at-the-project` (one data root, repositories `a`, `b`, `c`, the named person `mirel` in all three). The record is `outside-h438/walk-pi-run3.md` on the seat's branch, sections 4, 7 and 8.

**What I did.** The one means that brings a preference of hers into the block of another project is to type it there again: mirel typed `Always answer me in short sentences zq01.` and `Address me as Doctor Varn in every answer zq02.` in `b` and in `c` as well (4 typed lines for 2 sentences, each read by a model once more; all eight in three projects would be 24). Beside each of them the reading model was shown the stored memories of that project alone (`b`: 1 stored memory, the mark zr02; `c`: 0), so each was stored as a new memory with an id of its own. Then, in `b`, she corrected the first and marked the second:

```
mirel in b types: Answer me in long paragraphs now, and no longer in short sentences, zq11.
  notice: Memory replaced this rule with what you said:
          mem_eb0ab16ba7d8d4e5c7703aa4d1e89e8d
mirel in b types: /eidnara-memory-mark mark_stale mem_8c2b336dc3e4a230b204e8ce573de55a --yes
  ## Eidnara Memory: Applied
  mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. [...]
  Disposition active -> stale, by mark_stale on mem_8c2b336dc3e4a230b204e8ce573de55a
```

**What I saw**, in a new session of each project behind that (block lines of the first request, word for word):

| project | zq01 / zq11 in her block | zq02 in her block |
|---|---|---|
| b | `(for this user alone) User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.` | gone |
| a | `(for this user alone) User stated: Always answer me in short sentences zq01.` | `(for this user alone) User stated: Address me as Doctor Varn in every answer zq02.` |
| c | `(for this user alone) User stated: Always answer me in short sentences zq01.` | `(for this user alone) User stated: Address me as Doctor Varn in every answer zq02.` |

So behind one correction and one mark, 4 of 6 cells still give her the old rule: her agent answers in long paragraphs in `b` and in short sentences in `a` and `c`, and calls her Doctor Varn in two of three projects, each line marked `(for this user alone)`. The correction's notice names one id and the mark's answer says "it no longer holds"; neither says that it holds for this project, and neither can name the two other copies. The tool mode, launched with her name on project `a` behind the correction, still answers a Find for `zq01` with one result whose provenance reads `{"applies_to":"mirel","author":"mirel","scope":"principal"}`: the same person, the same statement, the opposite value of the one that the launch on `b` finds (`zq11`).

**The steps to put it right by the documents.** `eidnara projects` (1 command) prints paths and counts, no name and no words: `.../a  directory: here  memories stored: 8  waiting: 1 (Pi)`; its `--json` form has `digest`, `path`, `directory`, `memories`, `waiting`. The count of `b` (8) holds tovik's own memories as well, so it does not tell her how many are hers. The walk then made the repair in `a` and in `c` (section 8g of `outside-h438/walk-pi-proto-run3.md`; this paragraph was corrected at 14:50 UTC, where it first gave a count of 10 that I had worked out and not walked): in each a session opened, `/eidnara-memory-mark list short sentences`, the correction typed again and read by a model once more, `/eidnara-memory-mark list Doctor Varn`, the mark with the id that this project gives the rule, and its confirmation. That is 13 acts for one changed preference and one withdrawn one in the two other projects (1 shell command, 2 sessions opened, 8 typed lines, 2 confirmations), behind which the three blocks agree; a project that she forgets keeps the old rule with no sign.

**Against the statement.** "Whom it applies to" has two answers for one person on one data root: each copy applies to mirel in one directory. No preference became another person's by this road (tovik's and the unnamed session's block, list and search in `b` hold none of zq01, zq02, zq11: sections 5d, 5e, 8d).

**What I would change.**

1. In the notice of a replaced rule and in the answer of `mark_stale`, where the session names a person: the words "in this project" ("it no longer holds in this project"), since the person's own name suggests a wider reach.
2. A lookup that is one act: `eidnara projects` could say, where it is asked with a name, how many memories each project keeps under that name (the store keys a person's rows by project and name, `reader_key` in `crates/daemon/src/kernel_routes/project.rs`), so that the ten acts begin with a list of where to go.
3. The shelf of the name alone that the first finding names would make one correction enough.

Limits: a scripted extractor that names the corrected memory under `replaces` where the project's stored memories hold it; three runs of the walk with the same cells; the direct host fixture.

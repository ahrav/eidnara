OUTSIDE use: a `correct` that changes no word takes a person's stale mark off through the tool mode, where Pi's and OpenCode's memory tool write nothing and say `unchanged`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1), build of the default branch at `c3e239dc3e`, installed by the README's Install block, daemon started with `eidnara daemon start`, x86_64 Linux, 1 January 2027, cells run 06:13 to 06:15 UTC. Records: `mk01-marks.txt`, `mk02-marks-in-pi.txt`, `mk03-equal-words.txt`, `logs/15-equal-words-test-at-the-tip.log` (under `outside/h507/` on the branch `eid-outside/eid-1/outside-h507-usability`). The failing test is commit `4f364bff70` on that branch.

**What a person meets.** One project, one daemon. Two notes stand in its memory, one that a harness with tool access alone wrote with `memory_write`, one that Pi's memory tool wrote. The person marks both stale in Pi (`/eidnara-memory-mark mark_stale <id>`): "mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. ..." Pi's list then reads `stale, not in block` for both, and the tool mode serves both with `"label":"outdated"`. Then an agent saves each note again with the words it has, as an agent does that is asked to "update the memory":

```
Pi's memory tool, revise, the note's own words      -> {"action":"revise","outcome":"unchanged","objectId":"mem_edf7...","note":"mem_edf7... already reads as this call asks; nothing was written."}      (both notes)
tool-only harness, memory_write correct, the same   -> {"key":"mem_a033...","outcome":"written","request_id":"call-2","revision":2}     (again under its write_id: the same; the other note: written, revision 2)
tool-only harness, Find behind it                   -> both results "label":"inferred", revision 2          (before: both "label":"outdated", revision 1)
Pi's list behind it                                 -> "- mem_8781...  not in block (written with the memory tool; a search finds it): The quay bell is rung at noon."  and the same line for the other; neither says "stale"
```

Count 2 before and behind. So the mark that the person made is gone, no word of either note has changed, and nothing told the person. By the mark's own words the notes had left "the block and the ranked search"; behind the correct no surface calls them stale (the ranked search is not set up on this installation and was not run). Through Pi's agent the same call is refused on purpose: `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts:1156` says "A version of equal words would retire the id that the caller holds, and a stale or disputed mark would come off with it", and answers `unchanged`. The contract's `write` has no such rule; the tool mode showed it in the walk and the gateway library in the test, and the plain gateway and `reference_writer` send the same `write` (not run for this cell).

**The failing test** (`crates/daemon/tests/portable_gateway/write_effects.rs`, `a_correct_of_equal_words_leaves_a_persons_mark_standing`, beside the repository's `a_correct_of_a_marked_record_has_the_label_of_a_new_one`): a put, a person's `mark_stale` (and `mark_disputed`), a `correct` with the same three strings, then a Read of the pair that the answer names, which must carry the mark's label.

```
$ cargo test -p daemon --test portable_gateway --locked -- a_correct_of_equal_words a_correct_of_a_marked_record
test write_effects::a_correct_of_equal_words_leaves_a_persons_mark_standing ... FAILED
test write_effects::a_correct_of_a_marked_record_has_the_label_of_a_new_one ... ok
assertion `left == right` failed: mark_stale: {"content":{"category":"DECISION","rationale":"a copper reason","summary":"a velvet harbor"},"outcome":"content","provenance":{"author":"p-1","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"},"revision":2}
  left: String("inferred")
 right: "outdated"
```

**What is by the repository's own rule and no part of this finding.** A `correct` with other words: the repository's test beside mine holds that it "is its next revision with a label of its own, `inferred`: the mark stood on the revision that it was made of", and the run agrees in both harnesses (the tool's `correct` `written`, Pi's `revise` `applied`, the note live again in both, `mk01`, `mk02`). The README tells the person the same of a stale rule: "To have it back, state the rule again." And a person's `explicit_reject`: the rejected note reads `missing` in the tool mode, its own put again answers `written` with the old pair, and its words under a new `write_id` are a new record that Pi lists again; Pi's own memory tool writes the rejected words again as well (`create`, `applied`). That is seat h383's finding (`OUTSIDE-use-reject-does-not-hold-the-words`), unchanged at this tip and now reachable through `memory_write` too.

**For the statement.** "Corrections work across harnesses": the person's own correction of a note, her mark, holds against the agent of Pi and OpenCode and not against the agent of a tool-only harness, for a call that changes nothing.

**Where it stands.** `crates/portable-gateway/src/write.rs`, `change`: a `correct` whose pair a Read answers `content` goes to `commit_change` whatever its content; the Read's content is at hand there and is not compared. `docs/portable-contract.md`, "Write's answer": "`written` names ... for a `correct` the same key and the new revision" and nothing on a `correct` that states the record's own words.

**What I would change**, one of two for the lead's ruling, since the contract's sentence is shared: (a) the gateway writes no revision for a `correct` whose three strings are the record's own at the pair it names, and answers `written` with that pair as it stands (the plugin's `unchanged`), with one sentence for it in "Write's answer"; (b) the daemon carries a person's mark to the revision that a `correct` of equal words writes. The test accepts either. No prototype stands behind it: (a) changes what `written` may name, (b) the commit.

**Limit.** The marks were made by the seat's driver over the plugins' own `/eidnara-memory-mark` body with `--yes`, not typed into a terminal; `mark_disputed` was run in the test alone. One run of the walk, one of the test.

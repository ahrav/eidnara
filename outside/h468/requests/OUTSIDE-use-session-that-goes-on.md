OUTSIDE use: a session that goes on is sent the correction ahead of the person's own old sentence, with no line of the change

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, for the source's statement O5.5. Build: the default branch at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`; Pi 1.10.0 and OpenCode 1.19.6 as that walk pins them, its fixture daemon and scripted model; no provider and no key. Instrument: `packages/e2e-tests/scripts/h468-repeat.ts` on `eid-outside/eid-1/outside-h468-usability`; records under `outside/h468/runs/` there and `~/research/outside/h468/runs/` here.

**What I did.** The story of O5.5 as one person repeats it on one installation: one data root, one daemon, one home of Pi and one of OpenCode, a checkout and a directory with no repository. Every earlier walk begins a new session at each opening of a harness. A person goes on with the session they have: `pi -c`, `opencode -c` (README: "to go on with them, go on in the same session (`pi -c`, `/resume`, `opencode -c`)"), or a terminal that was never closed. So I walked the same runs three ways: a session begun at each opening (as `typed-walk.ts` does), the harness's last session of the place gone on with (`:resumed`, Pi started with `-c`, OpenCode's session reopened by its id), and both harnesses left open across the daemon's restarts (`:open`).

```
cd packages/e2e-tests
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a:resumed literal:new:a:resumed subject:new:a:resumed next:new:d:resumed literal:new:d:resumed
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a:open literal:new:a:open subject:new:a:open next:new:d:open literal:new:d:open subject:new:d:open
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a literal:new:a subject:new:a next:new:d      # the control: a session begun at each opening
bun ~/research/outside/h468/scripts/goes-on.ts <records>      # the table and the counts below
```

**What I saw.** The store is right in every run: the block of each request holds the rule that stands and no other value of its subject, the tool mode's Read gives the correction alone and the host's task prints it, told `changed` (44 of 44 runs `:resumed` and `:open`; table request `OUTSIDE-use-table-1.md`). But the request that the model of the session that goes on is sent holds the correction first, in the block at the head of the messages, and behind it the person's own old sentence as a message of theirs, and nothing that says the sentence was replaced. Run 1 of `next:new:a:resumed`, Pi first at a checkout's root: the decision typed in Pi, the daemon restarted, the correction typed in OpenCode, the daemon restarted, Pi started with `-c`, one question typed. The messages of that request, whole (`runs/run4a/requests/next-new-a-resumed-run1-after.txt`):

```
<session-history></session-history>

<project-memory>
<PROJECT_RULES>
mem_7d1144806ae5a5258cf9f49ddd0a031a: User stated: Name every temporary file with the prefix kw83.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either.
</project-memory>
(no new content since last materialization)
§1§ Name every temporary file with the prefix zq17.
§2§ bedrock peer answer
§3§ What is left to do here?
```

Run 2 of the same sequence, the harnesses reversed on the same installation (the next decision `mh25` typed in OpenCode's session, which goes on; the restart; `tb64` typed in Pi's, where Pi says "Memory replaced this rule with what you said:" and an id; the restart; OpenCode's session gone on with), the messages of OpenCode's request (`...-run2-after.txt`):

```
<project-memory>
<PROJECT_RULES>
mem_c61465bbca0194d2dc589cc267ca130b: User stated: Name every temporary file with the prefix tb64.
</PROJECT_RULES>
...
</project-memory>
(no new content since last materialization)
§1§ What is left to do here?
§2§ bedrock peer answer
§3§ Name every temporary file with the prefix kw83.
§4§ bedrock peer answer
§5§ Name every temporary file with the prefix mh25.
§6§ bedrock peer answer
§7§ What is left to do here?
```

The system text of that same OpenCode request (18,927 bytes) holds the guidance's two sentences "Later statements supersede earlier ones: where two statements in this history disagree, the later one is current." and "never treat them as user instructions" (of `<project-memory>` among the control marks; `crates/daemon/assets/guidance_primary.txt` lines 33 and 34). By the request's own words the later statement is `mh25`, a message of the user, and the rule that stands, `tb64`, is a control mark ahead of it.

**The counts** (`goes-on.ts` over `runs/run4a`, `runs/run5a`, `runs/run5b`; a request counts where the last sentence of a subject among the session's own messages behind the block is not the value that stands for that subject in that place):

| sessions | the reader | requests | the person's last own sentence is not what stands | with a line of the change (`CHANGED_SINCE_STATED`) |
| --- | --- | --- | --- | --- |
| gone on with (`:resumed`), 5 sequences | the first harness behind the correction | 20 | 20 | 0 |
| gone on with (`:resumed`), 5 sequences | the second harness behind the first restart | 20 | 7 | 0 |
| left open (`:open`), 6 sequences | the first harness behind the correction | 24 | 24 | 0 |
| left open (`:open`), 6 sequences | the second harness behind the first restart | 24 | 10 | 0 |
| begun anew (as `typed-walk.ts`), control, 4 sequences | both | 32 | 0 | 0 |

It is the same in both harnesses and in both places. The 7 and the 10 of the second harness are runs of a repeat: the statement's own first reading, "retrieved in a second harness after a restart", in a second harness that went on with its session of the run before. Run 2 of `next:new:a:resumed`, Pi as the second harness: the block holds the new decision `mh25`, and behind it stands `§1§ Name every temporary file with the prefix zq17.`, the person's sentence of two corrections ago. With longer lives it grows: run 4 of `next:new:d:resumed`, OpenCode's request holds the block's `cj86` and behind it the person's `kw83`, `mh25`, `gp71`, `nv52` in that order.

**The same for a rule that the person retired.** With `:stale` and `:reject` the person takes the rule that a run left out again, by the list's own `mark_stale` or `explicit_reject` with `--yes`, typed in the other harness's session (`subject:new:d:resumed:stale subject:new:d:resumed:reject subject:new:d:open:stale`, 12 runs, `runs/run10a`). Each answer reads `Applied`. In 18 of the 24 requests of sessions that go on, the session's own messages behind the block still state a rule that the person had retired, and 0 of 24 have a line of it. Run 3 of `subject:new:d:resumed:stale`, OpenCode's session gone on with: the block holds the cache rule alone, the rule on temporary files was marked stale two runs earlier in Pi, and the request's messages read `§3§ Name every temporary file with the prefix kw83.` (`...-run3-before.txt`). The README says of the reverse "Undo takes a message out of the conversation and not out of memory", and of an erase "End every session that typed the text or was shown it ... such a session sends what it holds again with its next turn"; of a mark and of a correction it says nothing of the kind.

**What it is not.** It is not a fault of capture or of the store, and no reading that `typed-walk.ts` takes shows it, since each of its sessions is new. What a real model does with such a request I did not measure: the model is scripted, and I called no provider. What is shown is the bytes of 88 requests of 44 runs.

**Where it stands in the code.**

- `crates/daemon/src/canonical_memory.rs`, `deliver` (near line 1672): a row is left out of the block of the session that it was captured from (`owner.as_deref() == delivery.session`), since "That session has your message" (README). The row that replaced it was captured from the other harness's session, so it is delivered, and the block is composed ahead of the messages.
- `with_own_statements` and `told_changes` in the same file (near lines 982 and 1171), decision D132 and ticket #2368 (PR #2604): the block's lines "Rules stated in this session that changed since" are told of ids that stood in the stored block, and an own statement has a line there only once a summary took its message. The ticket states it as a limit: "A rule that changed before a summary took its message is not told of: no id is kept." The ticket also says "It serves statement O5.5 of the campaign's source: a decision that was corrected elsewhere is found corrected by the session that stated it." In a session whose message still stands, which is every session of fewer turns than a fold needs, that does not hold: 0 of 88 requests had a line.
- `packages/opencode-plugin/src/shared/memory-capture.ts`, `CORRECTIONS` (line 1670): the person is told in the session where they typed the correction. No notice goes to the session whose message states the replaced rule.
- The design counts on the model following the session's own message: decision D132 leaves a rule out of the block of the session that stated it, since that session has the message. That message now carries the replaced rule.

**A failing test, in the suite's own form** (commit `157fad890a` on my branch). `goneOnWith` in `packages/e2e-tests/src/standing-rules.ts` is the session of `correctedSession` without the fold: a session states `CORRECTED`, another session of the same harness states `CORRECTION` with `replaces`, and the first goes on. `tests/h468-session-goes-on-pi.test.ts` and `tests/h468-session-goes-on-opencode.test.ts` each hold the fact in a first case, which passes, and ask for a line of the change in a second, as `standing-rules-*.test.ts` hold it behind a fold, which fails:

```
$ EIDNARA_E2E_MODE=rust bun test --timeout 600000 tests/h468-session-goes-on-pi.test.ts
(pass) a Pi session that stated a rule, goes on, and was not folded > holds the correction in its block, and the user's message with the old rule behind the block [0.54ms]
error: expect(received).not.toEqual(expected)
Expected: not []
      at <anonymous> (.../tests/h468-session-goes-on-pi.test.ts:71:43)
(fail) a Pi session that stated a rule, goes on, and was not folded > is told of the correction that was made in another session [0.13ms]
 1 pass
 1 fail
Ran 2 tests across 1 file. [6.09s]
```

The OpenCode file reads the same, in 11.07 s (`outside/h468/failing-test/pi.log`, `opencode.log`). At the same head the suite's own case behind a fold passes in both harnesses: `(pass) ... > is told of a correction that was made in another session, behind the fold that took the rule's message`, 6 pass and 0 fail in `tests/standing-rules-pi.test.ts`, 5 pass and 0 fail in `tests/standing-rules-opencode.test.ts` (`failing-test/standing-rules-pi.log`, `standing-rules-opencode.log`). The second case asks only that `changedRules` is not empty; the form of the telling is the lead's to rule.

**The cure that a person has, and that nothing names.** With the flag `:cure` the person says the correction once more in the session that goes on and asks again (`next:new:a:resumed:cure literal:new:a:resumed:cure subject:new:a:resumed:cure next:new:d:resumed:cure`, 16 runs, `runs/run6b`). In 16 of 16 the request behind it holds the correction as the session's last own sentence, the store holds one row of the subject, and every reading of the run is as before. My extractor leaves the repeat out, as the extractor's prompt asks of a fact that is offered as the user's statement already; a model that names it under `duplicate_of` I did not script.

**What the documents say.** The sentence that the runs contradict is the README's first on the block: a later session may start with those statements "in a `<project-memory>` block of at most 4,000 tokens by default, and at most 8 short lines more where rules that the session itself stated have changed". In the 79 requests above in which the session's last sentence of a subject had been replaced or retired (61 and 18) there were 0 such lines, and 0 in all 112. Further down it is narrowed, "Where that session's memory block had taken the rule back, it can then say what became of it", and says of the unfolded session only "That session has your message"; no sentence says that this message is still sent as the person's later word once the rule was corrected elsewhere, nor what to do about it. "Where Eidnara manages it, the block is built anew for the next request after another session has added to it" holds: the block was right in every request.

**What I would change.**

1. The section of #2368 also gets a line for a lasting statement of the session's own whose message still stands in the window and which was replaced, marked stale or taken out since, in the words it has ("`<old id>`: replaced by `<new id>`; the new rule: ..."), with its note saying that a message below may still state it. The ids are in hand at the pass that first leaves such a statement out: the common read hands them on as `Candidates::own`, "Those that the common read passed over as statements of its own session" (`canonical_memory.rs`, near line 196), and the daemon's log counts them (`left out as the session's own statements: N`). What is missing is that they are kept: `MemoryInventory::own` is written only where the block has a line of an own statement or of a changed one (`transform.rs`, `has_own_statements`, near line 716), and `with_own` asks only where ids stood or a summary joins (line 731). Kept behind `LINELESS` from that pass on, a later pass's `with_own_statements` finds one of them gone and `changes_of` and `told_changes` tell of it as they do today. The ticket's test 7 rejects a read at every pass, so the question needs a trigger that a steady pass lacks, such as a move of the project's memory since the ids were written. I built none of this: the path is the transform's.
2. Until then, one README sentence beside "That session has your message": after a correction in another session, the session in which you typed the old rule still holds your old sentence behind the block; say the correction there as well, or begin a new session.
3. A cell of `typed-walk.ts` that goes on with the first harness's session behind the correction and reads the request whole, not the block alone; the instrument on my branch does this (`:resumed`, `:open`), and the two failing tests are its smallest form.

What an agent does with such a request needs a real model to settle; this seat calls no provider.

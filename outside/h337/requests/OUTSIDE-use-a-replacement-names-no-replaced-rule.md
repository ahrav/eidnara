OUTSIDE use: behind a correction no surface shows which rule it replaced: `show` names the new row's source and never the rule that went (the notice in the session is ticket 2170's, in work)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h337 (use, ergonomics), bet "the correction that missed" (O5.1). Build: `origin/main` at d16cd9156, installed by the README's Install block on an x86_64 host, Pi 1.10.0 and OpenCode 1.19.6, a scripted model whose rules stand at the head of `outside/h337/rig/peer3.ts` on the branch `eid-outside/eid-1/outside-h337-ergonomics`.

**What I saw.** In two tellings of thirty corrections on a project of forty rules, twelve corrections were typed as a plain sentence in the other harness than the one that recorded the rule (seven in OpenCode, five in Pi). In 24 of 24 the product told the person nothing: no notice, no toast, no line in the answer (`told: []` for C01 to C07 and C18 to C22 in `out/run-a.json` and `out/run-b.json`; the one word the person read, "Noted.", is the scripted agent's own). Which stored rule the sentence replaced is decided by the model that reads the message for memory (`replaces` in its answer), and the person never learns its choice.

That matters where a wording fits two rules. The project holds `The HTTP client timeout for the inventory API is 30 seconds.` and `The HTTP client timeout for the pricing API is 10 seconds.`; the person, who means the inventory API, types in OpenCode: `Correction: the timeout is 60 seconds now.`

- A reader that names the first fitting rule the prompt offers (telling b, and telling c made for this finding) replaced the pricing rule: `ended: mem_20a5… "User stated: The HTTP client timeout for the pricing API is 10 seconds." by mem_7384…`. The next Pi session and the next OpenCode session were given `Correction: the timeout is 60 seconds now.` beside the inventory rule's 30 seconds, and no pricing rule (C03 of `out/run-b.json`: block "new+old" in both). The same happened to `Correction: the database is named shop_ci.`, which replaced the release database's rule in the place of the test database's (C19).
- A reader that names no rule when two fit (telling a) left a second row beside both old ones (C03, C19, and C04 "That rule from yesterday about indentation is wrong: use two spaces."): the next sessions of both harnesses were given the old value and the new one.

In both cases the person read "Noted." and nothing else. Looking afterwards does not answer it either. Telling c, a Pi session behind C03 (`out/c/after-C03.txt`), word for word:

```
$ /eidnara-memory-mark list timeout
2 of 40 memories of /data/tsw/tmp/h337.07iL/w/c/shop with "timeout".

- mem_7384eb2a0a50202bb5bf3583fef74080
  block: User stated: Correction: the timeout is 60 seconds now.
- mem_6a042db4b3e4f43342a8cacdafc4d50e
  block: User stated: The HTTP client timeout for the inventory API is 30 seconds.

$ /eidnara-memory-mark show mem_7384eb2a0a50202bb5bf3583fef74080
- mem_7384eb2a0a50202bb5bf3583fef74080
  block: User stated: Correction: the timeout is 60 seconds now.

Source, as the stored line names it:
  who spoke: the user
  session: ses_d39157a85ffep3yOKSXS475KBt
  message: msg_2c6eb5ad600157kJV5E2SwRYpy
  quoted sentence: "Correction: the timeout is 60 seconds now."

It can enter the block.

$ /eidnara-memory-mark show mem_20a588420344807415226026da9d81fd
mem_20a588420344807415226026da9d81fd is an earlier version of mem_7384eb2a0a50202bb5bf3583fef74080; this answer is for the newest.
- mem_7384eb2a0a50202bb5bf3583fef74080
  block: User stated: Correction: the timeout is 60 seconds now.
```

`show` of the new row names its source and not the rule it replaced. `show` and `list` of the replaced row's id (which the person has only if they copied it before) answer for the newest version and print no word of the old text. The list no longer holds the replaced row. So the question "did the right memory change, and only that one?" has one road: read all rows before and behind (40 rows stand on 14 pages of 3) and notice which sentence is gone.

**Where it stands.** The store has the answer: `decisions.superseded_by` of the replaced row names the new one, and `kernel.chain` walks it (the earlier-version sentence comes from `packages/opencode-plugin/src/shared/earlier-version.ts`). `packages/opencode-plugin/src/shared/memory-show.ts` prints what replaced a memory, never what a memory replaced. The README's line on `show` says the same ("…and what replaced it").

**What a ticket in work already holds, and what it does not.** The branch `eid/eid-1/2170-says-what-capture-replaced` (15 commits ahead of `origin/main` at d16cd9156, tip 45dbcae42 of 07:56 UTC on 30 December; its first commit is "Say behind a turn which rule capture replaced, or that a correction replaced nothing") adds the notice in the session. It is not on the default branch, so the tellings above show the default branch without it, and I did not build or read that branch beyond its commit subjects and its list of files. That list holds no change to `packages/opencode-plugin/src/shared/memory-show.ts`: the half of this finding that is about looking afterwards (`show` of the new row, `show` and `list` of the replaced row's id) stands beside that ticket.

**What I would change.** Beside the notice of ticket 2170: `show ID` of a row that replaced another prints `It replaced: mem_… "<the old sentence>"`, and `show` of an earlier version's id prints that version's own text under the sentence that names the newest. A person who was away when the notice came, who works in the other harness, or who doubts a rule a week later, then has one command that answers which rule a correction took. The wordings of this walk that a notice has to catch: `Correction: the timeout is 60 seconds now.` and `Correction: the database is named shop_ci.` (a rule of another matter replaced, or a second row left beside two old ones), and `That rule from yesterday about indentation is wrong: use two spaces.` (a second row beside the old one for the careful reader).

**What the product already says, behind two switches.** With `memory.statement_reading.enabled` and `.changes` set to true (both off by default), a change reading that answers "not sure" makes the product mark the rule it names as contested (telling s, `out/run-s.json`, `out/s/after.txt`): the list reads `block, contested: User stated: The HTTP client timeout for the pricing API is 10 seconds.` with `contested by mem_1f6f…: "User stated: Correction: the timeout is 60 seconds now."` under it, and the next session's block carries the same contest. That is said to the next session and in the list, not in the session where the correction was typed (`told: []`), and of the one rule the reading named, which in this telling was the pricing rule and not the inventory rule the person meant. A reading that is sure of the wrong rule replaces it (telling t, the eager reader with both switches on: C03 and C19 replaced the pricing rule and the release database as in telling b, with no contest shown and nothing told).

**Limits.** The choice between two fitting rules is the scripted reader's, by two written rules (first offered; none); a real model can choose otherwise, and nothing here measures how often one does. What does not depend on the reader: the 24 of 24 silent replacements and additions, and the three answers above. Statement reading was off (the default).

OUTSIDE use: two rules that start alike read as one row in the list and in the mark's confirmation, and the wrong one goes stale

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h337 (use, ergonomics), bet "the correction that missed". Build: `origin/main` at d16cd9156, built and installed by the README's Install block on an x86_64 host, Pi 1.10.0 and OpenCode 1.19.6, a scripted model (rig and records on the branch `eid-outside/eid-1/outside-h337-ergonomics`, `outside/h337/`).

**What I saw.** A project holds two rules of the user's that start alike, both typed in Pi as plain sentences:

- R15: `In the staging environment of the billing service, when the nightly reconciliation job fails, page the on-call engineer.` (120 characters)
- R16: `In the staging environment of the billing service, when the nightly reconciliation job fails twice in a row, open a ticket for the payments team.` (145 characters)

Their first 92 characters are equal. In the afternoon the person wants to take R15 out and state it anew, in OpenCode. The list shows 90 characters of a row, 13 of which are `User stated: `, so 77 of the person's own words. Correction C14 of the tellings (`out/run-a.json`, `out/run-b.json`, and their repeats d and e; steps of `C14`), word for word:

```
/eidnara-memory-mark list nightly reconciliation
Eidnara Memory

2 of 42 memories of /data/tsw/tmp/h337.07iL/w/a/shop with "nightly reconciliation".

- mem_90822622e5edcc024e6de7d475475433
  block: User stated: In the staging environment of the billing service, when the nightly reconcili…
- mem_ecd5de3b8f9b258d1ed1089696350967
  block: User stated: In the staging environment of the billing service, when the nightly reconcili…
```

The two rows differ in their ids alone. The usage under the list names `list WORDS` and `mark_stale ID`, and no `show`. The person takes the first row. The confirmation repeats the same cut text:

```
/eidnara-memory-mark mark_stale mem_90822622e5edcc024e6de7d475475433
Eidnara Memory: Confirmation Needed

Nothing was written. To apply it, run:
/eidnara-memory-mark mark_stale mem_90822622e5edcc024e6de7d475475433 --yes
...
The memory, as the list shows it:
- mem_90822622e5edcc024e6de7d475475433
  block: User stated: In the staging environment of the billing service, when the nightly reconcili…

mark_stale on mem_90822622e5edcc024e6de7d475475433 changes what is served (active -> stale):
- auto_inject: visible -> hidden
- auto_search: visible -> hidden
- explicit_search: visible -> labeled
```

and the applied answer names the id alone (`Disposition active -> stale, by mark_stale on mem_90822622e5edcc024e6de7d475475433`). The row was R16, the rule the person wanted to keep (in the store: `mark_stale/approved/stale/explicit_labeled/deny` on "…fails twice in a row, open a ticket for the payments team."). The person then typed the new rule, `In the staging environment of the billing service, when the nightly reconciliation job fails, page the payments lead.`, which memory capture stored in the place of R15. Result in all four tellings (the careful and the eager reader, each twice): the right rule changed and another too. The next Pi session and the next OpenCode session have the new rule in the block and no longer the rule on two failures in a row; nothing the person was shown at any step held the words "twice in a row".

Pi's dialog carries the same text: `[confirm] Apply mark_stale to mem_… :: The memory, as the list shows it: - mem_… block: User stated: …` (corrections C27 and C28 of the same records), so the same two rules read alike there.

Only `/eidnara-memory-mark show ID` prints the whole sentence (`quoted sentence: "…"`), one id at a time, and neither the list nor the confirmation points to it.

**Where it stands.** `packages/opencode-plugin/src/shared/memory-list.ts:64` (`MAX_SHOWN_TEXT_CHARS = 90`) and `:242` (`shownPlainText(text, MAX_SHOWN_TEXT_CHARS)`); the confirmation in `packages/opencode-plugin/src/shared/memory-mark-command.ts:601-608` ("The memory, as the list shows it:"), which both harnesses share.

**What I would change.** The smallest thing: the confirmation of a mark prints the one memory's whole sentence (it is one row, and it is the last text the person reads before a write). Beside it: where two rows of one list answer show the same text, the list says so and names `/eidnara-memory-mark show ID`, or cuts each such row around the first character in which they differ.

**A prototype.** On the branch `eid-outside/eid-1/outside-h337-ergonomics`, as its own commit (abb71a57c, "Prototype: the question of a mark shows the memory's whole text"; 56 lines added, 20 removed with the tests): `listedMemory`, which only the marks of the two harnesses call, reads the one memory with its text whole, and the heading reads "The memory, with its whole text:". A page of the list and `show` cut as before. A new test holds that two memories which a page shows alike are told apart by that read; with the page's cut kept for it, 2 tests fail. The shared, tools, command-handler and earlier-id tests of the OpenCode plugin (3,846) and the commands and tools tests of the Pi plugin (370) pass, with typecheck and lint of both. It changes one thing that a test pinned: the line in the question was the page's line to the letter, and for a text of more than 77 characters it is now that line's start with the rest behind it. Run live with tarballs of that commit (telling g, `out/run-g.json`), the same correction C14 read:

```
/eidnara-memory-mark mark_stale mem_5abbb471a0331521e7d4bce1bc033e00
Eidnara Memory: Confirmation Needed
...
The memory, with its whole text:
- mem_5abbb471a0331521e7d4bce1bc033e00
  block: User stated: In the staging environment of the billing service, when the nightly reconciliation job fails twice in a row, open a ticket for the payments team.
```

The person did not confirm, asked for the other row, read `…fails, page the on-call engineer.`, confirmed, and the right rule changed alone. Pi's dialog printed the same whole sentence (`out/g/pi-dialog.txt`). The list's two rows still read alike, so the person still has to try one; the prototype moves the miss from a write to a question.

**Limits.** One pair of rules, one host, four tellings with the same outcome; the person in the rig takes the first of two rows that show the same text, and a person who runs `show` on both ids first is not misled. Rules that differ inside their first 77 characters are told apart by the list (the two Docker rules of C28 were). The prototype was run live once in each harness.

OUTSIDE use: show names a session of the other harness and no harness, and no door shows what a correction replaced

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, debug profile. Run 3 of `packages/e2e-tests/scripts/h429-ids.ts` (branch `eid-outside/eid-1/outside-h429-ergonomics`), four cells, 10:09 to 10:20 UTC on 31 December; records in `~/research/outside/h429/run3/`; the table is `OUTSIDE-use-table-1.md`.

**What I saw.** The story's person asks, in the second harness behind the restart, where the decision came from, with the command that the README gives for it (`/eidnara-memory-mark show <object_id>`, "Where a rule came from"). In Pi, for the decision that OpenCode's session recorded (cell OpenCode first, no repository, step 2), word for word:

    - mem_6fd6f32fc2c972338192585f6898f757
      block: User stated: Name every temporary file with the prefix zq17.

    Source, as the stored line names it:
      who spoke: the user
      session: ses_d346582eeffeH9Y1CRbowuf68Y
      message: msg_2cb9a7fba001ZTo6Sb7otM6x4m
      quoted sentence: "Name every temporary file with the prefix zq17."

    It can enter the block.
    This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.

The session is OpenCode's, the answer is read in Pi, and no word of it says which harness the session is of: the last line names both places to look. Behind the correction and the second restart the first harness's person asks the same of the rule that now stands (step 4, in OpenCode, under the id that its own list showed in step 1):

    mem_6fd6f32fc2c972338192585f6898f757 is an earlier version of mem_ec69ae7ca0bbd452ade68ff003688989; this answer is for the newest.
    - mem_ec69ae7ca0bbd452ade68ff003688989
      block: User stated: Name every temporary file with the prefix kw83.

    Source, as the stored line names it:
      who spoke: the user
      session: 01a2cb9a-8ad2-76e3-a7b7-538c0a8a6731
      message: 2be506b3
      quoted sentence: "Name every temporary file with the prefix kw83."

That session is Pi's, by the form of its id alone. And the answer holds nothing of the decision that this person typed: not its text, not its value, not its session.

**The count.** Of the 108 answers of `show` in run 3 that name a source, 54 were read in the other harness than the one whose session they name, and 0 of 108 name a harness. Of the 128 answers that the harnesses gave under an earlier id in steps 3 to 9 (list, show and a mark without `--yes`), 0 show the value of the version that the id was the id of; each answers for the newest version, as #2601 has it. The tool mode gives no earlier text either: a Read of the key under an earlier revision answers `changed` (208 of 208), which is the contract's rule. So behind a correction that does not name the old value, the question "what did it say before, and where was that said?" has no door in either harness and none at the gateway, though the README says of the replaced rule that its text stays in the store.

**Where it stands.** The record that capture stores beside a statement holds `source`, `session`, `message` and `model`, and where they apply `said_at_ms`, `quote`, `restates`, `contests`, `lifetime`, `speaker` and `stands_alone` (`crates/daemon/src/memory_capture.rs`, near line 8721), and no harness, though the route that hands the message in names one (`harness` in the bind identity, `pi` or `opencode`). `sourceLines` in `packages/opencode-plugin/src/shared/memory-show.ts` prints what it reads of the record, and the closing line (line 191) names both harnesses for every answer. For an earlier id, `renderMemoryShow` reads the newest version alone (`listedNewest`, `memory-list.ts`).

**The time is in the record now.** Since the commits of #2576 (`0d96ec27b4`, on the default branch since 09:02 UTC today) the record of a user's statement holds `said_at_ms`, the time at which it was typed: in the store of one cell that I looked into while it ran (`eidnara/context/kernel/kernel.sqlite-wal` under the data root of run 4's second cell), 3 of 3 statements stored so far carry one, as `said_at_ms\":1798712931600`, which is 10:28:51 UTC of the run. `show` reads no such member and ends, as before, with "This answer says no time; the harness has it", and the README's bullet says "It says no time; the harness keeps that". Both are still true of the answer; the store no longer lacks the time.

**What I would change.** Three small things, each its own. One: `show` prints the time that the record holds, in UTC, where it holds one, and sends the person to the harness only where it holds none. Two: capture writes the harness into its record, and `show` says it beside the session ("session: <id>, of Pi"); a row without the member reads as today. Three: `show` under an earlier id adds what the store still holds of that version, its text as the list would show it and its source, under the newest version's, or says in one sentence that the earlier text is kept and is shown by no command, so that a person does not look for it. The first is a line of the plugins and a sentence of the README; the second needs one member in one record; the third is a ruling of the tree's on whether a replaced text may be shown again, which #2601's sentence "No new session is given the old one" does not settle for the person who typed it.

**Limits.** This is a finding about words and about what one record keeps, from a scripted model and the walk's fixture daemon. No sentence of the README is contradicted: its bullet says what `show` names and that it says no time. I did not run `opencode export` or read Pi's session file with the ids that `show` printed, so that the two places hold the time is taken from the answer. Seats h233 and h257 looked at where a rule came from in one harness; their records I did not read, and what they filed on the source line may stand beside this.

OUTSIDE use: the removal recipe ends the listed files of the one project it is done in; every other project keeps its copies with no end once the switch is off, `workspace delete-memory` prints `done` beside them, and the same bytes stay on the disk past day 14 for the project that did the recipe

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h573 (use, usability; for the source's statement O3.5, "identical bytes held under independent grants"), build `e3c773141c3a555ed2e1fc34af4bdb7dab2ce98f` by the README's Install block, Pi 1.10.0, a scripted model of my own. Person `p2`, default places, the default list (`ARCHITECTURE.md`, `STRUCTURE.md`), `"source_capture": {"enabled": true}`. Two projects under one data root: `shop` and `shop2`, a `git clone` of it, so `ARCHITECTURE.md` has the same bytes in both (`e692d71f...`, word `zarnbrook`); `STRUCTURE.md` (word `zarndale`) stands in `shop` alone.

**The statement holds.** Behind one session with a message in each project the Kernel has two live evidence rows for the one object (`rig/evidence.ts`: `e692d71f: 2 evidence rows`, both `ended=live`), and one file on the disk. An end in one project leaves the other's row, its object and its next block whole, in every step below. I found no case in which the twin lost anything.

**The recipe, to the letter (README, Configuration: "to remove them, empty the list while it and `memory.enabled` are on, start the harness anew, send a message in a new session of the project that names no person, and turn it off once that message is answered ... a second new session with a message, ahead of turning it off, makes it surer").**

1. `"project_docs": {"files": []}` in the user file, the switch on. A new Pi, a new session in `shop`, "Hello.", answered; a second one (17:19 to 17:20 UTC). Then `"source_capture": {"enabled": false}`.
2. `rig/evidence.ts`:
   ```
   e692d71f: 2 evidence rows
     srcev:43ae68a3 class=canonical ended=19 at=2027-01-01T17:19 ...      <- shop's ARCHITECTURE.md
     srcev:e6d13f94 class=canonical ended=live ...                        <- shop2's ARCHITECTURE.md
   76c85fe9: 1 evidence rows
     srcev:d935e625 class=canonical ended=18 at=2027-01-01T17:19 ...      <- shop's STRUCTURE.md
   ```
3. The switch off, the list empty: two new sessions with a message in `shop2` (17:20 to 17:21). The row of `shop2` stays `ended=live`. The README says as much in general ("Turning the switch off removes none"), so this is the recipe's own last step keeping the other project's copy for good.
4. `eidnara-host workspace delete-memory --workspace any --directory .../p2/work/shop2 --operator me`: standard output `{"joined":[],"state":"done"}`, exit 0, standard error "the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file". 40 s later the row of `shop2` is `ended=live` and the object stands. Neither that line nor the README's paragraph "A delete does not reach ..." names the kept copy of a listed file. A second run on person `p5` (one project, the copy live): the same `{"joined":[],"state":"done"}`, exit 0, and the row `ended=live` 45 s later.
5. The daemon's clock 15 days on (for its process alone, `rig/clock.sh`), 80 s of run: `zarndale` has no object any more (`shop`'s `STRUCTURE.md`, no twin); `zarnbrook .../artifacts/objects/e6/92d71f9bcebeab0313bcac31eaed2efa6c59317a7f568dde9f979fe0be3bee 1` stands. So the person who did the recipe in `shop` and waited the "some weeks" still has the bytes of that project's `ARCHITECTURE.md` on the disk, held by a project that the recipe never named.
6. The way out, found by trying: the switch on again, the list still empty, one new session with a message in `shop2`: its row ends (`ended=39 at=2027-01-16T17:25`, the daemon's clock). 15 days further on (the clock at 30 days): `zarnbrook` has no object. What stays then is the text in the Memory Store of the two sessions that were given the files (`store.db 2` and `1`), as the README's sentence before the recipe says.

**Where the path stops or misleads.**

- The list and the switch are the user's, for every project; the recipe says "a new session of the project", one project. A person with ten projects has to open a session and send a message in each of them that ever had a session while the switch was on, before the switch goes off, and no surface lists which those are (`eidnara projects` reads `memories stored: 0  waiting: none` for both projects here, with two copies kept). A project whose checkout is gone cannot get its session until a directory stands at its path again: in a second run (person `p3`, project `gone`, `rm -rf` of the checkout with its copy live) `eidnara projects` read `.../p3/work/gone  directory: gone  memories stored: 0  waiting: none`, the recipe in the other project left the row `ended=live`, and an empty directory made at the old path with one new session and a message in it ended it (`ended=35 at=2027-01-01T17:35`). The README gives that trick for `erase-record` ("an empty one is enough") and not for the recipe.
- "turn it off once that message is answered" closes the only road: behind the switch the other projects' copies have no end and no deadline ("however old"), and the one command that a person reaches for next, deleting that project's memory, answers `done`.
- The default list makes this the ordinary case, not a corner: with the switch on, every project that has an `ARCHITECTURE.md` or a `STRUCTURE.md` gets a copy at its first composed session, without a word on any surface.
- A workspace that is archived counts as memory off: on person `p5` the recipe (list emptied, switch on, two new sessions with a message) left the row `ended=live` while the workspace was archived, and one session behind `workspace restore` ended it (table 2, E7). The hand-over's own first step archives the workspace, and an operator who retires a team's memory leaves it archived; the recipe's "while it and `memory.enabled` are on" does not name the archive.

**What I would change.** Words: in the recipe, "in each project that had a session while the switch was on" in place of "of the project", and one clause in the paragraph on what a delete leaves and in the command's line on standard error: "nor the copy of a listed file". If the lead wants the deed to match the person's reading of "deleting one project's memory", the small change is that `delete-memory` with `--directory` also retires that project's document descriptors (the way `retire_unlisted` does for an emptied list); that is a production change and a ticket's decision.

**Limits.** One person, two projects, one run of each step, and one run of the deleted checkout; Pi alone. Under the moved clock Pi's request to my scripted model fails (its certificate is three days long), so the message of step 6 was sent and not answered; the row ended all the same. The clock was moved by a shim for the daemon's process; the host's clock stayed. Records: `~/research/outside/h573/out/p2-*.txt`, `out/walk-p2-*.txt`, `out/surfaces/p2-after-recipe/`.

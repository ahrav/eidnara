OUTSIDE use: a prototype for the mark that asks nothing: the question is asked where a named person's mark reaches other people, in 12 lines

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). This belongs to the finding `OUTSIDE-use-mark-on-projects-note-asks-nothing`. Branch `eid-outside/eid-1/outside-h383-usability`, commit `2c6bbef26d` on top of the default branch at `33bded449b`; no pull request.

**The change.** `packages/opencode-plugin/src/shared/memory-mark-command.ts`, 12 lines added and 3 taken out, in two places. In `runMemoryMarkCommand` the question's branch is taken where the preview changes a surface, as today, or where `judgeBehind` has read a `reach` and the mark changes the disposition. In `formatMemoryMarkConfirmation` a mark that changes no surface says so in the place of an empty list: "`mark_stale on <id> changes its mark (active -> stale) and no surface that serves it.`" Both plugins' commands go through these two functions, so neither plugin's own file changes.

**Tip against prototype.** The seat's test in real Pi (RPC mode, the e2e harness), `packages/e2e-tests/tests/named-person-mark-on-tool-note-pi.test.ts`, 3 runs each:

| | Tip `33bded449b` | Prototype `2c6bbef26d` |
| --- | --- | --- |
| Bob's `/eidnara-memory-mark mark_stale <the project's note>` with no `--yes`: what Pi shows first | an entry `## Eidnara Memory: Applied ... Receipt #2. This memory is kept for the project ...` | a dialog whose question ends `This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.` |
| the test | fails 3 of 3 | passes 3 of 3 |
| `tests/named-session-pi.test.ts` (the repository's own, a rule of the block) | passes 2 of 2 | passes 2 of 2 |

By the command's body, one process a call (`outside/h383/records/phase-m-prototype.txt`):

```
## M1-bob-mark-stale-projects-no-yes
## Eidnara Memory: Confirmation Needed

Nothing was written. To apply it, run:
/eidnara-memory-mark mark_stale mem_395badb880e435b3829776f3bd939c8e --yes

The memory, as the list shows it:
- mem_395badb880e435b3829776f3bd939c8e
  not in block (written with the memory tool; a search finds it), the project's: The bandicoot report goes to the whole team on Fridays

mark_stale on mem_395badb880e435b3829776f3bd939c8e changes its mark (active -> stale) and no surface that serves it.
This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.
## M3-alice-mark-stale-own-no-yes      -> ## Eidnara Memory: Applied ... Receipt #42.   (her own note: no question, as at the tip)
## M4-nobody-mark-stale-projects-no-yes -> ## Eidnara Memory: Applied ... Receipt #43.   (a session with no name: no question, as at the tip)
```

**Checks run at the prototype.** `bun test src/shared/memory-mark-command.test.ts src/hooks/context/command-handler.test.ts src/shared/memory-list.test.ts` in `packages/opencode-plugin`: 337 pass, 0 fail. `bun test src/commands/eidnara-memory-mark.test.ts` in `packages/pi-plugin`: 59 pass, 0 fail. `tsc` of `packages/opencode-plugin` and of `packages/e2e-tests`, `biome check` of the two changed files and `scripts/forbid-comment-markers.sh`: clean. That all 396 unit tests pass unchanged also says that no test of the tree holds today's behavior of this cell (a mark with a reach that changes no surface).

**What the prototype does not do.** A session with no name is asked nothing, as at the tip (cell M4): `projectMemoryReach` answers nothing for it, though its mark on the project's memory holds for every named person too. The README's line 1773 to 1775 and the list's last line are not changed; with the prototype the README's sentence holds as it stands, and the list's "You confirm it first" holds for a named person's mark on the project's and still not for a note of one's own. The `README.md`, the host wire protocol and `docs/properties/` were not touched. OpenCode's terminal was not driven; its command body takes the same branch and answers `Confirmation Needed` with the command that ends in `--yes`.

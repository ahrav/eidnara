OUTSIDE explore: the result table, part 4: the correction that the lead's ruling names, and the checks run behind the result note

## What I need

Nothing. This is an outside seat's result table for the lead. It holds what the earlier parts did not hold when the lead ruled on them at 07:18.

## What I have

Seat h406 (explore, system; O5.3). Branch `eid-outside/eid-1/outside-h406-system`; host and builds as in `OUTSIDE-explore-table-1`.

**The correction.** The ruling on part 2 names one line: a document does bear on the serve count. `packages/cli/README.md`, lines 459 to 466: "The daemon writes it whether or not the plugin then publishes the block or sends a model request, so the count shows compositions the daemon recorded and gives no evidence that the model received or used the rule." That is the limit that my runs put figures on (8 for 5 in Pi, 6 for 4 in OpenCode), and it was stated before I measured it. I had searched the root `README.md` and `docs/` for the words and not the packages' own READMEs. The sentence is now quoted in `OUTSIDE-explore-serve-counted-for-unapplied-answer` and in part 2 of the table, each marked as corrected behind the ruling, and the result note names it. What the finding had asked of the documents falls away with it; the line that the command itself prints beside its counts (`packages/cli/src/commands/review.ts:526`) does not repeat the sentence, and I leave that as a remark.

**The checks run behind the result note** (the branch at `e1e785829a`, the daemon's switch not set, so the prototype's parts that change the daemon's acts are off; `cd packages/e2e-tests`, Node.js 24.24.0 first on the PATH, `TMPDIR` in my scratch directory):

| command | result |
|---|---|
| `bun run --cwd packages/opencode-plugin smoke`, which `packages/opencode-plugin/AGENTS.md` asks for behind a change of the bundle | "smoke-sidebar: all checks passed" |
| `bun test tests/pi-rust-delivery.test.ts tests/pi-rust-folding.test.ts tests/pi-rust-eviction.test.ts` | 29 pass, 2 skip, 0 fail, 110 s |
| `bun test tests/rust-native-delivery.test.ts` | 3 pass, 0 fail, 24 s |
| `bun test tests/summary-behind-a-lost-answer.test.ts tests/history-edits-pi.test.ts tests/pi-smoke.test.ts tests/daemon-restart-pi.test.ts tests/whole-history.test.ts` | 51 pass, 6 skip, 0 fail, 397 s |
| `bun test tests/history-edits-opencode.test.ts tests/rust-smoke.test.ts tests/rust-fold-under-pressure.test.ts tests/rust-steady-state-byte-identity.test.ts tests/opencode-another-plugin.test.ts` | 15 pass, 2 skip, 0 fail, 125 s |

So 14 of the 78 files of the end-to-end suite ran with the prototype in the tree: 98 pass, 10 skip, 0 fail. The other 64 files were not run. One run of each.

**One thing I should have read first.** `packages/e2e-tests/tests/summary-behind-a-lost-answer.test.ts` is the repository's own test of a pass whose answer was lost (D84): it makes the lost answer as my scripted driver does, by an error of the transport in the answer's place, over a real daemon. I found it only at the end. It holds that the pass sent again takes nothing from a summary run; it does not look at what the next request names, so it and my counts do not overlap.

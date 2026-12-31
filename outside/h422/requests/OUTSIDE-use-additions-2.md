OUTSIDE use: additions 2 (the command of the seat's tests runs under Node)

## What I need

Nothing. This is an outside seat's note for the lead, behind `OUTSIDE-use-result`.

## What I have

Seat h422 (use, ergonomics; statement O5.1). One correction of what ran, found in my own audit at 10:09 UTC on 31 December 2026.

In the seat's three end-to-end test files the operator's command was started with the test runner's own executable, so in every run of those files until then `packages/cli/dist/index.js` ran under Bun 1.3.14 and not under Node, which is what its first line asks for and what a person has. The rig's cells and the real-Pi walks were not touched by this: they start the command with `/opt/node/line-24/bin/node` (Node 24.24.0), as the result table says. The tests now start it with the `node` of the path, and one run of the three files together with `/opt/node/line-24/bin` first on the path gave the same result as the run under Bun at the same sources: 6 pass, 1 fail, the one that fails being the project's path behind the delete of its one OpenCode session (`outside/h422/records/e2e-all-three-under-node.txt`, with every printed list in the `.record` beside it). The findings that rest on those tests (`OUTSIDE-use-session-delete-takes-the-projects-path`, and the real-harness part of `OUTSIDE-use-archived-project-missing-from-the-list`) were seen under Bun at the tip's daemon; under Node I have them at the branch's head alone, where the path's case still fails and the archived note's case passes with the fourth prototype.

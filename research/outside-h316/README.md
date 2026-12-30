# The backup that came back: the driver of seat h316 (use, usability)

Research of an outside seat of the campaign eid-1, kept on a branch of its own. Nothing here enters a tree that a ticket lands.

What it does: fills one home through Pi and OpenCode with one release of Eidnara, copies the home the ways people copy,
does the ordinary acts between a copy and its return (an erase, a delete, a correction, a mark, two session deletions,
an update, a move, a changed setting), brings a copy back one way at a time, and opens a session in each harness.
Pi, OpenCode, the plugins and the daemon are real; the model is the repository's scripted Bedrock peer
(`packages/e2e-tests/src/bedrock-peer`), so no request leaves the machine.

Needs: the checkout at `/data/tsw/checkout` on the tag whose `packages/e2e-tests` it imports (`eidnara-2026.12.29`), with
`bun install --frozen-lockfile` and `bun run build` done; two installs made by README's Install section (`inst284`,
`inst29` under the scratch directory that `scratch-path` names); Bun 1.3.14, the pinned Node.js 24.24.0 first on `PATH`,
OpenCode 1.19.6 and `openssl` on `PATH`.

Order:

1. `build.sh TAG OUT` builds one release's five tarballs; `npm install` in a directory of its own makes an install.
2. `fill.ts` : the scripted days with the earlier release, and the copies `snap/c1-night` and `snap/c2-open`.
3. `acts.ts` : the acts on the live home, and `snap/after`.
4. `case.sh NAME` : one return on a fresh copy of `snap/after`, then `look.ts NAME`, which writes `cases/NAME.json`.
5. `m2.sh` (the second machine), `redo.sh`, `redo2.ts`, `mergehand.sh`, `syncredo.ts`, `syncgc.ts`, `statusfull.ts`: the
   single questions. `summary.ts` prints one line a case.

`lib.ts` holds the home's layout, the two harnesses, the scripted extractor and the counts. `cases/` and `logs/` are the
records of the run of 30 December 2026 on an x86_64 host. Each case ran once.

Later on the same day: `long.ts` and `long-again.sh` (a long session in each harness that goes on across the return of an
older store), `syncgc.ts` run once more with no other daemon alive (`logs/syncgc2.log`), four cases once more
(`cases/*-again.json`), and four cases with the tip of the default branch at 05:15 UTC, `b21f05bf5`, installed in the
place of the release (`build3.sh`, `cases/tip-*.json`).

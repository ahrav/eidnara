OUTSIDE use: a prototype for the reads that do not say whose: a search's line and a `get` say whom a memory is kept for, in 28 lines

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). This belongs to the finding `OUTSIDE-use-reads-do-not-say-whose`. Branch `eid-outside/eid-1/outside-h383-usability`, commit `b53a541435` (on the first prototype `2c6bbef26d` and the default branch at `33bded449b`); no pull request.

**The change.** Five files of `packages/opencode-plugin/src`, 28 lines added and 10 taken out:

- `tools/eidnara-search/kernel-memory-search.ts`: a result of the plugin's own scan carries `own: true` where `keptFor(row)` (in `shared/named-person.ts`, which is there already) reads the row as kept for the session's person.
- `tools/eidnara-search/constants.ts` and `render.ts`: such a row's line says "(kept for this user alone, not for the project; no line of its own in <project-memory>)" in the place of "(kept for search; ...)".
- `tools/eidnara-memory/execute.ts`: in a session whose route names a person, each memory of a `get` carries `"keptFor":"this user alone"` or `"keptFor":"the project"`. A session with no name is answered as before.
- `shared/kernel-client-testing/state-table.ts`: the tests' stub of the kernel client gains the `person()` that its type has (one test of the Pi plugin called `get` through the stub).

No new read is made: both go by the `scope_id` of rows that the call has read already. It does not change the `revise` that carries `forProject` (part (b) of the finding): that is a sentence in the note of the answer, and was left.

**Tip against prototype** (`outside/h383/records/phase-l.txt` and `phase-n-prototype.txt`):

```
tip, L2:   [2] [memory] score=1.00 id=mem_e1efcb02f833ea7246c8f1a5eb479a00 ... trust=[labeled] (kept for search; no line of its own in <project-memory>)
             Alice wants the bandicoot report on Fridays
proto, N1: [1] [memory] score=0.50 id=mem_741655af5998d1ba523c2c25d876746d ... trust=[labeled] (kept for this user alone, not for the project; no line of its own in <project-memory>)
             Alice keeps the echidna rota on the first Monday

tip, L3:   {"objectId":"mem_e1ef...","category":"PROJECT_RULES","content":"Alice wants the bandicoot report on Fridays","labeled":true,"sensitivity":"normal","knownAsOf":39}
proto, N2: {"objectId":"mem_395b...",...,"labeled":true,"keptFor":"the project","sensitivity":"normal","knownAsOf":43},
           {"objectId":"mem_7416...",...,"labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":43}
proto, N4 (bob):    the project's alone, with "keptFor":"the project"; Alice's id in missingObjectIds
proto, N6 (nobody): the project's alone, with no keptFor
```

**Checks run at the prototype.** `bun run test` of `packages/opencode-plugin`: 7,495 pass, 2 skip, 0 fail (237 files). The tools' tests of `packages/pi-plugin` (`bun test src/tools`): 224 pass, 0 fail. `tsc` of both plugins, `biome check` of the changed files and `scripts/forbid-comment-markers.sh`: clean. In the real harnesses, `packages/e2e-tests`: `pi-rust-delivery.test.ts` (the repository's test of a person's own note in a real Pi session, which parses the `get`) 2 of 2, `named-session-pi.test.ts` 2 of 2, and the seat's two tests 1 of 1 each.

**What the prototype does not do.** The ranked search's rows were not touched (no ranked search is set up on the fixture daemon, and a person's own note is not in its results). The tool's description, the README, the host wire protocol (section 7.9 words what a result says) and `docs/properties/` were not changed, and a change that lands would have to carry them. The words "this user" follow the tool's own description ("kept for this user alone"); the name itself is not printed, since the row holds a digest of it and not the name.

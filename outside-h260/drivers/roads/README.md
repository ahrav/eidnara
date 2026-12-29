# roads: drivers that leave stopped data roots behind the product's own operations

Each driver starts `eidnara-host` of a built payload on a data root of its own,
`/data/tsw/tmp/h260.FVfAD5/r/<short>/d`, with a HOME, config, cache and TMPDIR beside it. It drives the daemon, stops
it with the launcher's `stop`, waits until `status` reads `stopped`, and copies the whole root with
`cp -a DATAROOT/. /data/tsw/tmp/h260.FVfAD5/r/out/<name>/`. Each copy adds one line to `out/roots.jsonl`; the
`out/<name>.manifest.json` files list the object ids, sessions and answers.

Run from the e2e package so that its imports resolve:

```bash
. /home/tsw/research/outside/h260/roads/env.sh        # Bun 1.3.14 and Node 24 first on PATH, scratch HOME and TMPDIR
cd /data/tsw/checkout/packages/e2e-tests
bun /home/tsw/research/outside/h260/roads/<driver>.ts
```

| Driver | Roots | Road |
| --- | --- | --- |
| `fresh.ts` | `fresh` | start on an empty root, stop |
| `write.ts <name> <count> [wires] [budget s]` | `m1000`, `m50000` | `executeEidnaraMemory` create, revise, archive (the `eidnara_memory` tool's executor) over `KernelClient` and `kernel.commit`, on Context routes opened with `dialDaemon` |
| `sdel.ts` | `session-delete-pre`, `session-delete` | OpenCode (e2e `RustTestHarness`, mock model) with `source_capture.enabled`, then the wire's `session.delete` |
| `erase.ts <short> <pa\|pb>` | `erase-decision`, `erase-project` | raw `kernel.commit` with `erase_decision` and `erase_project` on a `cp -a` copy of `out/m1000` |
| `search.ts` | `search-rebuild-pre`, `search-rebuild` | `install-search-admission`, memory writes, `eidnara-host search rebuild` |
| `restore.ts` | `restore-at-copy`, `restore-later`, `restore-pre-start`, `restore` | the README's way back with a `cp -a` copy of `eidnara/context` |
| `update.sh <short>` (`update1.ts`, `update2.ts`) | `update-pre`, `update` | the release build writes the root, the tip's payload starts it once |

`lib.ts` holds the launcher calls, the wire client and the memory texts; `oc.ts` types OpenCode sessions;
`rel-payload.sh` builds the release worktree's payload. `update.sh` runs `update1.ts` from the release worktree with the
release's client, plugin and harness (copies of `lib.ts`, `oc.ts`, `update1.ts` with the worktree's paths).

Memory `i` of a root goes to workspace `pa` for even `i` and `pb` for odd `i`. In `m1000` and `m50000` the revised
memories (`i % 10 == 0`) stand in `pa` and the archived ones (`i % 50 == 7`) in `pb`. In the restore and update roots
both workspaces hold both (`i % 10` in {0, 5} revised, `i % 50` in {7, 32} archived).

OpenCode's data home is the daemon's data root, as in the e2e harness, so those roots also hold OpenCode's own
`opencode/` directory beside `eidnara/`.

`topup.ts <name> <count>` starts a root of `write.ts` again and sends again, under the same sessions and tool call
ids, the writes that had answered `store_busy`; the first run's copy keeps the name `<name>-<created>`.

The deliverables are the copies under `out/`. The working roots `r/<short>/d` went on: `r/m1000/d` holds the state of
`erase-project-pb-after-14`, and `r/er/d` (a `cp -a` copy of `out/m1000`) the state of `erase-project`.

Extra roots beside the asked ones: `m50000-49747` (the first run, before the top-up), `erase-decision-14` and
`erase-project-pb-after-14` (a first erase run that picked 14 records, then deleted workspace `pb`),
`restore-at-copy` and `restore-later` (the states before and after the writes that the way back discards),
`update-sessions-only-pre` and `update-sessions-only` (a first update run whose 300 creates all answered that the
store was still opening).

OUTSIDE explore: the manifest's build is the daemon's alone, and an arm that loads another build of the plugin passes as the same

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). OpenCode 1.19.6 under an invented name, scripted model, made-up workflow of six tasks.

**What the manifest holds.** `compare()` writes `build` as the SHA-256 of the daemon's fixture, and `runArm` ends an arm whose daemon runs another file ("the daemon runs another build than the manifest states"). An arm with Eidnara runs a second half of the product: the harness's plugin, which the arm's `opencode.json` names as `file:///<checkout>/packages/opencode-plugin/dist/index.js` (Pi: `--extension <checkout>/packages/pi-plugin`) and which the harness loads at each session's start from the checkout as it stands at that second. No digest of it is taken. The manifest's form has a member for it (`binaries`); the driver does not write it, and the report prints "binaries: not stated".

**A plant: another build of the plugin for one arm (`p10a`).** One text of the bundle replaced for the length of the arm `aged, eidnara` and put back behind it (it is the first line of the description of the tool `eidnara_note`):

```
H318_MEANS=eidnara H318_PLANT_ARM=h318-invented-opencode-aged-eidnara \
  H318_PLANT="bundle:Working notes for this session's future=>Working notes for this session's future (another build)" \
  PATH=/opt/node/line-24/bin:$PATH bun outside/h318-what-else-changed/run.ts /data/tsw/tmp/h318.XT9z/p10a
{"ended":"the run","arms":2,"ms":75329,"requests":91,"existed":true}
```

| | fresh, eidnara | aged, eidnara (planted) |
| --- | --- | --- |
| description of `eidnara_note` in the first request | `Working notes for this session's future — reminders, follow-ups, and…` | `Working notes for this session's future (another build) — reminders,…` |
| digest of the tools offered, every request of the arm | b7e1a5b2e8 | 93ed93f322 |
| `tokens_in` of the six tasks | 137894 | 138260 (138219 in the same run unplanted, `q10b`) |
| manifest `build` | `e1a067064c46…` for the run | the same |
| report | "build: kind present, sha256 e1a067064c46…", "binaries: not stated" | the same lines |
| refused | no | no |

The fresh and the aged project were lived by two builds of the product, the tokens of one moved by 41, and every file of the run is that of a run with one build. In a real run the same happens where a build of the plugin runs beside the comparison: the seat h304 reported on 30 December that the command of the open ticket builds the bundles anew at each start (`rm -rf dist`, then the build), so a second start in the same checkout replaces the files under a run that is living.

**A prototype** stands on the seat's branch, commit `1137610e5`: `compare()` writes `binaries` with the plugin of each harness that lives a means with Eidnara, by the digest of its `dist`'s files (`treeDigest`: each path with the digest of its bytes), and `runArm` ends an arm ahead of whose start or behind whose last session those files give another digest; one sentence in the manifest's table of `docs/evaluator.md`; a test that holds `treeDigest` to one digest for the same files in any order of making and to another for a changed, a moved and an added file. Two runs with it:

- `q10b`, unplanted: lived whole; `manifest.json` holds `"binaries":[{"name":"opencode-plugin","digest":{"kind":"present","sha256":"cb739a6f2aed…"}}]`; `compare-score` and `compare-report` take it, and the report prints `binaries: (digest (kind present, sha256 cb739a6f2aed…), name opencode-plugin)`.
- `q10a`, the plant of `p10a`: `{"ended":"refused","error":"Error: the arm h318-invented-opencode-aged-eidnara: Error: the plugin's files are not those that the manifest states"}`.

What the prototype leaves: a change that is put back inside one arm passes (the files are read twice an arm); the harness's own executable and the packages that it fetches while the arm lives (`OUTSIDE-explore-registry-inside-each-arm.md`) are still in no digest.

Limits: the plant and each run once; OpenCode alone; Pi's plugin is held by the same code and was not planted.

Beside the open ticket: the command on the branch `eid/eid-1/2258-eval-compare` (read at `ee58ddc55`, as a part of the system and not as a target) builds the bundles at its start and writes `binaries` for the fixture, the scorer, Bun and the harness's programs, each one file hashed once at the start. The plugin's `dist` is in that list by no name, and nothing there reads a file again while the arms live. The prototype's digest of the directory, and its second look per arm, would be two entries of that command's list and one check in `runArm`, not a `binaries` of the library's own as the prototype writes it on the default branch.

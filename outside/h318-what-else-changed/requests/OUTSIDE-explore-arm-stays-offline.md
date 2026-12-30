OUTSIDE explore: the fetch inside each arm ends with one variable: an OpenCode arm that is told to stay offline asks the registry for nothing and scores the same

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, branch `eid-outside/eid-1/outside-h318-system`. This stands behind `OUTSIDE-explore-registry-inside-each-arm.md`, which the lead took with the ruling that a preparation of the packages ahead of the arms waits as a row of "Later". Reading `docs/DECISIONS.md` again for that finding, I found that no preparation is needed, and measured it.

**What the repository already holds on it.** Decision D4 records the same fetch for the incident cases ("OpenCode installs its plugin package and peers at start through npm's cache under `HOME`") and cures its time there with `npm_config_cache` of the parent's home (`buildCaseEnv`). The runner of the comparison's arms knows it too: `packages/e2e-tests/src/opencode-runner/spawn.ts` sets `npm_config_audit = "false"` under the comment "OpenCode's start waits for its npm install of `@opencode-ai/plugin`". Neither keeps an arm from asking the registry.

**Three runs with a variable of npm's set from outside** (the driver's own environment reaches every arm's harness), means `none,eidnara`, both ages:

| run | set in the driver's environment | packages installed in an arm with Eidnara | arms lasted (fresh none, fresh eidnara, aged none, aged eidnara), s | correctness and tokens |
| --- | --- | --- | --- | --- |
| `u1` | `npm_config_cache=<one directory for the run>` (D4's way) | 26, lock file `e1abc465fc35` as before | 10.9, 33.6, 64.3, 43.0 | as unplanted |
| `u2` | the same cache, `npm_config_offline=true`, and the registry's address pointed at nothing | 0 | 10.6, 27.7, 19.4, 41.6 | as unplanted (3/6, 5/6, 3/6, 5/6; 86039, 137888, 86039, 138212 tokens in) |
| `u3`, under a trace of `execve` and `connect` | `npm_config_offline=true` alone, the registry reachable | 0 | (traced) | the same; 0 connections to port 443, 221 `connect` calls in all and none beside the loopback |

D4's way alone does not hold the input: the arms still ask the registry, and one cache for the run made the arm `aged, none` three times as long (64.3 s for about 19 s: each end of a session waited about 10 s more for a harness whose install was under way). With the offline variable no arm fetched or installed anything, the starts did not wait (where the registry was away without the variable each start of an arm with Eidnara waited about 75 s, run `p6a`), and an arm with Eidnara scored as before with 8 statements stored: it loads its plugin from the checkout's bundle and needed none of the 26 packages.

**A prototype** stands on the seat's branch, commit `4fe0e49e1`: one member, `npm_config_offline: "true"`, in the environment that `OpencodeArm.openSession` gives its harness (`packages/e2e-tests/src/ab-eval/arms.ts`). The whole comparison with it under a trace (run `v1`, four means, two ages, nothing set from outside):

| | `r2` and `r5`, traced, without it | `v1`, traced, with it |
| --- | --- | --- |
| connections to port 443 by the eight arms | 94 and 94 (15, 15, 15, 15, 2, 2, 15, 15) | 0, and no connection beside the loopback |
| lookups of a name (connections to port 53) | 8 (`r5`) | 0 |
| packages installed in an arm: none, keyed, eidnara, eidnara_off | 2, 2, 26, 26 (fresh); 0, 0, 26, 26 (aged) | 0 in all eight |
| files in an arm's own npm cache | up to 71 index entries | 0 |
| correctness: none, keyed, eidnara, eidnara_off | 3/6, 5/6, 5/6, 3/6 in both ages | the same |
| `tokens_in` of `none`, `eidnara_off` (both ages alike) | 86032, 134884 (run `s1`, one byte less in `--out`) | 86039, 134895 |

The tokens differ by the length of the run's directory alone (`OUTSIDE-explore-arm-named-in-every-request.md`). The repository's tests of the file pass (`bun test src/ab-eval/arms.test.ts src/ab-eval/compare.test.ts`: 39 pass, 0 fail); the prototype has no test of its own, since an arm's environment is built inside `openSession`.

**What it leaves.** Pi's arms made no connection to begin with (`rpi`). The first arm with Eidnara or Pi of a host's first run still installs Pi through npm into `~/.cache/eidnara/e2e` ahead of its start (`ensurePiInstall`, checked against its pins). Whether a release of OpenCode other than 1.19.6 goes on without its packages when it is told to stay offline is not shown by these runs; the variable would then end the arm at its first turn, by the driver's check of the tools, and not move a figure in silence.

Limits: each run once; one host; the scripted model; `v1` and `u3` were traced for `execve` and `connect` alone.

OUTSIDE explore: every arm fetches packages from the public registry while it lives, and no file of the run says which

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). OpenCode 1.19.6 under an invented name, scripted model, made-up workflow. The model is scripted and opens no connection, so I expected a run to stay on the loopback. It does not.

**The run.** Run `r2`, the whole comparison (four means, two ages) under a trace of its system calls:

```
strace -f -tt -s 200 -o .../r2.strace -e trace=execve,openat,open,rename,renameat,renameat2,unlink,unlinkat,mkdir,mkdirat,connect,bind,chdir,symlinkat,linkat \
  bun outside/h318-what-else-changed/run.ts /data/tsw/tmp/h318.XT9z/r2
{"ended":"the run","arms":8,"ms":371626,"requests":265,"existed":true}
```

**What I saw.** The first `opencode serve` of each arm, the harness alone among them, connects to port 443 of `104.16.0.34` to `104.16.11.34`, the addresses of `registry.npmjs.org` (`getent hosts registry.npmjs.org` gives the same block in its IPv6 form). Connections by arm, counted in the trace (94 in all):

| arm | fresh none | fresh keyed | fresh eidnara | fresh eidnara_off | aged none | aged keyed | aged eidnara | aged eidnara_off |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| connections to the registry | 15 | 15 | 15 | 15 | 2 | 2 | 15 | 15 |
| entries in the arm's `home/.npm/_cacache/index-v5` at its end | 71 | 71 | 71 | 71 | 0 | 7 | 71 | 71 |
| packages under `home/config/opencode/node_modules` at its end | 2 | 2 | 26 | 26 | 0 | 0 | 26 | 26 |
| `package-lock.json` there, digest | none | none | e1abc465fc35 | e1abc465fc35 | none | none | e1abc465fc35 | e1abc465fc35 |

The cache's index names what was asked, for example `https://registry.npmjs.org/effect` (the list of versions) and `https://registry.npmjs.org/effect/-/effect-4.0.0-beta.83.tgz`. OpenCode installs `@opencode-ai/plugin@1.19.6` and what it needs into the arm's configuration directory at each arm's start, with a cache of the arm's own, so every arm downloads again. `@opencode-ai/plugin` pins its four direct dependencies; the 27 packages below them (`yaml 2.9.1`, `uuid 14.0.3`, `fast-check 4.11.1`, `msgpackr 2.1.6` and others in the lock file) are whatever the registry serves for their ranges at that minute.

So three things differ between rows and stand in no manifest, head or report:

- An arm with Eidnara loads its plugin beside code that the registry chose at the arm's start. Two runs a week apart, or two arms across a publish, run other bytes under one `build` digest, which is the fixture's alone.
- The harness alone and the keyed arms fetch the same packages, need none of them (`plugin: []`), and are ended wherever the fetch stands. It belongs to the first start of the harness in an arm (in the trace, connections from 4.3 s behind that start; the later sessions' processes, the one that asks the tasks among them, made none), so how far it comes depends on how long the arm's first session is: whole in none of these arms; in the trace 2 of 26 packages in the fresh cell and nothing in the aged one, whose first session has two turns. In fourteen runs without the trace the arm `fresh, none` ended with 12 to 15 entries in its cache and no package, and `aged, none` with 0 every time; the two arms with Eidnara ended with 71 entries and every package every time, since the plugin's load waits for them.
- The arms of one cell did not make the same use of the network (15 connections against 2 for the same means in the fresh and in the aged cell).

**A plant: the registry away for one arm.** `NPM_CONFIG_REGISTRY`, `HTTPS_PROXY` and `https_proxy` set to `http://127.0.0.1:9` in the driver's environment for the length of one arm (`H318_PLANT='env:NPM_CONFIG_REGISTRY=http://127.0.0.1:9;;env:HTTPS_PROXY=http://127.0.0.1:9;;env:https_proxy=http://127.0.0.1:9'`):

| run | planted arm | the arm lasted | first request after the arm's start | between its two sessions | scores | refused | report |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `p6b` | fresh, none | 10.4 s (10.9 s unplanted) | as unplanted | 4.3 s | equal | no | no word |
| `p6a` | fresh, eidnara | 307.5 s (30 to 34 s unplanted) | 76 s | 75.4 s (5.2 s unplanted) | equal | no | no word |

With the registry away the arm with Eidnara still loaded its plugin and answered as before (5/6), and each start of its harness waited about 75 s. The waits fall outside `elapsed_ms`, so no score saw them. The run took 382 s against 105 s.

**What I would change.** The comparison should not depend on what a registry serves at the minute of an arm. The smallest hold I can see without changing the harness: install the harness's own packages once, ahead of the first arm, into a directory whose lock file's digest the manifest states under `binaries` (the form has the member), and start every arm over a copy of it with the registry's address pointed at nothing, as the plant did. The smallest record: state that digest for each arm. I did not prototype it: whether OpenCode 1.19.6 takes a prepared `node_modules` in its configuration directory without asking the registry again is a question I did not answer in the bet's hours (the plant shows that it goes on without one after a wait).

Limits: two traced runs (`r2` at the tip, and `r5` behind the seat's prototypes, which gave the same eight counts of connections: 15, 15, 15, 15, 2, 2, 15, 15) and two planted runs on one host; OpenCode alone; I read the connections' addresses and the cache's index, and no payload. The seat h304 named the network for `bun install`, `inputs:fetch` and the first install of Pi; I found no earlier word on a fetch inside each arm.

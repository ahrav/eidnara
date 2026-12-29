# Outside seat h270 (explore, fields), campaign eid-1: the folder that is no repository

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`~/requests/OUTSIDE-explore-*.md` on the seat's host) cite, so that a reader can check a cell or run the walk again.

The bet (the lead's, built ahead for this seat on 29 December 2026): one decision's whole round between Pi and OpenCode
with restarts, in both orders, in a checkout, in a plain folder and in a plain folder inside another project's checkout,
and the folder then renamed, moved, copied, opened by a second path, made a repository and its parent opened. Walked on
a build of `origin/main` at `bdfe76a8f`, installed by the README's Install block, with Pi 1.12.0 and OpenCode 1.19.6, on
an x86_64 host, and again on the build of this branch's first commit (the prototype).

## What is here

- `rig/lib.ts`, `rig/peer.ts`, `rig/tty.ts`, `rig/findd.sh`: seat h225's rig (a person's environment, a Pi session over
  `pi --mode rpc`, an OpenCode session over `opencode serve`, the gateway's tool mode, and a scripted model that answers
  Bedrock's `converse-stream` behind a CONNECT proxy), with this seat's paths and three changes: the model knows a third
  branch name (`trunk`), it holds its answer behind a tool's result for as long as `<peer dir>/hold` says, and `lib.ts`
  takes the build to walk from `H270_BUILD`.
- `rig/common.ts`: the pieces the cells share: the three places, the sessions, the asks, the kill of a data root's daemon.
- `rig/round.ts`, `rig/lane.sh`: one round, `bun round.ts <lane> <port> <K1|K2|K3> <PO|OP>`. K1 a checkout's root, K2 a
  plain folder, K3 a plain folder inside another project's checkout. PO Pi first, OP OpenCode first.
- `rig/acts.ts`: the things done to the place of one stated decision, with both harnesses and the gateway asked behind each.
- `rig/probe-delete.ts`, `rig/probe-delete0.ts`, `rig/probe-table.ts`, `rig/probe-reuse.ts`: the delete of a project's
  memory behind a rename, the same delete under the folder's own name, a Bind's duration as the prototype's table grows,
  and a stranger that is given a removed folder's inode number.
- `rig/probe-crossfs.ts`, `rig/probe-home.ts`, `rig/probe-home2.ts`: a plain folder moved to another file system and back,
  and a plain folder under a home directory that is itself a checkout, without and with `allow_home_project`
  (`out/xfs.json`, `out/pxfs.json`, `out/home.json`, `out/home2.json`, and Pi's own record of the first, `out/home-pi-session.jsonl`).
- `rig/patch-late.ts`, `rig/build3.sh`: the round's late-read variant (`H270_LATE=1`: the scripted model holds capture's
  answer in s1 until the first harness is quit) and the third build, the head `1123bc8a8` of the open change's branch
  `eid/eid-1/2262-late-statement-kept-for-search`, built as it stood (`H270_BUILD=3`).
- `rig/fsid.sh`: what four identities of a plain folder say behind what people do to folders (`stat`, `getfattr`).
- `rig/rtable.ts`, `rig/atable.ts`, `rig/cmp.ts`: the reading of the records into rows.
- `rig/build.sh`, `rig/build-proto.sh`, `rig/apply-proto.ts`, `rig/person-env.sh`, `rig/setup-*.json`: the two builds, the
  person's shell, and the keys typed at `eidnara setup` for Pi and for OpenCode.
- `out/r<place><order>.json`: the rounds on the tip (the second run, 16:09 UTC). `out/a<place><order>.json`: the acts on
  the tip (the third run, 16:20 to 16:36 UTC). `out/pr*.json`, `out/pa*.json`: the same on the prototype's build (of the
  acts the second run, 17:08 to 17:14 UTC; the first, 16:20 to 16:26 UTC, is in `proto1/` and equals it in every ask).
  `out/del.json`, `out/del0.json`, `out/pdel.json`, `out/tab.json`, `out/ptab.json`, `out/preuse.json`: the probes.
  `out/l<place><order>.json`, `out/ql<place><order>.json`: the late-read variant on the tip and on the open change's
  head (the second run of each, with the last ask of the gateway; the first runs are in `late1/`). `out/fsid.txt`: the
  file system's answers.
- `batch1/`: the first run of every cell (16:00 UTC), among them `rK1PO-late.json`, the round in which the decision was
  read late and replaced the correction. In this batch's acts the gateway was asked behind a put-back with the daemon
  stopped; those steps count for nothing.
- `peer-logs/rK1PO-late/`: what the scripted model was sent in that round, whole.

## What it is not

No test of the repository, no benchmark and no change to the product beyond the first commit of the branch, which is a
prototype. The paths in the rig are those of the seat's scratch directory and have to be changed to run it elsewhere.
The rig starts daemons under data roots of its own and uses no login, no provider and no key.

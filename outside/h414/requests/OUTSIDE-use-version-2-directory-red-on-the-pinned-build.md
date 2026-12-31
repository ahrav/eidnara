OUTSIDE use: version 2's directory on the pinned build of release 1 reads red for two files that bind version 1 and need an operator's commands

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841` (with #2577, "Read a case of a contract version that the build does not serve as not served", landed 05:59 UTC on 31 December), branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** The README's block for a client that is a program starts from `BuildProvider::from_release(repository, &data)`, the pinned build, and the sentence above it says that in the crates of the default branch the road "carries version 2's cases too". So, as a host team with the pinned build in hand, I gave `run_dir` the directory that `fixtures_version_2_dir()` names, at the interface and through my program:

```
$ outside/h414/second/cell.sh version-2 pinned interface <records>
passed=false cases=83 pass=0 fail=2 not_served=81 listed_but_not_served=0 contract_version=1 bound_versions={1} build=560a3d1ae62e…
$ outside/h414/second/cell.sh version-2 pinned program <records> bun run outside/h414/second/filter.ts
passed=false cases=83 pass=0 fail=2 not_served=81 …
```

Two runs of record gave the same (`records/run-1`, `records/run-2`, cells `version-2.pinned.interface` and `version-2.pinned.client`; 4.8 s and 8.3 s).

**What I saw.** Of the 81 cases not served, 79 lack `{"version":2}`, one `capture` on `memory` and one `find` on `host_records`: that is #2577 at work, and it reads well. The two that fail are `erased-behind-a-restart.json` (step 16) and `deleted-beside-a-workspace.json` (step 18). Each of their Binds offers `[1]` alone, so neither is a case of version 2, and each fails on a command of the provider and not on an answer of the build:

```
the provider failed: `workspace erase-record` ended with exit status: 2, : eidnara-host: unknown command
usage: eidnara-host <command>

  serve
  start [--payload-dir <dir>] [--payload-manifest-digest <sha256>]
  …
```

(957 and 958 bytes of reason, the whole usage text of the pinned `eidnara-host` in each.) The result is `passed: false` under the three names of release 1 (contract version 1, the build `560a3d1a…`, my host revision), for two files that hold the build to an operator's erase and delete, "which are no operations of the contract" in the page's own words.

**The documents.** The README says of version 2's cases: "they are part of no run against the pinned build of release 1, which binds version 1 alone" (the paragraph that begins "Version 2's cases stand in"). Since #2577 they are part of such a run, as not served, and the run is red. The crate's page states both halves, far apart: "A case that fails at a step on a build which serves none of the versions that the case needs is not served" and "`erased-behind-a-restart` and `deleted-beside-a-workspace` need an operator's erase of one memory and delete of one workspace's, which are no operations of the contract, so a provider without them fails both." A person who reads the README alone meets a red joint result on the release's own build and a reason that is a usage text.

On a real build of the tip the two files pass (they are among the 41). On the scripted provider of version 1 alone they are the two that pass (`version-2.scripted.interface`: `pass=2 not_served=81`).

**For the statement O4.4.** None of the 11 shared-case files is touched: the five of version 2 read `not served (version 2)` here, as they should. What is touched is the joint result's verdict: one red word for a run in which no answer of the build was wrong.

**What I would change.** One of: (1) the two files state what they need, so that a provider without the operator's commands reads them as not served, as a case of a missing capability is read (a build that prints `unknown command` for `workspace` could be taken for one that lacks them); (2) the README's sentence says what a run of this directory on the pinned build now gives (81 not served, these two failed, `passed` false) and that it is no result of release 1; (3) the two files stand in a directory of their own, since they are cases of an operator's commands and of neither version's contract.

**Records.** `outside/h414/records/walk/version-2.pinned.{interface,program}.json` and `.log`, and the cells above in `records/run-1` and `records/run-2`.

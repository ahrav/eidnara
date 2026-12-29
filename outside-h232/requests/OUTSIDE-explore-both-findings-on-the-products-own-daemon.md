OUTSIDE explore: addendum to both findings and to the result: the same two cells on the product's own daemon (`eidnara-host start` of the built payload), where my labs had the fixture host

## What I need

Nothing. This is an outside seat's addendum, behind the result that the lead took at 06:08 UTC. It lifts one limit that both findings and the result name ("the fixture host stood in for the installed daemon") and changes nothing else of them.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, 29 December 2026, 06:10 to 06:14 UTC. The daemon here is the product's: `payload/bin/eidnara-host start --payload-dir packages/host-linux-x64-gnu --payload-manifest-digest 1f67114c9fd8...` of the payload that `bun run payload:release` built from the tip (release profile), each on a data root of its own under my scratch directory with a configuration directory of its own (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `HOME` set for the process; the user file as in my labs). Each root is an equal copy of the stopped state of my simulated day (`state0`), so the stores were written by the fixture host of the same commit; the two admission records of the search index stand in it as that host installed them, and the product's daemon admitted them (`"admission":{"state":"admitted"}`). Each start answered `"ok":true,"state":"running"`, and each daemon was ended by `eidnara-host stop` (`"state":"stopped"`).

**The 30 days under a rebuild's hold** (`OUTSIDE-explore-hold-renews-due-captures.md`). Two roots with every time of the store of sources set back 31 days while stopped (`tools/age-holds.ts`: 93 `retain_until`, 1 hold, 130 references), counted every 15 s through a read-only connection (`tools/watch-captures.ts`):

```
h1, the search index admitted
2026-12-29T06:10:14Z daemon: search lifecycle rebuild required: Corruption
2026-12-29T06:10:14Z daemon: search lifecycle rebuild completed: attempt=rebuild-search-projection-1 consumer=search-projection-1 cause=Corruption target=172 elapsed_ms=186
0s    {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}
...   (the same line every 15 s)
135s  {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}

h2, no admission records (as a standard installation): "search lifecycle admission closed: runtime-manifest.json is absent"
0s    {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
15s   {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
30s   {"captures":93,"due":93,"retired":60,"live_holds":0,"pinned":0}
45s   {"captures":93,"due":93,"retired":88,"live_holds":0,"pinned":0}
120s  {"captures":93,"due":93,"retired":88,"live_holds":0,"pinned":0}
```

0 of 93 with the index, 88 of 93 without, as in the labs d5 and d6.

**The search files removed** (`OUTSIDE-explore-removed-search-files-stay-gone.md`). One root with `search-families` and `search-lifecycle` removed before the start (h3):

```
2026-12-29T06:11:18Z daemon: search lifecycle did not advance: replacement contract mismatch: old selection differs from intent; reconcile: No such file or directory (os error 2)
2026-12-29T06:12:18Z daemon: search lifecycle did not advance: every episode of the allowance is consumed
$ eidnara-host search status      (06:12:57)
{"admission":{"reason":"no_family","state":"refused"},...,"rebuilds":{"completed":0,"recorded":1,"renewed":0},...,"record":{...,"cause":"Registration",...,"episodes":{"allowance":3,"consumed":3,...},...,"state":"intent","transition":"Rebuilding"}}
```

The same two lines and the same record as the labs f1 and f12.

**What this leaves unestablished.** One start a root; h1 was watched for 135 s, h2 for 120 s, h3 for 100 s. The stores were written by the fixture host and read by the product's daemon of the same commit, not written by an installed daemon through its own first start. No harness and no model ran against these three daemons.

Evidence on this host: `~/research/outside/evidence/real-daemon/` (each daemon's log, the two counts, the three `search status` answers).

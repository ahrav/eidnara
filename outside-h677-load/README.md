# Outside seat h677 (attack, load): the scripts of one bet

These are a seat's measurement scripts. They stand on the seat's own branch, open no pull request and are not for
landing. They drive a release build of `eidnara-host` through its own doors: the gateway under versions 1 and 2
(`lib.ts`), a Context route of the daemon as a harness session opens it (`wire.ts`), and the plugins' own functions for
the list, the status's count, the memory tool and the search (`list.ts`, `more.ts`). No script asks a model: the capture
work is answered by the scripted model in `gen.ts`.

Each script reads the seat's room from `H677_ROOM` (a directory with the installed packages under `inst/`, a home under
`home/`, and the data roots), and `list.ts`, `more.ts` and `wire.ts` import the plugin's sources by the checkout's path
(`/data/tsw/checkout/packages/opencode-plugin/src/…`): change both for another machine. Run them with Bun 1.3.14.

The three states of the list (request `OUTSIDE-attack-list-goes-blank`), on a root `$W/rb` with its projects under `$W/pb`:

```
$W/s/daemon.sh $W/rb start
bun run build.ts $W/rb $W/pb alice a 1 8          # one person's two years in twenty projects
bun run rows.ts  $W/rb $W/pb/proj-01 alice        # the one page by kind: 1,928 rows, truncated false
XDG_CONFIG_HOME=$W/cfg-alice bun run list.ts $W/rb $W/pb/proj-01 alice     # 511 memories of …
bun run refs.ts  $W/rb $W/pb alice 1 100000 6400  # a host hands in 6,400 references under her name
XDG_CONFIG_HOME=$W/cfg-alice bun run list.ts $W/rb $W/pb/proj-01 alice     # 443+ memories of … Older ones were not read.
bun run refs.ts  $W/rb $W/pb alice 1 200000 3000
XDG_CONFIG_HOME=$W/cfg-alice bun run list.ts $W/rb $W/pb/proj-01 alice     # The newest rows of … hold no memory. …
XDG_CONFIG_HOME=$W/cfg-alice bun run more.ts $W/rb $W/pb/proj-01 alice ferry   # status 12+; the same words stored twice
```

The other scripts: `day.ts` with `cmp.ts` (one person's asks, recorded and timed), `twin.ts`, `twin2.ts` with
`twincmp.ts` and `twindiff.ts` (ranked answers by content, over one source and over several), `mut.ts` (the writing
acts), `offered.ts` with `offcmp.ts` (the extractor's reference memories), `room.ts` (the block's room by project),
`ops.ts` (erase, export), `exp.ts` (the export's bound), `wait.ts` (the waiting places), `conn.ts` (sixteen
connections), `scopes.ts`, `chain.ts`, `bytes.ts`, `edges.ts`, `hold.ts`, `firstfind.ts` with `restart.sh`, and `e1.ts`
(the first small run of hidden records against the scan bound).

Added later: `scan.ts` and `searchtool.ts` (the search's scan and the text of `eidnara_search` behind 131,072 rows of
references), `conn2.ts` (a harness route and the list as the seventeenth connection), `hiddenkey.ts` (a key the asker
may not see against a key never written), `spread.ts` (the same day three times on one state), and `oldseed.ts`,
`oldasks.ts`, `oldhidden.ts`, `strcmp.ts`, `strcmp2.ts`, `e2refs.ts`, `erase1.ts` of the commit before.
Last: `show.ts` (the list's `show` by id), `retired.ts` (three notes, 8,300 references, the list; then every reference
retired, the list again) and `delmem.ts` (`workspace delete-memory` of a project at size).
In a real OpenCode 1.19.6, with the e2e package's helpers for an isolated configuration and a scripted model: `oc.ts`
(`opencode run --command eidnara-memory-mark -- list` before and behind 8,300 references), `oc2.ts` (one more command in
that environment) and `oc3.ts` (`eidnara_memory` create of the same words and `eidnara_search` in an `opencode serve`
session, before and behind the references). Request `OUTSIDE-attack-list-in-opencode`.

# Outside seat h268 (explore, system): the index, thrown away

An evidence directory of an outside seat of the campaign eid-1, 29 December 2026, 15:18 to 19:18 UTC, host x86_64.
Nothing under it is for landing. The findings and the table are requests to the campaign's lead; their texts are
copied into `requests/` (start with `OUTSIDE-explore-result.md`). The branch's three commits on the product's tree are
a set of tests that fail at the tip, a prototype that turns three of them green, and a second prototype (a check of
the Memory Store at its open); none is a pull request.

One data root was laid by a scripted week in Pi and OpenCode over a scripted model, on a release build of the default
branch's tip `bdfe76a8f` with the search index admitted, the store of sources and the session review on: 30 rules, 10
corrections, 5 stale marks with a newer rule, 5 erased memories, one deleted session, one project's memory deleted, a
handbook file taken away after it was read. Every surface was read once (the block, the search tool, the list, Find
and Read through the gateway, the fold's summaries). Then each derived thing that could be named from the code was
removed or damaged, one at a time, on an equal copy of the stopped root, the daemon started again and the same
surfaces read: 128 labs on the tree's fixture host (117 of the table, 11 behind the two later requests) and 28 roots
on the product's own daemon.

- `requests/`: the bet, the three parts of the table, the findings with their addendum and the prototype's
  comparison, the result, and the lead's answers that had come when the seat ended.
- `lab/`: after seat h232's lab. `src/lab.ts` (one long-lived process a data root, which runs step modules against
  one shared context), `src/lib.ts` (the e2e package's harness code of the tree under test, with the scripted
  extractor and session review), `src/peer.ts` (the scripted model: the e2e package's `BedrockPeer` with a log of each
  whole request), `src/plan.ts` (the week's sentences and the readers' queries), `src/week.ts` (a session of the week,
  the fold, the lookup of a memory by its word); `steps/` (`s01` the daemon and the two projects, `w10` to `w70` the
  week, `r50` the readers, `ip10` a stop and a start where the root lies with a mutation between, `op20` the
  operator's commands, `f60` the folded sessions gone on with until they fold again, `emb20` the vectors watched,
  `ret10` two open sessions through two erases and a daemon that goes away or comes back on a damaged store,
  `zz` the stop); `muts/<name>.sh` (one removal or damage each: `s` search files, `m` Memory Store, `k` Kernel store,
  `p` the plugins' files, `o` locks and leases, `g` the launcher's files); `run-week.sh`, `run-mut.sh` (a copy, the
  mutation, a start, the readers), `run-ip.sh` (a copy, a start, a stop, the mutation in place, a start, the
  readers), `run-op.sh`, `run-refold.sh`, `run-emb.sh`, `run-real.sh`, `run-real2.sh`, `run-stage.sh` (the product's
  own daemon), `start-lab.sh`, `run-step.sh`, `mkroot.sh`, `mkstate.sh`, `kill-lab.sh`, `prereq.ts`.
- `tools/`: `surfaces.ts` (what every surface of a lab gave, from the scripted model's request log and the readers'
  answers, as one string a surface), `cmp.ts` (two labs' surfaces line by line), `needles.ts` (the search tool's
  answers by route and own-word hit), `gateway.ts` (one `eidnara-host gateway`, a Find a query and a Read a result),
  `poll-vectors.sh` (the selected family's vectors once a second, read-only), `quick-check.ts` (SQLite's own check
  on a copy of a store, timed).
- `proxy/`: the forward proxy that stood in front of every start (a CONNECT to loopback is tunnelled, every other
  call is answered 403) and its log.
- `prototype.patch`: the prototype's diff as it was built for the labs `ys*` (the branch's second commit).
- `evidence/`: `surfaces.tar.gz` (`surfaces/<lab>.json` and `.txt` for 101 labs), `needles-all.txt`,
  `lab-out.tar.gz` (each step's answer of each lab, with every command line and its output word for word),
  `runs.tar.gz` (each lab's run log and the file lists of its root before and after), `daemon-logs.tar.gz` (the
  daemon's log of each lab), `rows.tar.gz` (every row that `kernel.read` served at each lab's end),
  `model-requests/` (every request the scripted model was sent, whole, for the week, a control and the labs `m02`, `ret1` to `ret3` and
  `m03`), `real-daemon/` (the product's own daemon: `real-h*.txt` for the search files, `real2-j*.txt` for the
  stores), `staged-payload/` (`stage-g*.txt`, the launcher's files), `retained/` (the labs `ret*`: the step's answer
  and each plugin's own lines), `store-check-prototype/` (the daemon's line and the start time of each `z` lab),
  `poll-emb2.txt`, `poll-emb3.txt`, `poll-embbig-foreign-workspace.txt`, `poll-embbig2-project-a.txt`, `poll-embbig3-the-next-start.txt` (the vectors'
  timelines), `quick-check.txt`, `tests/` (the runs of the branch's tests at the tip and with the search prototype, and the Memory Store crate's
  tests and clippy with the store check). On the
  seat's host alone, under `~/research/outside/h268/evidence/states/` and not on the branch: the week's stopped
  state and the two project directories as archives; unpacked under the scratch path that the scripts name, they
  are what every lab started from.

Lab names: `wk` the week; `c0` to `c4` controls (a copy started, nothing removed); `s01` to `s19`, `m01` to `m14`,
`k01` to `k10`, `p01` to `p03`, `o01`, `o02` a copy with one mutation before its first start; `ip` and `is01` to
`is19` a copy started, stopped, changed where it lay and started again; `xip`, `xs*`, `ys*` the same on the
prototype's two forms; `opctl`, `ops*` the operator's commands behind a removal; `rfc`, `rf01`, `rf02`, `rf05` the
folded sessions gone on with; `emb1` to `emb3` the vectors; `ret1` to `ret3` the plugin's retained block; `fresh` a
root that was never restarted; `zc1`, `zm05`, `zm06`, `zm12` to `zm14` the store-check prototype; `big`, `big2`
2,000 more memories seeded into a workspace of its own and into project A, `embbig`, `embbig2`, `embbig3` the vectors on
them; `hctl`, `hs*`,
`jctl`, `j*`, `fctl`, `f*`, `gctl`, `g01` to `g07` the
product's own daemon.

The paths inside the files are those of the seat's host. Every text in the week is invented.

# Outside seat h415 (use, usability): "I turned that on as well"

The rig and the records of one walk for the source's statement O3.3: a person has one tool in
`retention.transient_tools` and turns on, one at a time, each switch that the published documents give for making
Eidnara keep or send more, in Pi and in OpenCode. Behind each scripted day a made-up word that the listed tool printed
is looked for in every file under the data root and in every request of Eidnara's own models, and the words of every
surface are taken down. Two walks beside it gave the seat's two findings on what is not the tool's content: what a
person types into the agent's question, and the agent's to-do list behind a fold. This directory is evidence of an
outside seat and lands nowhere. The two commits below it on this branch are a failing test and a prototype for the
second finding.

## What was run

- The product: origin/main `3081c94d76` (31 December 2026), built and installed as the README's Install block says
  (`rig/build.sh`, 159 s, then `npm install` of the five tarballs in a directory of its own). For the prototype's rows
  (`ypd`, `ypu`, `xpd`), this branch's head installed by the README's update steps.
- Host: x86_64 Linux, 96 cores. Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14.
- The model: `rig/peer.ts`, the scripted Bedrock peer of seat h276: a line `CALL <tool> <json>` of the person's message
  is answered with that call, a result with "The tool printed this: …" once the person has written `ECHO-RESULT`.
  `rig/peer2.ts` is the same with one rule more: a line `THEN <tool> <json>` is the call that the model makes in the
  step that answers the first result of that turn, so the call stands in the answer to that result. No request left
  the machine.
- One person a letter, each with a home, a configuration directory, a data root and a temporary directory of its own
  (`rig/penv.sh`, `oenv.sh`, `qenv.sh`, `renv.sh`, and `xenv.sh`, `yenv.sh` for the second peer): p, q, s, u, w, y are
  Pi; o, r, t, v, x, z are OpenCode. The drivers of the other letters are copies of `pi-drive-q.ts` and
  `oc-drive-r.ts` with the letter changed.

## How a case is made

`rig/case2.sh PERSON NAME 'TOP' 'MEM' [WAITMS]` stops the person's daemon, clears the data root, writes the person's own
file (`rig/userfile2.sh`; `TOP` are further top-level members, `MEM` the members of `memory`), runs `eidnara doctor`,
drives one day through the real harness (`rig/pi-drive*.ts` in Pi's RPC mode, `rig/oc-drive*.ts` over `opencode
serve`), asks the doctor and the daemon's status again, and writes `run/<person><name>.scan`: the notices, and for
each of three words (`zq<person><name>b`, `…f`, `…r`) the files under the data root that hold it, the rows by table
and column (`rig/rows.ts`), and the requests that the scripted model received with it, by caller (`rig/peerscan.ts`).
The plain day has the shell print `b`, a failing shell line print `f` and a file read return `r`, then 24 lines, a
wrapup, a status and a second session; `H415_STEPS=rig/steps415/<file>` gives another day (`aug`, `question`, `qa`,
`sg`, `late`, `fc`, `bang`, `reduce`, `rm`, `todo`, `todo2`, `todo0`, `write`). `rig/batch.sh`, `batch2.sh`, `batchq.sh` and
`batch-todo.sh` hold the person's file of each case. `rig/sum.sh` prints one line a case, `rig/words.sh` counts the
lines of each surface that name the list, `rig/reqtrace.ts` lists the harness's requests in order with the count of
each word. The scripts hold this run's scratch directory at their heads.

## The records

- `run/<case>.userfile`, `.json` (the steps), `.out` (the session as the driver saw it), `.scan`, `.doctor0` and
  `.doctor1` (the doctor before the first start and behind the day), `.dstatus` (`eidnara daemon status`), `.trace`
  (the to-do cases).
- `run/sums-1.txt`: one line a case of table 1. `run/q-issue-report.md`: the report of `eidnara doctor --issue`.
  `run/w-status-after-rd.json`, `run/w-host-status.txt`: the two statuses.
- `run/events.tar.xz`: Pi's and OpenCode's own events of each case. `run/logs.tar.xz`: the daemon's and the plugin's
  log of each case, the setup terminals and each case's console. `run/peer-requests.tar.xz`: every request that the
  two scripted models received. `run/proto-logs.tar.xz`: the test runs of the two commits (`proto-test-tip.keep.log`
  is the failing run on `3081c94d76`).
- `requests/`: the bet, the findings, the two parts of the table and the result note as they stood at the seat's end.

| Cases | What they are |
|---|---|
| `p00`, `o00`, `p01`, `o01` | no list; the list alone |
| `ps1` … `psd`, `os1` … `osd`, `pu1` … `pu3`, `ou1` … `ou3` | table 1, rows 1 to 11, with their controls |
| `qsb`, `rsb`, `qse`, `vse` | `/eidnara-aug`; `shadow_embedding` |
| `qsj` … `qsp`, `rsj` … `rsl`, `vsm`, `vsp`, `wsc`, `vsc`, `wuj`, `vuj`, `quo`, `ruo` | the switches that turn a part off, and pairs |
| `wrd`, `ord` | the agent drops the listed results with `eidnara_reduce` |
| `srm`, `urm`, `trm`, `vrm`, `srl`, `url` | the review of memories, with a result that bears on a memory; `…rl` waits 700 s |
| `qpL`, `qpU`, `wbg`, `qsg`, `plt`, `tlt`, `pfu`, `wfl` | table 2, rows 1 to 6 |
| `rq0` … `rq5`, `rv2`, `rv3`, `xqa`, `xqb`, `zqc`, `zqu` | OpenCode's question tool |
| `wtd`, `ytd`, `ytu`, `yt0`, `xtd`, `ztu` | the to-do list behind a fold |
| `ypd`, `ypu`, `xpd` | the to-do cases on the prototype's build |
| `ywl`, `ywu`, `xwl`, `zwu` | a memory and a note written in the answer to a listed result (table 2, row 10), on the prototype's build |

OUTSIDE use: table 1, the host's task started again 32 ways behind the story, at the tip and with the prototype

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. The tip is the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`; the prototype is `4b7aaf2e43` on `eid-outside/eid-1/outside-h412-ergonomics` (the two commits `3e3665f863` and `0c95d9b830` over the instrument). Debug profile, the typed walk's fixture daemon, scripted model, Pi and OpenCode as it pins them. The command, from `packages/e2e-tests`: `TMPDIR=<dir> H412_OUT=<records> H412_PINNED=<eidnara-host of release 1's pinned build> bun scripts/h412-second-start.ts`.

Each row is one second start of the example `resumed_task` behind the whole story (decision, restart, correction in the other harness, restart; the first harness's next block and the tool mode's Read held "the correction" in all 16 tellings). Each was run in the four tellings (Pi first and OpenCode first, a checkout's root and a directory with no repository) and in two runs at the tip (`run1`, `run2`) and two with the prototype (`p1`, `p2`): 8 starts a cell. Where the four tellings differ the row says so; the two runs of a build are equal in every cell (128 of 128 at the tip; 132 of 132 with the prototype but for the scratch paths that two lines now print). A run of the four tellings takes 74 s. "corr." is the correction (`kw83`), told `changed`, status 0. A status is the task's. The words in quotes follow `resumed_task: `.

| Start | What differs from the first start | Tip | Does a line, the log or the README name the cause | Prototype |
| --- | --- | --- | --- | --- |
| a0 | nothing | corr. | | corr. |
| a1 | working directory `/` | corr. | | corr. |
| a2 | cron's environment with `XDG_DATA_HOME` written in, from the home | corr. | | corr. |
| b1 | directory with a trailing slash | corr. | | corr. |
| b2 | directory spelled with `/./` | corr. | | corr. |
| b3 | directory spelled with `..` | corr. | | corr. |
| b4 | directory through a symbolic link | corr. | | corr. |
| b5 | a directory below it | root: corr.; no repository: 1, "the record is gone or marked outdated; finding again", "the Find named no result" | no: the line says the record is gone | root: corr.; no repository: 1, "the record reads `missing` under another directory than the first start's; no result" |
| b6 | directory `.` | 2, the usage line | no: one line for four faults | as the tip |
| b7 | a directory that does not stand | 1, "the Bind was refused; see the gateway's log"; log `directory_unresolved` | the word | as the tip |
| b8 | an empty checkout or folder beside it | 1, as b5 | no | 1, as b5 |
| b8x | a checkout or folder beside it in which the same decision was typed | **0, the decision (`zq17`), told `missing`**; "the record is gone or marked outdated; finding again" | no; the statement not met | 1, "the record reads `missing` under another directory than the first start's; no result" |
| b9 | `HOME` is the directory | 1, "the Bind was refused; see the gateway's log"; log `directory_unresolved` | no: the directory resolves, the cause is `HOME`; the contract's row names the home directory | as the tip |
| c1 | cron's environment, no `XDG_DATA_HOME` | 1, "the Bind was refused; see the gateway's log"; log `daemon_unreachable`, `discovery_failed`, no root | the README's bullet ("check `XDG_DATA_HOME`"); no line names the root | the same line, and the log names `data_root` |
| c2 | `XDG_DATA_HOME` with a trailing slash | corr. | | corr. |
| c3 | `XDG_DATA_HOME` through a link | corr. | | corr. |
| c4 | `XDG_DATA_HOME=data`, relative | 1, Bind refused; a plain line of the gateway names the variable and its value | yes | as the tip |
| c5 | `XDG_DATA_HOME` names an empty directory | as c1 | as c1 | as c1 |
| c6 | `XDG_DATA_HOME` empty | as c4 | yes | as the tip |
| c7 | no `XDG_DATA_HOME`, and a daemon runs under the root that `HOME` gives | 1, bound; "the record is gone or marked outdated; finding again", "the Find named no result" | the log's `bound` line names the other root; the task's lines say the record is gone | 1, "the record reads `missing` under another `XDG_DATA_HOME` than the first start's; no result" |
| d1 | state file named relatively, from `/` | 1, "the state file was not written" | no: it does not say that none was read | 1, "no state at `/task-rel.json`; beginning the task", "the state file was not written" |
| d2 | the same, from the workspace | **0, no result**, "half way; the state is in `task-rel.json`" | no: the words and the status of a first start; a second state file is left in the project | 0, no result, "no state at `<workspace>/task-rel.json`; beginning the task", then the half-way line with that path |
| d3 | the same, from the home, where it stands | corr. | | corr. |
| d4 | state file written `~/task.json` | 1, "the state file was not written" | no | 1, "no state at `<home>/~/task.json`; beginning the task", then the same |
| d5 | state file of mode 000 | 1, "the state file was not read" | in part: no path, no error | as the tip |
| e1 | gateway by its bare name, cron's `PATH` | 1, "the gateway did not start" | in part: no program, no error | as the tip |
| e2 | the program with no `gateway` word | 1, `eidnara-host: missing command` and its usage, "the Bind got no usable answer" | yes | as the tip |
| e3 | gateway of release 1's pinned build | corr. | | corr. |
| f1 | no daemon, ended in order | 1, "the Bind was refused; see the gateway's log"; log `daemon_unreachable`, `discovery_failed` | the README's bullet ("start a daemon and bind again") | the same, and the log names `data_root` |
| f2 | no daemon, killed | the same with `dial_failed` | the README's bullet | the same, and the log names `data_root` |
| f3 | started at the instant the daemon's start returned | 1, "the Read was not served; see the gateway's log"; log `unavailable`; two starts end so before the third prints corr. | no: the contract's row says to send again, the log gives no reason | corr., behind "the Read answered `unavailable`; sending it again", at the first start |
| f4 | nothing, the daemon up again | corr. | | corr. |
| g1 | another query than the saved one | not run at the tip; its test holds the saved query with no word | | corr., no word of the query |

**Counts.** At the tip, of 256 starts (32 by 4 tellings by 2 runs): 100 print the correction, told `changed` (13 of 32 at a checkout's root, 12 in a directory with no repository); 132 end with 1; 8 with 2; and 16 end with 0 and no correction: 8 with the old decision (`b8x`) and 8 half way with no result (`d2`). With the prototype, of 264: 116 print the correction (15 and 14 of 33); 8 end with 2; 8 end with 0 and no result, saying that they found no state; and 132 end with 1. In 76 of those the task's line or the log's now names the thing that differs (`b5` without a repository, `b8`, `b8x`, `c1`, `c5`, `c7`, `d1`, `d4`, `f1`, `f2`), where at the tip 32 of them were named by the README's bullet alone, 8 ended with 0 and the old decision, and 36 named nothing or the wrong thing; 32 named it at the tip already (`b7`, `c4`, `c6`, `e2`); 24 are as at the tip (`b9`, `d5`, `e1`).

**For the statement.** Whatever a supervisor changes that leaves the store, the project and the state file the same makes no difference: another working directory, cron's bare environment, four other spellings of the directory, two of the data root, and the gateway of release 1 (72 of 72 at the tip). A directory below a checkout's root reaches the checkout's project as the contract says (8 of 8).

**Against it.** `b8x`, 8 of 8: status 0 and the old decision. `d2`, 8 of 8: status 0 and no result. `f3`, 8 of 8, and three rounds beside a real daemon's start: the task ends with 1 for as long as the store takes to open. Each has its request: `OUTSIDE-use-second-start-other-directory-prints-old-decision.md`, `OUTSIDE-use-relative-state-file-begins-anew.md`, `OUTSIDE-use-task-at-the-daemons-start-ends-1.md`; the store's rows are in `OUTSIDE-use-refused-bind-names-no-data-root.md` and the smaller words in `OUTSIDE-use-lines-that-name-no-cause.md`.

**The sentences of the documents that a row contradicts.** The example's own line `the record is gone or marked outdated` in `b5`, `b8`, `b8x` and `c7`, where its header says "under another binding the saved pair can read `missing` though its record stands" and the contract's row says "the record is gone, never was that source's, or is hidden from the binding", which the tool mode hands on whole (`crates/portable-gateway/src/tools.rs`, line 501). No sentence of the README is contradicted: its sentence "one that leaves it out is served by the default root with no refusal" is what `c7` shows from the other side, and its bullets on `discovery_failed` and `dial_failed` lead to the right act in `f1` and `f2`. The README has one sentence on the example ("The example `resumed_task` takes a directory and reaches it") and none on starting it again; what an operator needs is in the example's header alone.

**What the prototype changes and what it costs.** The gateway: one condition (`crates/portable-gateway/src/serve.rs`), three sentences of the README, one new test, two tests that held today's line on purpose and now say what they hold (`no_word_of_a_request_or_of_the_data_root_reaches_the_log_beside_a_cause` finds the launch's root once, in `data_root`; `a_publication_of_another_data_root_binds_no_gateway` expects the root on both refused lines). That first test is a ruling of the tree's that the prototype moves: a ticket would have to decide whether the launch's own root may stand on a refused line of a gateway with no `--tools`, as it stands on the tool mode's. The example: 115 lines added and 21 taken out in `resumed_task.rs`; its state file gains `first` (the directory's real path and the start's `XDG_DATA_HOME`), which the real build's test of the state's form now states; a state of the earlier form is read as before. Local checks at `4b7aaf2e43`: `cargo fmt --check`, the comment-marker and tool-literal scripts, clippy with `-D warnings` on `portable-gateway`, `portable-conformance` and `daemon` with all targets and features, the whole `portable_gateway` lane (376 passed), `portable_build resumed` (5 passed), `cargo test -p portable-conformance`, the e2e package's typecheck and lint, the typed walk's unit tests (42 passed), the doc anchors: green.

**What the table leaves unestablished.** The daemon is the walk's fixture, so each row is the tip's gateway and task against it; `f1`, `f2`, `f3` and the row of another build I also ran by hand against the daemon of release 1's pinned build (`~/research/outside/h412/out/pinned-by-hand/`). No real cron and no systemd unit started a task: the environment and the working directory are the ones their manuals give. Another account was not run, so the rule of owner and mode on the data root was not met. A task under a name (`--principal`) was not run; h386 ran that. The prototype does not hold the principal, does not change a status, and leaves `b6`, `b7`, `b9`, `d5`, `e1` and `g1` as they are. Two runs a build, one host.

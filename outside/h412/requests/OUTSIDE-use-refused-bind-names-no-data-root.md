OUTSIDE use: a second start under another data root is refused with no root named, or bound with no refusal and told that its record is gone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, debug profile; the instrument `packages/e2e-tests/scripts/h412-second-start.ts` at `914d1654b8` on `eid-outside/eid-1/outside-h412-ergonomics`; records under `~/research/outside/h412/out/run1/` and `run2/`.

**What I did.** The typed walk's story in its four tellings (each order, a checkout's root and a directory with no repository), with the example `resumed_task` begun behind the decision in the person's shell, where `XDG_DATA_HOME` names the data root, as the README's own launch lines write it. Behind the correction and the second restart the task is started again as cron starts it: `HOME`, `LOGNAME`, `PATH=/usr/bin:/bin`, `SHELL`, the working directory the home, and no `XDG_DATA_HOME`, with the same state file, directory and gateway by their absolute paths (`TMPDIR=<dir> H412_OUT=<records> bun scripts/h412-second-start.ts "" "c"` from `packages/e2e-tests`).

**What I saw, word for word.** Three cases, each 8 of 8 (four tellings, two runs, equal in every cell).

(a) No daemon runs under the root that `HOME` gives (`c1`), or the variable names an empty directory (`c5`). Status 1:

```
{"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":946,"wait_us":780}
{"event":"input_ended"}
resumed_task: the Bind was refused; see the gateway's log
```

The same three lines, but for the times, are what the task prints where the root is the right one and its daemon was ended in order (`f1`, 8 of 8), and with `"cause":"dial_failed"` where the daemon was killed (`f2`, 8 of 8). So an operator who reads "see the gateway's log" finds one word, `discovery_failed`, for two different faults of his unit, and no path. The README's bullet for the word says "no daemon runs under this data root, or the root does not resolve: check `XDG_DATA_HOME`, start a daemon and bind again": the first act it names is the right one here, and the second one, done under the supervisor's environment, would be a daemon on the other root, which I did not run.

(b) A daemon does run under the root that `HOME` gives, as where a harness was once started with no variable (`c7`; a second fixture daemon under `<home>/.local/share`). Status 1:

```
{"event":"answered","request_id":"c1","outcome":"bound","duration_us":8610,"wait_us":823,"data_root":"<home>/.local/share"}
{"event":"answered","request_id":"c2","outcome":"missing","duration_us":1412,"wait_us":39}
resumed_task: the record is gone or marked outdated; finding again
{"event":"answered","request_id":"c3","outcome":"complete","duration_us":1139,"wait_us":27}
{"event":"input_ended"}
resumed_task: the Find named no result
```

This is the README's sentence "one that leaves it out is served by the default root with no refusal" met from the host's side: the log does name the root here, and the task's two lines say that the record is gone and that nothing matches, while the correction stands in the store that the first start read.

(c) The variable is set and is no absolute path (`c4` `data`, `c6` empty). Status 1, and here the gateway does say it, in a plain line ahead of the same refusal:

```
eidnara-host gateway: no data directory (XDG_DATA_HOME="data" is not an absolute path; a harness given this value goes by $HOME/.local/share), so Bind answers daemon_unreachable
```

**The contrast inside one program.** #2557 put `data_root` "on the line of a Bind that is answered `bound`, and on the tool mode's line of its launch, bound or refused" (its commit `d94eb3eb42`). I ran both forms of the gateway under one empty root:

```
$ eidnara-host gateway --tools '<bind>' < /dev/null        (status 3)
{"event":"answered","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":917,"wait_us":0,"mapped":false,"data_root":"/data/tsw/tmp/h412.3Lvk/probe/data"}
$ echo '{"bind":{...}}' | eidnara-host gateway             (status 0)
{"request_id":"b-1","refusal":"daemon_unreachable"}
{"event":"answered","request_id":"b-1","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":825,"wait_us":734}
```

The refusal whose usual cause is the root is the one line of the plain gateway that leaves the root out. `eidnara-host status` under the same environment does name it (`"state":"stopped","reason":"not_running","remediation":"run_daemon_start",...,"data_root":"<home>/.local/share"`), so the way is there for a person who thinks of running it under the supervisor's environment; neither the task's line nor the log's sends him to it.

**Where it stands in the code.** `crates/portable-gateway/src/serve.rs` line 173: `line.data_root = root.filter(|_| answered.outcome == "bound");`. `README.md` line 772 ("read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line") and line 1112 (the bullet on `discovery_failed`). `crates/portable-conformance/examples/resumed_task.rs` line 265 for the sentence of (b).

**What I would change.** (1) The plain gateway names `data_root` on a Bind refused with `daemon_unreachable` as well, as its tool mode does at its launch: one condition in `serve.rs`, one clause in the README's sentence on the log. I am prototyping it on my branch with the table behind it. (2) The README's bullet on `discovery_failed` says to read the root first (in that line, or by `eidnara-host status` under the same environment) and to start a daemon only where the root is the one that was meant. (3) For (b), the example keeps the data root's variable of its first start beside the pair and, behind a `missing` under another one, ends with 1 and says that the root's variable differs; see `OUTSIDE-use-second-start-other-directory-prints-old-decision.md`, whose second change this is.

**For and against the statement.** For: with the variable written into the launch line, cron's environment, `/` as the working directory, a trailing slash on the root and a root named through a link all print the correction, told `changed` (`a1`, `a2`, `c2`, `c3`, 8 of 8 each). Against: (a), (b) and (c), 40 of 40 starts with status 1 and no result, in 16 of which, (a), no line names the root that was read.

**What this leaves unestablished.** The daemons are the walk's fixture; the gateway and the task are the tip's programs. That a real daemon gives the same two words I checked by hand on the pinned build of release 1 alone (`~/research/outside/h412/out/pinned-by-hand/`): stopped by `host stop`, both the pinned gateway and the tip's answer `daemon_unreachable` with `discovery_failed`. Two runs, one host.

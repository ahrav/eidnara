OUTSIDE explore: a side observation of the paced runs: an OpenCode session opened behind one that was ended about 1.5 s into its life waited 57 to 62 s in OpenCode's own dependency install

## What I need

Nothing. This is an outside seat's finding for the lead. It lies beside my bet, so I followed it as far as one kept log and no further.

## What I have

Seat outside-h437-fields (explore, fields), host x86_64, default branch at `9946d526c0`, release build of `direct_host_fixture`, OpenCode 1.19.6, the repository's scripted model, driver and runner of `eid-outside/eid-1/outside-h437-fields`. The runs are my own paced runs (`--wait paced --pace-ms 0`), in which the driver ends a session at once behind its last turn.

**What I saw.** The aged project of my workflow opens with a session of two turns. At a pace of 0 ms that session is closed about 1.5 s behind its first prompt, and the next `openSession` of the arm then took about a minute in 6 of 8 runs, where it takes 3.3 s:

```
$ for r in lp0 lp0b lp0c lq0 ly0 ld2p0 lg5000 lk0; do jq -r --arg r $r '[.steps[] | select(.arm == "invented-harness-aged-eidnara" and .step == "openSession")][1] | [$r, (.t1 - .t0 | floor)] | @tsv' $S/$r/lag.json; done
lp0	60811
lp0b	61372
lp0c	3252
lq0	61264
ly0	3255
ld2p0	62004
lg5000	56861
lk0	60989
```

`lg5000` waited 5 s between the close and the open and then 56.9 s, so the minute runs from about the close of the first session, not from the open of the second. No other open of any arm took longer than 3.5 s: not the later opens of the same arms, not the fresh project (whose first session has seven turns), not the arms of `none` and `keyed`, not the settled runs, not Pi. The first paced run of the repository's invented workflow showed the same once in three runs on its aged project, whose first session also has two turns (61 s between that session's last turn and the next session's first; I kept no steps of that run).

**Where the minute goes.** I kept the arm's directory of one run (`--keep-arms`, `lk0`). OpenCode's own log of the aged arm, `home/data/opencode/log/opencode.log`, kept as `~/research/outside/h437/lk0/aged-opencode.log`; the first process is `run=2abb7b39`, the second `run=3029bea8`:

```
timestamp=2026-12-31T13:31:39.235Z level=INFO run=2abb7b39 message="creating instance" directory=.../lk0/run/arms/0-a23043ed/work
timestamp=2026-12-31T13:31:39.419Z level=WARN run=2abb7b39 message="background dependency install failed" dir=.../home/config/opencode error="Cause([Fail(NpmInstallFailedError (cause: Error: request to https://registry.npmjs.org/@opencode-ai%2fplugin failed: cache mode is 'only-if-cached' but no cached response is available.))])"
timestamp=2026-12-31T13:31:39.633Z level=INFO run=2abb7b39 message=created id=ses_d33b36f0effeou8D3SrWNHNcfH ...
timestamp=2026-12-31T13:31:44.158Z level=INFO run=3029bea8 message="creating instance" directory=.../lk0/run/arms/0-a23043ed/work
timestamp=2026-12-31T13:32:41.582Z level=WARN run=3029bea8 message="background dependency install failed" dir=.../home/config error="Cause([Fail(NpmInstallFailedError (cause: Error: request to https://registry.npmjs.org/@opencode-ai%2fplugin failed: cache mode is 'only-if-cached' but no cached response is available.))])"
timestamp=2026-12-31T13:32:42.186Z level=INFO run=3029bea8 message=created id=ses_d33b27ab5ffeQvi5iZgD3wt8dG ...
```

In the first process the install, which the driver's `npm_config_offline` makes fail, failed 0.18 s behind the instance's creation. In the second it failed 57.4 s behind it, with the same words, and the session was created 0.6 s later. The three later processes of the arm failed in 0.2 s again. The plugin's own log of the second process begins at 13:32:42.157 (`fact configuration`), 0.6 s behind the install's failure, so the wait is OpenCode's and lies ahead of anything that the plugin writes in that process.

**What I do not know.** Why the second install waited. What I can say is when: only behind a session that was ended within about 1.5 s of its first prompt, only in arms that load the plugin, and for about a minute counted from that end. In those arms the plugin starts a private OpenCode project for its extraction under the temporary directory behind the session's first turn (`eidnara-capture-` in `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts`; the log's `creating instance directory=/data/tsw/tmp/eidnara-capture-ljjdvj` 0.7 s behind the second session's creation), which is about the moment at which the driver ended the first session; whether an install of that second instance was under way and left something that the next process waited for, I did not find out. The eight private directories of that run's nine sessions still stood in the temporary directory behind the run, 20 KB each, with `opencode.json` and an empty `.git`, and no text of a message in them; the plugin sweeps such leftovers from a later process (`sweepLeftovers`, `LEFTOVER_MS`). I removed those eight by their names.

**What it is worth.** For the comparison: a paced run's arms do not live equal times (a minute more in some), which moves no score that I read, since the driver's clock for a task starts at its prompt. For a person: one who leaves OpenCode within about a second and a half of the first message of a first session and starts it again at once may wait about a minute for the session; I did not try that by hand, and the driver ends `opencode serve` with a signal, which a person at the terminal does not. For the driver as it stands on the default branch: it never meets the case, since it waits at least 1.27 s behind a session's first turn before it does anything else.

**What I would do with it.** One line for whoever next shortens a session in a driver or a test: a session of OpenCode with the plugin that is ended inside its first second and a half can cost the next one a minute. Region: `OpencodeArm.closeSession` and `openSession` in `packages/e2e-tests/src/ab-eval/arms.ts`, OpenCode's background install under an offline npm; approach: keep an arm's directory and read OpenCode's log around the gap; numbers: 6 of 8 runs, 56.9 to 62.0 s against 3.3 s.

**Later runs.** Two more paced runs at 0 ms behind this request waited as well (`ls0`, alone on the host, 61,100 ms; `lsr0` 61,414 ms), so the count is 8 of 10 runs. One run with Eidnara installed and its memory off (`loff0`, means `eidnara_off`) did not: the same open took 3.3 s there, which fits the reading that the wait hangs on the plugin's extraction, since with memory off the plugin starts none; it is one run.

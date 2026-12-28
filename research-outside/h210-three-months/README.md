# Seat h210's rig and evidence: "I have not touched this project for three months"

Outside seat `outside-use-usability` h210 of campaign eid-1, 28 December 2026. These files drove and recorded the runs
behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its evidence: no ticket lands them,
and they change no code of the product. The product was a build of the default branch at `61e637ee4`, made and
packed by the README's Install steps (`rig/build-tip.sh`), with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and
Bun 1.3.14 on x86_64 Linux. This branch is cut from where the seat's checkout stood (`ec3143933`) for the seat's
files alone.

## What stands where

- `rig/clock.c`: the seat's clock. A preloaded library for the seat's own processes: it moves the wall clock a
  process reads (`clock_gettime` of the realtime clocks, `gettimeofday`, `time`) by the seconds that stand in one
  file, and puts itself back into the environment of every child at each exec, since the product starts its daemon
  with an environment of three names. The machine's clock, the monotonic clocks and the product's files are not
  touched. `day N` (in `rig/env.sh`) sets the clock N days back. The project was laid under it; the return ran on the
  real clock with no preload.
- `rig/proxy.ts` (Bun): the seat's own proxy and scripted model, after seat h206's. A CONNECT proxy on
  `127.0.0.1:18210`; Bedrock's public host is answered locally over TLS (a certificate of the seat's own, made with
  `openssl` under the seat's clock so that it holds from July 2026) by the repository's `BedrockPeer` with the seat's
  script; every other host gets 403. The script answers a turn with "Understood.", answers capture by quoting the
  sentences of `rig/rules.tsv` (`rig/script.json` is made from it; `captureFails` makes capture answer with a
  sentence in place of JSON), and for these typed forms calls a tool: `Search your memory for: …`
  (`eidnara_search`), `Open the file <path> …` (`read`), `Write the note: …` and `Show your notes.`
  (`eidnara_note`), `Keep this to-do list: a; b; c` (`todowrite`), `Record the rejected approach: trigger | strategy |
  reason`, `Get the memory: <id>` and `Archive the memory: <id>` (`eidnara_memory`), `Run the project check as my rules say.` (`bash`, with the
  command of the first rule of the request that gives one).
- `rig/env.sh`, `rig/drv.sh`: one user (`env -i` with a `HOME`, data home, configuration home and temp dir of its own,
  the repository's fixture key for Bedrock, the proxy variables, a tmux server on its own socket) and the driver that
  types into a harness's terminal and reads the proxy's log (`block N`, `held N`). `rig/env2.sh`: the same for the
  second, small project and its copies; `rig/env3.sh`: the same with an install directory of its own, for the
  third project, which was laid with the release `eidnara-2026.12.27` (`9bf1e8da9`, built by the same steps in a
  second clone) and opened again behind the README's update steps to the tip.
- `shots/typed.log`: every line typed into a harness, with its second and, in square brackets, the seconds the
  seat's clock stood back at that moment (0 on the real clock). `shots/*.txt`: what each terminal showed.
- `runs/`: what each surface said, by task (`t0` before any session, `t1` to `t8`, `lab2-*` and `labX-*` the second project,
  `lab3-*` the third), the
  `<project-memory>` block of the requests the findings cite, the two snapshots of the stores' row counts
  (`snap-d92-before-leaving.txt`, `snap-d0-after-first-sessions.txt`), and the read-only queries behind the counts
  (`t2-what-ran-out.txt`, `t6-use-outcomes.txt`).
- `proxy/connects.jsonl`: every CONNECT with its verdict. `proxy/model-requests.digest.jsonl`: every model request,
  cut. `proxy/tool-results.jsonl`: each scripted tool call and each tool result that a harness sent back.
- `requests/`: the seat's requests to the lead as filed.

## The made-up projects

`saltmarsh`: a tide table service; one commit of "Ines Marlow" on the day the clock read 31 July 2026, then four of
"Tomas Reel" dated 12 October to 5 December (rename `engine/` to `solver-core/`, move `fixtures/` to `testdata/`,
delete `docs/STYLE.md`, replace `tools/check.sh` by `make verify`). 60 rules, ten corrections, five rejected
approaches, notes, two to-do lists and 37 waiting typed lines were laid on six days of the seat's clock (150, 148,
146, 120, 100 and 92 days back). `kelp`: one commit, two rules, six waiting typed lines, laid 92 days back; its data
root's `context` directory was copied eight times while stopped (copies a to h; `labX-*` are the timer runs on
copies e and f, with a second made-up project `other`). `reef`: two commits, six rules, one rejected
approach, one note, a to-do list and four waiting typed lines, laid 92 days back with the older release. `dune`:
two commits, three rules and four waiting typed lines laid in OpenCode 92 days back (`lab4-*`, two copies).

## Limits

One run on one host, each cell once. The model is a script: the files show what reached a request and what each
surface said, not what an agent did with it. The paths in these files are the seat's scratch paths. A file's birth
time cannot be set back, so the product called the checkout "made today" at the return.

OUTSIDE explore: an erased memory is sent to the model again from the OpenCode plugin's retained block whenever a pass fails behind the erase: with the daemon away (2 of 2 runs) and on a damaged Memory Store (4 of 4 requests, with no end); the README names one case of the three, and Pi sends none

## What I need

Nothing. This is an outside seat's finding for the lead: the row of the table that the plugins' own retained forms had left open (`OUTSIDE-explore-table-3.md`, table D holds only what they keep on disk).

## What I have

Seat h268 (explore, system), host x86_64, tip `bdfe76a8f`, release build, the tree's fixture host, real Pi 1.10.0 and OpenCode 1.19.6, a scripted model; 29 December 2026, 17:02 to 17:07 UTC. Labs `ret1`, `ret3` (the same twice) and `ret2`; step `lab/steps/ret10-retained.ts`; `evidence/retained/` holds each step's answer, each plugin's own lines, and `evidence/model-requests/ret*.jsonl.gz` every request whole.

**The run.** On a copy of the week's root a new Pi session and a new OpenCode session of project A each asked one question (pass 1). Rule 10 ("Always send the wexlaby report through the irrowane relay.") was erased while both stayed open: `eidnara-host workspace erase-record ... --key mem_481d00e2e3950c2bd4b39cbe5260dced` answered `pending` with `search_projection`, then, behind `search rebuild`, `{"joined":[],"state":"done"}`, exit 0. Each session asked again (pass 2). Rule 25 ("Always send the travolux report through the xanthuvel relay.", `mem_329c7f7dc69f62f29f3b9b573af707e3`) was erased the same way, `done`. Then:

- `ret1`, `ret3`: the daemon was ended by its own shutdown, each session asked again with no daemon (pass 3), the daemon was started again on the same root, each asked twice more (passes 4, 5).
- `ret2`: the daemon was ended, every leaf page of the Memory Store's `cache_state` was overwritten (`lab/muts/m15.sh`, 4 pages), the daemon was started again, and each session asked four times (passes 4 to 7).

**What each request held** (the scripted model's log, the first request of each pass; "in" is the rule's line inside `<project-memory>`):

| pass | Pi: rule 10 / rule 25 / a live rule | OpenCode: rule 10 / rule 25 / a live rule |
|---|---|---|
| 1, before any erase | in / in / in | in / in / in |
| 2, rule 10 erased | out / in / in | out / in / in |
| 3, rule 25 erased, the daemon away (`ret1`, `ret3`) | out / out / out | out / **in** / in |
| 4 and 5, the daemon back (`ret1`, `ret3`) | out / out / in | out / out / in |
| 4, 5, 6, 7, the daemon back on the damaged store (`ret2`) | out / out / out | out / **in** / in, four times |

In OpenCode's pass 3 and in all four of `ret2` the request's block held, word for word, `mem_329c7f7dc69f62f29f3b9b573af707e3: User stated: Always send the travolux report through the xanthuvel relay.`, the memory whose erase had answered `done` before the daemon went away.

**Why, in the plugins' own lines.** OpenCode (`ret2`, passes 4 and 5): `rust transform failed; serving the last applied output with the messages appended since: store: store: storage backend: database disk image is malformed (transform_failed)` and `rust pass: decision=error reason=none served_from=last_applied`; passes 6 and 7: `decision=declined:discovery_declined ... served_from=last_applied`. In `ret1`: `serving the last applied output with the messages appended since: daemon connection backoff active for another 982 ms`. Pi, the same passes: `rust transform failed; serving the input unchanged` and `served_from=raw`. The code says why OpenCode does it (`packages/opencode-plugin/src/hooks/context/transform-session-client.ts`, `serveLastApplied`: "Without native compaction a raw fail-open can overflow the provider window, so a failed pass declared at the retained basis republishes the applied output followed by the window messages after the acknowledged prefix"). The applied output's first message is the block as it was composed at the last pass that succeeded.

**What the documents say.** The README's section on erasing one memory has one sentence on it: "An open OpenCode session that Eidnara refuses goes on sending the block that it has, with the erased words in it, until you close OpenCode or leave that session." A refused session is one of three ways for a pass to fail. The other two are not named, and neither needs a refusal: a daemon that is away at the session's next request (an update's `eidnara daemon stop`, a daemon that is still starting), and a Memory Store that the pass cannot read (`OUTSIDE-explore-memory-store-is-not-looked-at.md`: nothing looks at the store at its open, so that state does not end by itself). In `ret2` nothing ended it: four requests of four, and the session would go on.

**What the person is told.** Pi showed "This request went out without the project's memory: Eidnara's daemon is not up yet." and, when it was back, "Eidnara's daemon is up: this request carries the project's memory again." (`ret1`, `ret3`); in `ret2` Pi showed no notice in four bare requests (two failed passes, then two declined). My driver does not record OpenCode's notices.

**What I would change.** A failed pass cannot know whether a line of the block still stands: an erase, a stale mark, a reject or a correction may lie between the last pass that succeeded and this one. So the retained output should be served without its `<project-memory>` part where the pass failed (Pi already sends none), keeping the history part that the fail-open exists for; or the daemon's answer to an erase should reach the plugins of open sessions, so that they drop what they retain. And the README's sentence should name the pass that fails, of which the refused session is one case. I built neither; the run above is what the idea rests on.

**Limits.** Three runs, one session a harness; the lab's user file names the daemon by `host.connection_file`, so no plugin started a daemon of its own while it was away: on a standard installation the OpenCode plugin starts the daemon when it finds none, and the window of pass 3 is the time of that start. The damaged store of `ret2` is made by hand. I did not try a stale mark, a reject or a correction in the erase's place, a session that Eidnara refuses (the README's own case), or how long the retained output lives in an idle OpenCode.

OUTSIDE explore: result table, part 1 of 3: every run of capture through the harness's hooks

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h374 (explore, system; for the source's statement O5.2), host x86_64 (`uname -m`), 21:34 UTC on 30 December 2026
onward. Default branch read at `225fe36e0c`. Build A: the head of the open branch
`eid/eid-1/2167-gateway-serves-capture`, `cd8a1ac191`, `eidnara-host` `sha256:
fcc0fa4f4e30f43ad08138868f4c7b5468eeb1b082e960f1fb70e8e8f7c8f41a`. Build T: the default branch's tip (the product's
sources at `225fe36e0c`), `sha256: dac198c9c02db0dfbe6dcc45eac9a7f09c5f8d3288a5bcfbe6e125e9e90df4b7`. Both built and
installed by the README's Install block, each daemon under a data root and a configuration directory of the seat's
own. Claude Code 2.1.358, Pi 1.12.0, Node.js 24.24.0, Bun 1.3.14. Every model is a script on this host
(`rig/peer.ts`); no provider, no login. Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/`: a cell's
records are `records/hooklog/<cell>.jsonl` (what the hook was handed and did), `records/cc/<cell>.out` (what the run
printed) and the requests in `records/peer-logs-cited.tar.gz`. Each cell ran once unless a row says otherwise.

| # | Cell | Build | What I did | What I saw | For O5.2 |
| --- | --- | --- | --- | --- | --- |
| 1 | `base-0` | A | `claude -p "Say hello."`, no hook registered | `Noted.`, exit 0; one model call of 50,236 bytes | the control |
| 2 | `cap-1` | A | a rule of two sentences typed; the hook hands it in at `UserPromptSubmit` and asks the work at `Stop` | event 470 bytes; `offer` `accepted` (`by: user`, 110 bytes); one piece (`system` 11,043 bytes, `prompt` 189), run by `claude -p --bare`, `taken`; two records `User stated: …`, no label; model calls: 1 of the session, 1 of the capture | for: automatic capture on its own in the README's third harness |
| 3 | `tip-cap-1` | T | the same hook and line on the default branch's build | Bind's capability of `memory`: `["find","read"]`; `offer` `denied`, `work` `denied`; Find `"results":[]` | not met at the tip: no capture for a host that is no plugin |
| 4 | `cap-2-question` | A | "What is the time?" | handed in (17 bytes); one piece that lists the two stored rules as `existing_memories` with `"user_statement":true`; output with no memory, `taken`; nothing stored | |
| 5 | `cap-3-assistant` | A | the model says a marked sentence; the hook hands the `Stop` event's `last_assistant_message` in as `by: assistant` | `Assistant reported: The staging bucket of this project is called h374foxtrot.`, label `inferred` | the product's rule on the author held |
| 6 | `cap-4-piped` | A | the prompt on standard input alone | `User stated: The nightly job of this project is called h374golf.` | |
| 7 | `cap-5-piped-doc` | A | a typed argument and a document on standard input | `prompt` is one string of both (146 bytes); `User stated: Always upload through the endpoint h374hotel.`, no label: a sentence of the document | against the host's `by: user`: it cannot be said |
| 8 | `cap-6-slash` | A | `/ship now`; the command file holds a marked sentence | the hook was handed `/ship now` (event 369 bytes); the model was sent the file's sentence; nothing stored | the expansion never reaches the hook |
| 9 | `cap-7-subagent` | A | the model starts a background subagent that says a marked sentence | two submits: the typed line (event 487 bytes) and a `<task-notification>` block that the harness wrote (1,092 bytes), which its own model is told is "NOT USER INPUT"; both handed in `by: user`, `accepted`; record `Relayed text: <result>The deploy key lives in h374kilo.</result>`, `inferred` | the daemon's settling of the speaker held |
| 10 | first form of 9 (`records/runaway/`) | A | the seat's script answered each notice with the same call | 371 submits in one session, 370 of them notices; 371 `accepted`, 371 pieces; one `PreCompact` with `"trigger":"auto"` | each notice is a submit, and a piece of work |
| 11 | `cap-13-notice-inner` | A | as 9, the extractor quoting the sentence without its tags | `Relayed text: The signing key lives in h374sierra.`, `inferred` | as 9 |
| 12 | `cap-19-notice-guard`, `cap-20-origin` | A | the hook's guard `source`; the session file's word on the prompt | the notice `"passed_over":"source"`; `{"h374kilo2":0}`; at the submit `"no entry yet"`, at `Stop` `{"promptSource":"sdk"}` for the typed line and `{"promptSource":"system","kind":"task-notification"}` for the notice | |
| 13 | `cap-8a-inner-guard` | A | the run that does the work started without `--bare` | its four events reach the hook and are passed over; the run takes 282 ms in place of about 121 | |
| 14 | `cap-8b-inner-noguard` | A | the same with the hook's guard off | the leased prompt (1,237 bytes: the stored rules and the user's part) handed in as `by: user`, `accepted`; it waits under the inner run's session | a must-not of the host |
| 15 | `cap-9-switch-off`, `-on` | A | the user's file with `"auto_capture": false`, then `true` | off: `offer` `denied`, `work` `denied`, no model call, nothing stored; on: `accepted`, `User stated: … h374november.` | capture has its own switch, read at each call |
| 16 | `cap-10-continue` | A | a second prompt by `--continue` | the same `session_id`, a new `prompt_id`; two records | |
| 17 | `cap-12-again` | A | a stored sentence typed again in a new session | the output names it again; one record still, the same key at revision 1 | |
| 18 | `cap-14-batch` | A | five messages of one session, `work` asked once | one piece of 5 sources, `prompt` 13,664 bytes; five records | |
| 19 | `cap-11a-left` | A | a session ends before any `work`; another session then works | Find for the first session's rule: `"results":[]`, `complete` | against, for a host that binds the harness's session id |
| 20 | `cap-11c-resumed` | A | the first session resumed by its id | one piece of two messages; `User stated: … h374quebec.` | |
| 21 | `cap-11b-left-fixed` | A | as 19 under one host session name for the project | found: the second session's `work` took the first one's part | |
| 22 | `cap-16-two` | A | two sessions at once; the first one's model takes 4 s | the second one's `work` answers `idle` 76 ms after its `offer`; `{"h374victor":1}`, `{"h374whiskey":0}` | against, as 19 |
| 23 | `cap-16b-two-fixed` | A | the same under one host session name | the first one's loop: `"pieces":["taken","taken","idle"]`; both found | |
| 24 | `cap-15-busy` | A | sixteen bindings held on the daemon | the hook's Bind `daemon_busy` after about 1 s; the run printed its answer, exit 0 after 5.3 s; the rule neither handed in nor stored | a typed rule lost with no word |
| 25 | `cap-17-busy-spool`, `cap-18-down-spool` | A | the hook's spool; then the daemon stopped (`daemon_unreachable` in 9 ms) and started | `"spooled":"cc:…"`, at the next submit `"from_spool":{"parts":1,"accepted":true}`; `User stated: … h374uniform.`, `… h374zulu.` | |
| 26 | `records/broken/` | A | a hook program that does not parse | the run printed its answer, exit 0; nothing handed in; standard error `SessionEnd hook […] failed:` | a sick hook costs the turn nothing and tells the model nothing |
| 27 | `fill-40`, `fill-300` | A | 340 rules, one headless run a rule, the work asked at each `Stop` | 340 pieces, each `taken`; `existing_memories` in the piece from 13 to 64 and level from the 64th stored memory on; `prompt` from 2,463 to 13,742 bytes, `system` 11,043 in each; at the scripted model the 300 capture requests of the second fill hold 8.0 MB (26,698 each) beside 15.1 MB for the sessions' own 300 turns | the cost of capture on the host's model, which O5.4 makes the host's |
| 28 | `time-1` | A | the wall time of one headless run under seven arms, 20 runs each, the arms turned each round | medians: no hook 198 and 196 ms (the same arm twice), hook that only writes its line 306, `offer` 328, `select` 324, work at `Stop` 471, selection and capture 483; no run failed | 22 ms a submit for the hand-in, 18 for the selection, over 108 for four hook processes |
| 29 | `read-v1` | A | the tool mode registered as the README's block gives it (`"versions":[1]`), a question that names a captured rule's word | `TOOL SAID: {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` | against the README's block beside a capturing host |
| 30 | `read-v2` | A | the same with `"versions":[1,2]`, principal `me` | `"results":[{"key":"mem_8f1b7be6b8e75c3a4d05357dfa862720","provenance":{"applies_to":"me","author":"me","scope":"principal"},"revision":1,"source":"memory"}]` | for: retrieval of what the hook captured, by the tool mode |
| 31 | `read-v2-other` | A | the same under the principal `you` | `"results":[]`, `complete` | |
| 32 | `eidnara-host workspace show` | A | the project of the capture cells | `{"memories":364,"kept_for_one_person":364,"state":"open",…}` behind the fills, `381` and `381` at the end | every capture through the contract is one principal's own |

The findings that these rows stand behind: `OUTSIDE-explore-hook-capture` and `-2` (rows 1 to 8, 13 to 18, 26, 28),
`OUTSIDE-explore-hook-not-typed` (7, 9 to 11, 14), `OUTSIDE-explore-hook-origin-in-session-file` (12),
`OUTSIDE-explore-capture-left-part` (19 to 25), `OUTSIDE-explore-capture-cost-curve` (18, 27),
`OUTSIDE-explore-capture-reader-version` (29 to 32). Row 3 is new in this table: it is the tip's side of the
comparison, run behind the first finding, whose limits said that the tip was not built for it.

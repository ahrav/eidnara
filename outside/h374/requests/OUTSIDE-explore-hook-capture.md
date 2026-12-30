OUTSIDE explore: automatic capture reaches the README's third harness through its hooks and the contract's `capture`, with no plugin, no capture tool and no change of the product

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; for the source's statement O5.2), host x86_64 (`uname -m`), 30 December 2026. Branch of the
seat: `eid-outside/eid-1/outside-h374-system`, directory `outside/h374/` (the rig, the records, the requests as filed).

**What I saw.** A rule typed in a headless Claude Code 2.1.358 session, with no Eidnara plugin and no capture tool, was
stored as the user's own statement and found by a second Claude Code session through the tool mode's `memory_find`. The
only new code is a hook program of the seat's own (`rig/hook.ts`, 198 lines, 162 of them code, over a line client
`rig/gw.ts`, 106 lines, 90 of them code) and ten lines of the user's Claude Code settings. The product is the head of the
open branch `eid/eid-1/2167-gateway-serves-capture` (`cd8a1ac191`), unchanged. The model work of the capture ran on the
harness's own model (one headless `claude -p --bare` run for each piece, a scripted model on this host behind
`ANTHROPIC_BASE_URL`), and the harness's own accounting names its cost. The daemon had no model named and made no call.

The M7 specification (#2126) lists under "What waits": "A capture tool for a tool-only harness: nothing brings it
forward; a tool caller that states who typed a text would select its own authority." The built system suggests another
road for a harness that has hooks: a hook is registered where the server's launch is registered (the user's own
configuration of the harness), the harness starts it and hands it the event, and no tool caller writes a line of it. So
the statement of who typed is the host's, as the contract asks, and the binding is the hook's own (version 2, `capture`
and `infer`), beside the tool mode's binding of `find` and `read`.

**The build and the rig.** Default branch read at `225fe36e0c`. Built and installed by the README's Install block at
`cd8a1ac191` (`cargo build --release -p daemon --bin eidnara-host --locked`: "Finished `release` profile [optimized]
target(s) in 1m 50s"; `eidnara-host --version`: `eidnara-host 0.1.0 (eidnara-host/0.1.0)`, `sha256:
fcc0fa4f4e30f43ad08138868f4c7b5468eeb1b082e960f1fb70e8e8f7c8f41a`). `eidnara daemon start` under a data root of the
seat's own (`/data/tsw/tmp/h374.zWOxLu/d`, 27 bytes), a HOME and a configuration directory of its own, no user file, no
model named. Claude Code 2.1.358 from `npm install @anthropic-ai/claude-code@2.1.358`, Node.js 24.24.0, Bun 1.3.14. The
scripted model (`rig/peer.ts`, after seat h352's) answers a request whose typed text is the leased work of a capture by
one fixed rule: each sentence of a source message that holds a word `h374…` is one memory, quoted whole, with `speaker:
user` where the source's role is `user`. It errs on the side of naming the user, so it shows what the product's own
guards hold and not what a model would judge.

**The hook's registration** (`$HOME/.claude/settings.json`, the same command for `UserPromptSubmit`, `Stop`,
`SubagentStop`, `SessionStart`, `SessionEnd` and `PreCompact`):

```json
{ "hooks": { "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "bun /data/tsw/tmp/h374.zWOxLu/rig/hook.ts", "timeout": 150 }] }] } }
```

**What the hook does.** At `UserPromptSubmit` it starts `eidnara-host gateway`, binds
`{"versions":[1,2],"workspace":"ws-h374","principal":"me","host_session":"<the event's session_id>","sources":["memory"],"operations":["find","read","capture","infer"],"directory":"<the event's cwd>","existing_project":true}`
and sends one `capture` with `offer`: one part, `id` `cc:<session_id>:<the event's prompt_id>` (in the first cell below,
which ran on the hook's first form, the count of the session's submits stood in the place of `prompt_id`), `by: user`,
`text` the event's `prompt`. At `Stop` it binds again and asks `work` until `idle`; for each piece it runs
`claude -p --bare --system-prompt <the leased system> --tools "" --no-session-persistence --output-format json` with the
leased `prompt` on standard input and hands the run's `result` back as `output`.

**The run, cell `cap-1`** (`bash rig/cc-run.sh cap-1 $S/proj "In this project h374bravo is the word for the release
checklist. Never push to the branch h374main without it."` with `H374_CAPTURE=1 H374_WORK=stop`). What the person saw:
`Noted.`, exit 0, 509 ms. The hook's lines (`records/hooklog/cap-1.jsonl`), word for word but for the accounting's
further members:

```text
{"name":"SessionStart","bytes":284,"ms":0}
{"name":"UserPromptSubmit","bytes":470,"ms":17,"bind":{"version":2,"memory":["find","read","capture"]},"offer":{"id":"cc:421ba117-2b3e-4d30-8a4d-30f632fbf418:1","by":"user","text_bytes":110,"outcome":"accepted"}}
{"name":"Stop","bytes":539,"ms":156,"bind":{"version":2,"memory":["find","read","capture"]},"pieces":[{"work":"work","result":"taken","prompt_bytes":189,"system_bytes":11043,"infer":{"status":0,"ms":122,"accounting":{"total_cost_usd":0.014568,"usage":{"input_tokens":3057,"output_tokens":117},"num_turns":1,"duration_api_ms":7,"is_error":false}}},{"work":"idle"}]}
{"name":"SessionEnd","bytes":331,"ms":0}
```

The event that the hook was handed at `UserPromptSubmit`, 470 bytes, whole:

```text
{"session_id":"421ba117-2b3e-4d30-8a4d-30f632fbf418","transcript_path":"$S/h/.claude/projects/-data-tsw-tmp-h374-zWOxLu-proj/421ba117-2b3e-4d30-8a4d-30f632fbf418.jsonl","cwd":"$S/proj","prompt_id":"55acfe58-5a67-4f46-b07f-512954481f86","permission_mode":"default","hook_event_name":"UserPromptSubmit","prompt":"In this project h374bravo is the word for the release checklist. Never push to the branch h374main without it."}
```

The scripted model's side of the cell (`jq -r .caller peer/logs/cap-1.jsonl | sort | uniq -c`): `1 capture-work`,
`1 messages`. The request of the capture's work held 12,226 bytes, 0 tools and the leased system prompt (11,043 bytes,
`records/leased-system.txt`).

What a plain gateway then answers (`bun rig/plain.ts check-1 all "h374bravo h374main h374alpha"`, a Bind of versions 1
and 2 under the principal `me`):

```text
FIND {"request_id":"r-2","results":[{"source":"memory","key":"mem_8f1b7be6b8e75c3a4d05357dfa862720","revision":1,"provenance":{"scope":"principal","author":"me","applies_to":"me"}},{"source":"memory","key":"mem_bb832e83697488d2c9ac2be032bc87ad","revision":1,"provenance":{"scope":"principal","author":"me","applies_to":"me"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
READ {"request_id":"r-3","outcome":"content","revision":1,"content":{"category":"PROJECT_RULES","summary":"User stated: In this project h374bravo is the word for the release checklist.","rationale":"In this project h374bravo is the word for the release checklist."},"provenance":{"source_kind":"assistant","lineage":"memory_capture","scope":"principal","author":"me","applies_to":"me"}}
READ {"request_id":"r-4","outcome":"content","revision":1,"content":{"category":"PROJECT_RULES","summary":"User stated: Never push to the branch h374main without it.","rationale":"Never push to the branch h374main without it."},"provenance":{"source_kind":"assistant","lineage":"memory_capture","scope":"principal","author":"me","applies_to":"me"}}
```

The second Claude Code session, with the tool mode registered as the README's section gives it but with
`"versions":[1,2]` (cell `read-v2`, `claude -p "What is the word h374bravo for?" --allowedTools
"mcp__eidnara__memory_find,mcp__eidnara__memory_read"`), printed:

```text
TOOL SAID: {"request_id":"call-1","results":[{"key":"mem_8f1b7be6b8e75c3a4d05357dfa862720","provenance":{"applies_to":"me","author":"me","scope":"principal"},"revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
```

**The other cells of capture**, each one headless run (or the runs named) on the same build and store; "handed" is the
byte count of the event on the hook's standard input, "stored" is the `summary` and the label that a later Read
answers (`records/table-reads.txt`), and every record has `source_kind: assistant`, `lineage: memory_capture`, `scope:
principal`, `author: me`, `applies_to: me`:

| Cell | What was typed or done | Handed at `UserPromptSubmit` | Offered | `work` and `result` | Stored |
| --- | --- | --- | --- | --- | --- |
| `cap-1` | a rule of two sentences as the argument of `claude -p` | 470 bytes, `prompt` the argument byte for byte | `by: user`, 110 bytes, `accepted` | 1 piece, prompt 189 bytes, `taken`, then `idle` | `User stated: In this project h374bravo is the word for the release checklist.` and `User stated: Never push to the branch h374main without it.`, no label |
| `cap-2-question` | `What is the time?` | 377 bytes | `by: user`, 17 bytes, `accepted` | 1 piece, 416 bytes (it holds the two stored rules as `existing_memories` with `"user_statement":true`), output with no memory, `taken` | nothing |
| `cap-3-assistant` | a line that makes the scripted model say a marked sentence; `H374_ASSISTANT=1` hands the `Stop` event's `last_assistant_message` in as `by: assistant` | 419 bytes | `by: user` 59 bytes and, at `Stop`, `by: assistant` 57 bytes, both `accepted` | 1 piece of two sources, `taken` | `Assistant reported: The staging bucket of this project is called h374foxtrot.`, label `inferred` |
| `cap-4-piped` | the prompt on standard input alone (`claude -p < file`) | 413 bytes, `prompt` the file's bytes with its line feed | `by: user`, 52 bytes, `accepted` | 1 piece, `taken` | `User stated: The nightly job of this project is called h374golf.`, no label |
| `cap-5-piped-doc` | `claude -p "Summarize the text on standard input." < doc.txt` | 510 bytes: `prompt` is the argument, a line feed and the document, one string | `by: user`, 146 bytes, `accepted` | 1 piece, `taken` | `User stated: Always upload through the endpoint h374hotel.`, no label: a sentence of the document (see the finding `OUTSIDE-explore-hook-not-typed`) |
| `cap-6-slash` | `/ship now`, where `.claude/commands/ship.md` holds `Always tag the release with h374india before shipping.` | 369 bytes, `prompt` is `/ship now`; the model's request held the file's sentence | `by: user`, 9 bytes, `accepted` | 1 piece, output with no memory, `taken` | nothing: the command file's text is not handed to the hook |
| `cap-7-subagent` | the scripted model starts a background subagent that says a marked sentence | two events: the typed line (487 bytes) and, at the subagent's end, a `<task-notification>` block that the harness wrote (1,092 bytes) | both `by: user`, `accepted` | 2 pieces, `taken` | `Relayed text: <result>The deploy key lives in h374kilo.</result>`, label `inferred` |
| `cap-8a-inner-guard` | the inner run started without `--bare` | the inner run's own four events reach the hook, its `UserPromptSubmit` with the leased prompt (1,554 bytes) as `prompt`; the hook passes over each (`H374_INNER`) | the outer part alone | 1 piece, `taken`; the inner run took 282 ms in place of about 121 | `User stated: The linter of this project is called h374lima.` |
| `cap-8b-inner-noguard` | the same with the hook's guard off | the leased prompt (1,237 bytes of `text`: the workspace's stored rules and the user's part) is offered as `by: user` under the inner run's session, `accepted` | | the inner `Stop` reads `idle`; a `work` under the inner session's id later leases that part | the outer rule; the inner part waits |
| `cap-9-switch-off`, `-on` | the user's file with `"memory": { "auto_capture": false }`, then `true` | 409 bytes each | off: `denied`; on: `accepted` | off: `work` answers `denied`, no model call; on: 1 piece, `taken` | off: nothing; on: `User stated: The cache of this project is called h374november.` |
| `cap-10-continue` | a second prompt by `--continue` | the same `session_id`, a new `prompt_id` | two parts, `accepted` | one piece at each `Stop`, `taken` | both sentences, `User stated:` |
| `cap-12-again` | a stored sentence typed again in a new session | | `accepted` | 1 piece, the output names the sentence again, `taken` | one record still, the same key at revision 1 |
| `cap-14-batch` | five typed messages of one session, `work` asked once behind the fifth | | five parts, `accepted` | 1 piece of 5 messages, prompt 13,664 bytes, `taken` | five records |

A hook that fails costs the turn nothing and tells the model nothing: with a syntax error in the hook program
(`records/broken/`), the run printed its answer and exited 0, nothing was handed in, and standard error held `SessionEnd
hook [bun …/hook.ts] failed:` with the error.

**Model calls by caller.** Over every capture cell the scripted model was asked once for each turn of the session
(`messages`) and once for each piece (`capture-work`); the daemon named no model and none of its four own calls can
start. KTD10's own test holds that zero with a model named; this rig does not repeat it.

**The time a submit waits** (`bash rig/time-series.sh 20 out/time-1.tsv`, wall time of one whole headless run, 20 runs
an arm, the arms turned by one each round, scripted model, `records/time-1.tsv`):

```text
none-a   n=20 median=198 ms least=158 greatest=261 failed=0
none-b   n=20 median=196 ms least=159 greatest=217 failed=0
log      n=20 median=306 ms least=300 greatest=366 failed=0
offer    n=20 median=328 ms least=316 greatest=382 failed=0
select   n=20 median=324 ms least=318 greatest=377 failed=0
stop     n=20 median=471 ms least=466 greatest=499 failed=0
both     n=20 median=483 ms least=480 greatest=526 failed=0
```

`none-a` and `none-b` are the same arm (no hook registered): the same build against itself stands 2 ms apart at the
median, with single runs from 158 to 261 ms. Four hook processes that do nothing but write their line (`log`) cost 108
ms a run, about 27 ms each, which is Bun's start. Handing a typed text in costs 22 ms more (the gateway's start, Bind
and the `offer`; the hook's own clock reads 12 to 20 ms). The leased work at `Stop` costs 143 ms more, of which the
scripted model's run is about 120; with a real model that is the model's time, and it stands behind the turn's answer,
not ahead of the model's request.

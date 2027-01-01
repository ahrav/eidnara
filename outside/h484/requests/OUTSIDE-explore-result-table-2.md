OUTSIDE explore: result table, part 2 of 2 (four harnesses, the must-nots, the checks)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h484 (explore, fields; for the source's statement O5.2). Host x86_64. Branch `eid-outside/eid-1/outside-h484-fields`. Part 1 holds the tip and the prototype against its daemons. Every harness ran headless, with a home of its own, behind a scripted model on this host; the server stood behind a recorder (`rig/wired-host.sh`), so `wire*/in.jsonl` holds every line a harness sent it. `out/wire-methods-by-cell.txt` lists the methods of each of 45 cells.

**F. Four harnesses with the prototype's server registered.**

| # | harness | what I did | what I saw | count |
| --- | --- | --- | --- | --- |
| F1 | Claude Code 2.1.358 | one session | `initialize` offers `roots`, `elicitation`; then `tools/list`, `prompts/list` | `prompts/list` in every session |
| F2 | Claude Code | `claude -p '/mcp__eidnara__remember "Run the unit tests before every commit (elderfen)."'` | `prompts/get` with the words as `text`; the model's request holds `<command-name>/mcp__eidnara__remember</command-name>` and the prompt's message | 1 record, `mem_db6a2071ade972c4adbd73ef9633e499` |
| F3 | Claude Code | the same without quotes | `{"text":"Run"}`; on the head: `ProtocolError: Not recorded: the statement is one word. […] put the statement in quotes`, exit 1 | first word alone; 0 records, 0 model requests |
| F4 | Claude Code | a later session asks; `/mcp__eidnara__mark_stale <key> 1`; asks again | no label; `{"key":"…","revision":"1"}`, marked; `"label":"outdated"` | 3 of 3 |
| F5 | Claude Code | the scripted model calls the harness's `Skill` tool with the prompt's name in 4 spellings, once behind the person's own use, once for `mark_stale` | `<tool_use_error>Unknown skill: …</tool_use_error>` | 6 of 6; `prompts/get` at the server: 0 |
| F6 | Claude Code | with `--allowedTools Bash`, the model runs one command that starts a server itself and writes `prompts/get` to it; the same without `Bash` allowed | stored "User stated: The agent wrote this through a shell and not the person (elderfen-shell).", approved; `This command requires approval` | 1 of 1 with a shell; 0 of 1 without |
| F7 | Claude Code, head build | F2, F4 again (`out/cc/p5c1…p5c5`) | the key's Find reads `"provenance":{"applies_to":"me","author":"me","scope":"principal"}`; behind the mark `"label":"outdated"` | 4 of 4 |
| F8 | Gemini CLI 0.74.1 | one session | `initialize` offers `roots`; `prompts/list`, `tools/list` | |
| F9 | Gemini CLI | `/remember "…"`, `/remember --text="…"`, `/remember` and the words bare | `prompts/get` with the whole words each time | 3 of 3 |
| F10 | Gemini CLI | `/mark_stale <key> 1`, `/mark_stale --key=… --revision=1` | `{"key":"…","revision":"1"}`; marked | 2 of 2 |
| F11 | Gemini CLI | the tools its model is given | 10, none that runs a command of the client's | |
| F12 | OpenCode 1.19.6, no plugin | a plain run; `opencode run --command eidnara:remember -- "…"` | `initialize` offers `roots`; no `prompts/list` in a plain run; with the command, `prompts/list` and `{"method":"prompts/get","params":{"name":"remember","arguments":{"text":"$1"}},…}` | the person's words at the server: 0 bytes |
| F13 | OpenCode, build of the second commit, a workspace of its own | the same command | stored `User stated: $1`, approved; the model was sent the person's words and "It is recorded as my own statement […] under the key `mem_0173e223cee1d12621b5ef46bfedf44a`" | 1 false sentence, 1 record of a placeholder |
| F14 | OpenCode, head | the same command | `{"code":-32602,"message":"Nothing was recorded or marked: this client sent a placeholder in the place of your words. […]"}`; the person is shown none of it, the model gets the words as a message, exit 0 | 0 records |
| F15 | OpenCode | the model calls its `skill` tool with `eidnara:remember`, `remember` | `Skill "eidnara:remember" not found. Available skills: customize-opencode` | 2 of 2; `prompts/get`: 0 |
| F16 | OpenCode | `opencode run --command eidnara:mark_stale -- <key> 1` | `Error: Unexpected error`, `t.includes is not a function`: the client's own fault with a number behind `--`, which the README names | no line reached the server |
| F17 | Codex CLI 0.180.0 | three runs, two with `/remember "…"` and `/mcp__eidnara__remember "…"` typed | `initialize` at revision `2025-06-18` offers `elicitation`; `tools/list`, `tools/call`; the typed lines go to the model as text | `prompts/list`: 0 of 3; `prompts/get`: 0 |
| F18 | all four | client capabilities at `initialize` | `elicitation`: Claude Code, Codex; `sampling`: none | 2 of 4; 0 of 4 |

**G. Must-nots of the prompt, at the head unless a row says otherwise** (`out/p5-*.txt`, `out/p4-*.txt`; rows run at the fourth commit and again at the sixth with other markers, with equal answers).

| # | the prototype must not | what I saw | held |
| --- | --- | --- | --- |
| G1 | let a tool call reach the person's road | `Unknown tool`, 2 of 2; a session's block unchanged behind it | yes |
| G2 | let the model's `write` change the statement | `record_protected`, 2 of 2 | yes |
| G3 | let the model take the statement's identity first | two keys | yes |
| G4 | list a prompt on a binding that cannot write | tools alone, `Method not found` | yes |
| G5 | store under a switch that is off, or into an archived workspace | `-32001`; 0 found; behind the restore: recorded | yes |
| G6 | serve another workspace, another person, a launch of version 1 | 0, 0, 0 | yes (another person and version 1 from the fifth commit on) |
| G7 | keep a value that the redaction knows; write the words or the write's id into a log | `<AWS_ACCESS_KEY_ID_REDACTED>`; 0 occurrences | yes |
| G8 | double a statement | one key, twice and from two servers at once | yes |
| G9 | take a text past the contract's bound, one word, a placeholder | `Invalid params`; `-32602` with a sentence each | yes |
| G10 | leave an erased statement's words in the root | `[redacted:operator]` in both rows; marker in 0 files | yes |
| G11 | answer "recorded" for a record that is stale | at the sixth commit it did (part 1, E1); at the head a new record | from the seventh commit on |
| G12 | hand the person's secret back in the message unmarked | at the fourth commit the value stood in the message; from the sixth the masked words and a sentence | from the sixth commit on |
| G13 | list the prompts where memory was off at the launch | listed; the hand-in is refused with the cause | no, left on purpose |
| G14 | hold against a process that runs as the daemon's user | F6 | no: the README's "No boundary" |

**H. The checks** (`rig/final-checks.sh`, `variants.sh`, `wider-checks.sh`; logs under `out/`).

| # | what ran | at `a61ef03f87` | at the head `ab88775bdc` |
| --- | --- | --- | --- |
| H1 | the seat's test with 69 of the repository's tests of the tool mode and of a write | 70 passed | 70 passed |
| H2 | `-p portable-gateway -p portable-contract` | 329 passed | 329 passed |
| H3 | clippy `-p daemon -p portable-gateway --all-targets --all-features -- -D warnings`; `cargo fmt --check`; `scripts/forbid-comment-markers.sh` | pass | pass |
| H4 | the seat's test with the gateway's half alone | fails, "the memory's block" | fails at `write_effects.rs:609`, "the memory's block" |
| H5 | the seat's test on the default branch's product code | fails, `Method not found` | fails at `stated.rs:47`, its first reply: `{"error":{"code":-32601,"message":"Method not found"},"id":1,"jsonrpc":"2.0"}` |
| H6 | `-p portable-conformance` | 354 passed | 354 passed |
| H7 | the whole of `-p daemon --test portable_gateway` | 426 passed | 426 passed |
| H8 | `-p daemon --test portable_build --test release_contract_conformance --test portable_isolation` | 107 passed | 107 passed |

GitHub's checks on the head `ab88775bdc` were read once, behind the push: 0 check runs, 0 statuses and 0 workflow runs for the branch, so nothing ran there and nothing is red.

**What a pass leaves unestablished.** Headless runs alone: what a person sees while typing a prompt's command is not known. Four harnesses at one release each. A scripted model in each. The six and two calls of a command tool are the spellings I tried. One run a cell.

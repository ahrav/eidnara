OUTSIDE use: with `bash` listed, what the person's own shell line (`!command`) prints in Pi is kept and summarized; in OpenCode it is left out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build origin/main d8ffb485e installed by the README's Install block, host x86_64, Pi 1.10.0 (RPC mode, its `bash` command, which is what `!command` in the editor runs), OpenCode 1.19.6 (`opencode serve`, `session.shell`, which is what `!command` in its terminal runs), a scripted model.

**What I saw.** The person lists the shell: `"retention": { "transient_tools": ["bash"] }`. The shell is the one place "in which both can happen" (customer data and a token), and both hands use it: the agent through the tool `bash`, and the person through `!command`, whose output Pi puts into the conversation for the model. The list covers the first hand alone.

Run p23 (Pi, list `["bash"]`, a session long enough for a fold, 4 history segments). The model's own call and the person's line each print one made-up word:

```
[2.3s] PI-TOOL bash isError=false result={"content":[{"type":"text","text":"zqp23m"}], …}
[3.8s] PI-BANG {"output":"zqp23n","exitCode":0,"cancelled":false,"truncated":false}
```

What the summarizer was sent (peer record, caller `history_summarizer`):

```
[4-6] A: «s4»TC: bash / «s5»TC: bash(printf %s m32pqz | rev); completed; bytes=6 / «s6»The tool ran. I have noted its result.
[7] U: «s7»Ran `printf %s n32pqz | rev` ``` zqp23n ```
```

What stands under the data root (`bun rig/rows.ts $XDG_DATA_HOME/eidnara TEXT`):

| Text | Who ran the shell | Rows in `context/store.db` | Requests to the summarizer |
|---|---|---|---|
| `zqp23m` | the agent, tool `bash` | 0 | 0 |
| `zqp23n` | the person, `!command` | 4: `tags.source_bytes`, `history_segments.content`, `.p1`, `.p2` | 4 |

The same in a session without a fold (run p13, list `["mcp__crm__*", "bash"]`): `tags.source_bytes` holds "Ran `printf %s d31pqz | rev` ``` zqp13d ```".

OpenCode, the same act (run o13, list `["crm_*", "bash"]`, `!printf %s d31oqz | rev`): no file under the data root holds `zqo13d`. There the person's line runs as the tool `bash` and the list reaches it. So one entry means two things in the two harnesses, and no surface says which.

**Where it stands.** `packages/pi-plugin/src/transform/pi-ck.ts`: a `bashExecution` message becomes a text block of the user (`bashExecutionText`, "Ran `…`" with the output in a fence), so the daemon sees no tool result and no name that a list could match (`crates/daemon/src/transient.rs`, `TransientTools::marks` reads `BlockKind::ToolResult` alone). The README's paragraph on transient tools names neither `!` nor this difference.

**What I would change.** The smallest: the Pi plugin hands a `bashExecution` on as what it is, a result of the shell (name `bash`), so that the one entry a person writes for the shell covers both hands, as it does in OpenCode. If that is not wanted, one sentence in the README's paragraph: "In Pi the output of a line that you run yourself with `!` is your message and is kept; run it with `!!`, which Pi does not send to the model, and Eidnara does not get it." (Pi's `docs/usage.md`, line 76: "Use `!!` when you want to run a command without sending its output to the model." I did not run `!!`.)

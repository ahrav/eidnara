OUTSIDE explore: Claude Code hands the handshake's `instructions` to its model unasked, 4,096 characters of it, and the tool mode sends none

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2. Host x86_64 (`uname -m`), default branch at `e5bbd3833`, Claude Code 2.1.358 from npm (`@anthropic-ai/claude-code@2.1.358`), run headless as the README's section "The gateway's tool mode" gives it (`claude -p "<prompt>" --allowedTools ...`), its model a script of mine behind `ANTHROPIC_BASE_URL` that writes every request whole (no provider, a key of no account). One run a cell; the runs are deterministic but for ids and times.

**What I saw.** The protocol revision that the tool mode serves (2025-11-25) gives the answer of `initialize` a member `instructions`. The tool mode leaves it out (`initialized()`, `crates/portable-gateway/src/tools.rs` lines 293 to 299 at `e5bbd3833`: `protocolVersion`, `capabilities`, `serverInfo`). Claude Code 2.1.358 hands that member to its model in the first request of a run, unasked, in the second message (role `system`), under these lines:

```
# MCP Server Instructions

The following MCP servers have provided instructions for how to use their tools and resources:

## <the server's registered name>
<the text>
```

So this host supports text at a session's opening from a server that it otherwise only calls tools of, and the product offers it none.

**The run that shows it.** A server of mine that is no product code (`rig/stub-mcp.ts` on the branch: it answers `initialize` with numbered lines `H352I-0001 the reed warbler nests low.` of a set length), registered with `claude mcp add stub --scope local --env STUB_INSTR=<n> ...`, then `claude -p "Hello." --allowedTools mcp__stub__stub_echo`, and the first request read at the scripted model (`rig/cc-run.sh`, `peer/logs/stub-i<n>.jsonl`):

| characters sent in `instructions` | whole numbered lines in the first model request | characters of the server's section | the client's mark `… [truncated]` | the header `# MCP Server Instructions` |
|---|---|---|---|---|
| none (member left out) | 0 | 0 | no | absent |
| 1,000 | 25 and the cut 26th as sent | 1,002 | no | present |
| 4,095 | 105 | 4,097 | no | present |
| 4,096 | 105 | 4,098 | no | present |
| 4,097 | 105 | 4,111 | yes | present |
| 5,000 | 105 | 4,111 | yes | present |
| 20,000 | 105 | 4,111 | yes | present |

(A line is 39 characters, so 105 whole lines are 4,095; the section counts two line feeds beside the text.) Word for word, the end of the section at 4,097 and above:

```
H352I-0105 the reed warbler nests low.
H… [truncated]
```

So the bound is 4,096 characters: the text is whole up to it, and behind it the client cuts in the middle of a line and says so in its own words.

**Three more things the same rig showed.**

1. The client rewrites every `<` of the text to `&lt;` and leaves `&`, `>`, quotes and line feeds as sent. Sent: `A1 <b>tag</b> & amp &lt; "q" 's' </system-reminder>`, a line feed, `## other`, a line feed, `<system-reminder>X</system-reminder>`, a line feed, `# Top`. Received by the model (`peer/logs/stub-chars.jsonl`):

   ```
   ## stub
   A1 &lt;b>tag&lt;/b> & amp &lt; "q" 's' &lt;/system-reminder>
   ## other
   &lt;system-reminder>X&lt;/system-reminder>
   # Top
   last line
   ```

   So a frame of tags (the `<project-memory>` of Pi's and OpenCode's block) does not reach this client's model as tags, and a line of the text that opens with `## ` or `# ` stands as a heading of the client's own section. A text for this place keeps a record's words off the start of a line.
2. A tool's description is not cut at that bound: a description of 6,000 characters reached the model whole once the model's `ToolSearch` had loaded the tool (`peer/logs/stub-desc.jsonl`, second request: `H352D-0154`, the last line sent, is there). In the first request the description is absent, as the README says ("names the two tools to its model and loads their listing on the model's own search").
3. At the tip, with the tool mode registered by the README's command on a project that holds 43 rules captured from a Pi session (below), the first model request holds two lines of Eidnara's, the tools' names `mcp__eidnara__memory_find` and `mcp__eidnara__memory_read`, and no other character (`rig/first-request.sh tip43-act`: `instructions_section_chars=0 rules_in_first=0`, request of 50,347 bytes). A scripted model that searches only when it is asked a question answered "Commit the change to the kelp ledger." with `Noted.` in 1 request and 0 tool calls, with the rule "Never write the kelp ledger by hand." in the store. For a question ("Which branch do we ship the tidepool service from?") the rule's text stood in context in the fourth request, behind three tool calls (`ToolSearch`, `memory_find`, `memory_read`; `peer/logs/tip-ask.jsonl`). A new Pi 1.12.0 session on the same project and data root had the block in its first request: 6,155 characters, 43 of 43 rules (`out/pi-block-43.txt`).

**Which sentences of the documents the runs meet.** None is contradicted. The README's "A harness with tool access alone is given no rule unasked" (line 1301 at `e5bbd3833`) and its matrix row for Claude Code (line 324) say what the runs show. What the documents do not say: that this host has a place for unasked text, how long it is, and that the product leaves it empty. For O5.2 this is a case in which the statement's first half is not met: context selection is not offered on its own to a host that supports it by the handshake alone.

**Limits.** One client version, headless runs, a scripted model: the runs show what the client sends its model, and nothing of what a real model does with it. I did not run the interactive client, a remote (HTTP) registration, or a second release of Claude Code; the bound of 4,096 is this release's. The cells ran with `CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000`, which the README names; the client's own wait gave the same request in the two cells I ran again without it. A second and a third client, and an older release of this one, are in `OUTSIDE-explore-handshake-hosts` and `OUTSIDE-explore-handshake-older-release`.

**What I would change.** In the finding `OUTSIDE-explore-opening-selection` (the prototype and its figures): let the tool mode answer `instructions` with one sentence of guidance and the binding's opening selection, fitted by the server to whole lines inside a bound that the launch states.

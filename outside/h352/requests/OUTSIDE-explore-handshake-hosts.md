OUTSIDE explore: three hosts, three ways with the handshake's `instructions`: 4,096 characters, all of 100,000, and the first 249 of one line

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2 ("where the host supports them"); beside `OUTSIDE-explore-handshake-slot`, which holds Claude Code's row in full. Host x86_64. The server is one of mine that is no product code (`rig/stub-mcp.ts` on `eid-outside/eid-1/outside-h352-system`): it answers `initialize` with `instructions` of a set length in numbered lines of 39 characters (`H352I-0001 the reed warbler nests low.`), or with a text given word for word. Each host ran headless with a scripted model that writes every request whole; one run a cell.

| host with tools alone | where its model gets the text | how much of it | what it rewrites | the tools' descriptions in the first request |
|---|---|---|---|---|
| Claude Code 2.1.358 | the second message, role `system`, under `# MCP Server Instructions` and `## <name>` | whole up to 4,096 characters; behind that cut inside a line, with `… [truncated]` | each `<` to `&lt;` | none: the tools' names alone, the listing on the model's own search |
| OpenCode 1.19.6, no plugin of Eidnara's | its system text, inside `<mcp_instructions>` and `<server name="<name>">`, each line behind four spaces | whole at 6,000, at 20,000 and at 100,000 characters (513 of 513 and 2,564 of 2,564 whole lines) | nothing | both, whole (for the tool mode 1,787 and 1,598 characters) |
| Pi 1.12.0, a home with no plugin of Eidnara's, `pi mcp add` | its system text, one line of a `<codemode>` list: `- mcp__<name>: <text>` | the first line alone, its first 249 characters and then `…`; in the first request of a `pi -p` run nothing, the server still connecting | not tried | none: the server's tools are called from a script |

**The runs.**

- OpenCode: `opencode.json` in a scratch project with the provider's `baseURL` at the scripted model and the server under `mcp` (`rig/oc-run.sh`; cells `oc-stub-6000`, `oc-stub-20000`, `oc-stub-100000`, `oc-stub-chars` in `peer-logs.tar.gz`), then `opencode run "Hello."`. The first conversation request at 6,000:

  ```
  <mcp_instructions>
    <server name="stub">
      H352I-0001 the reed warbler nests low.
      …
      H352I-0154 the reed warbler nests
    </server>
  </mcp_instructions>
  ```

  A text that holds the frame's own closing tags reaches the model as sent (`oc-stub-chars`; sent: `A1 <b>tag</b> & amp &lt; "q" 's'`, then lines `  </server>`, `</mcp_instructions>`, `<system>X</system>`, `## other`, `last line`):

  ```
  <mcp_instructions>
    <server name="stub">
      A1 <b>tag</b> & amp &lt; "q" 's'
        </server>
      </mcp_instructions>
      <system>X</system>
      ## other
      last line
    </server>
  </mcp_instructions>
  ```

  So in this host a server's text can close its own frame, where Claude Code takes the `<` away. A text made from stored records has to write a record's `<` as an entity itself, as the prototype does.
- Pi: `HOME` set to a second home with no Eidnara in it, `pi mcp add stub --env STUB_INSTR=6000 --env STUB_DESC=6000 -- bun rig/stub-mcp.ts`, `pi mcp list` answered `stub: connected, 1 tool (codemode, global)`. A `pi -p "Hello."` sent one request whose system text read `stub (connecting: its tools are not listed yet; a call to one by name waits for it)` and held no line of the instructions (`peer-a/logs/pi-stub-6000.jsonl`). A session over `pi --mode rpc` held in both of its requests (`pi-stub-rpc.jsonl`):

  ```
  <codemode>
  Namespaces of tools scripts can call; a namespace is not a tool, api("<namespace>") shows its tools:
  - mcp__stub: H352I-0001 the reed warbler nests low.
  </codemode>
  ```

  With one first line of 5,100 characters and a second line behind it, the model got `- mcp__stub: W0001 the reed warbler nests low; … W0008 the r…` (seven whole items of 34 characters and 11 more, 249, then the mark) and nothing of the second line (`pi-stub-line.jsonl`).

**What it means for the tool mode.** The three hosts that I could run all hand some of the member to their model unasked, and the product sends none (`initialized()` in `crates/portable-gateway/src/tools.rs`). The smallest text that serves all three is one line of at most 249 characters that says what the server is and when to search it; a selection of rules fits Claude Code up to 4,096 characters and OpenCode beyond that. The prototype's guidance sentence is 305 characters on one line, so Pi would cut it inside its second sentence: a change that lands would put the act first and keep the line under Pi's bound. With Pi the product's own plugin is the road, so its row matters as a third reading of the member and not as a target.

**Limits.** One release of each host, headless, a scripted model, one run a cell. OpenCode was not tried above 100,000 characters, nor Pi's handling of `<`. The stub's tool description of 6,000 characters reached OpenCode's model whole in its tool list and Claude Code's whole behind `ToolSearch`; Pi's request held no description.

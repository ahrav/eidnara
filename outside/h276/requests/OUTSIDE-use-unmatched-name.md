OUTSIDE use: a name in retention.transient_tools that matches no tool is taken without a word, and the text is kept

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build: origin/main d8ffb485e, built and installed by the README's Install block (five tarballs, `npm install`), host x86_64, Pi 1.10.0, OpenCode 1.19.6 (`opencode serve`), a scripted Bedrock peer in the place of the model, a stdio tool server `crm` with the tools `customer_lookup` and `issue_token`, and the shell. Each tool prints a made-up word; I then look for that word in every file under `$XDG_DATA_HOME/eidnara`.

**What I saw.** The person who writes the list gets the name wrong in the ways people do. Every one of them is taken, the file "is valid", and the result of the tool is kept as if there were no list. No surface says a word: not the session, not `/eidnara-status`, not `eidnara doctor`, not `eidnara daemon status`, not the plugin's log.

| The person wrote | meant | Pi: text under the data root | OpenCode: text under the data root |
|---|---|---|---|
| `mcp__crm__custmer_lookup` / `crm_custmer_lookup` | one letter wrong | kept, `context/store.db-wal` | kept, `context/store.db` |
| `MCP__CRM__ISSUE_TOKEN` / `CRM_ISSUE_TOKEN` | another letter case | kept | kept |
| `Bash` | the shell, as other harnesses spell it | kept | kept |
| `crm`, `mcp__crm` | the server's name without a tool | kept | kept |
| `crm_*` in Pi, `mcp__crm__*` in OpenCode | the other harness's form (the README gives both side by side) | kept | kept |
| `customer_lookup`, `issue_token` | the names that `pi mcp list` prints | kept (run 21) | kept (run 05) |
| `crm/customer_lookup`, `crm/*` | the name that Pi's terminal shows on the line of a call | kept (run p30) | not a form of OpenCode |

Control, same build and session shape: `["mcp__crm__*", "bash"]` in Pi and `["crm_*", "bash"]` in OpenCode leave all three words out of the data root (0 files), and with no list all three stand in `context/store.db` (`tags.source_bytes`).

**The runs.** `~/research/outside/h276/run/p04.tri`, `o04.tri`, `p05.tri`, `o05.tri`, `p21.tri`, `p30.tri`, and once more all of them in one list (`p27.tri`, `o27.tri`: ten names in Pi, eight in OpenCode, all three results kept); three tool calls each, then the scan, for example:

```
#### run 04  Pi list: ["mcp__crm__custmer_lookup", "MCP__CRM__ISSUE_TOKEN", "Bash"]
== p04 said (notices, errors, and status lines that name the list):
tool calls run: 3
  zqp04c  eidnara: context/store.db-wal   | tmp: none | harness-store files: 1
  zqp04t  eidnara: context/store.db-wal   | tmp: none | harness-store files: 1
  zqp04b  eidnara: context/store.db-wal   | tmp: none | harness-store files: 1
```

`eidnara doctor --harness pi` over a file with five such names: `Summary: PASS 9 / WARN 0 / FAIL 0`, and no line holds "transient" or "retention". `eidnara doctor --harness opencode` over six such names: `Summary: PASS 11 / WARN 0 / FAIL 0`. `eidnara daemon status`: 18 lines, none about the list.

**Why a person gets the name wrong.** The README says "by the name your harness reports" and does not say where the harness reports it. In Pi no screen reports it at all. `pi mcp list` prints `tools: customer_lookup, issue_token` (the bare names, which match nothing). Pi's terminal shows a call of the tool as `crm/customer_lookup id="x92pqz"` (`run/p29.typescript`), which matches nothing either. The name that the list needs, `mcp__crm__customer_lookup`, stands in Pi's own `docs/mcp.md` and, as a pattern, in the README's example. In OpenCode `opencode mcp list` prints `crm connected` and no tool; its terminal shows the call as `crm_customer_lookup [id=x92oqz]` (`run/o29.typescript`), which is the right name, and by then the result of that first call is in the store.

**Where it stands.** `crates/daemon/src/transient.rs`, `TransientTools::matches`: a name is compared byte for byte, a prefix by `starts_with`; the daemon never learns which tools a harness has. `packages/opencode-plugin/src/config/transient-tools.ts`, `faultOf` (shared by the Pi plugin): checks the form of an entry alone. `docs/host-wire-protocol.md` line 3160: "matched byte for byte".

**What I would change.** The smallest thing first: one line in `/eidnara-status` of both harnesses, "Transient tools of this session: `mcp__crm__*` (2 results left out), `bash` (0)", from the route's own list and a count of the results it left out (the daemon already counts such skips for source capture, `transient_source_capture`, `docs/host-wire-protocol.md` line 754). A zero behind a name after the tool has run is the message this person needs, and the same line answers "is the list in force here". Second: the plugins know the harness's tool names at start (Pi `pi.getAllTools()`, OpenCode's tool ids), so the doctor and the start notice can say "entry `Bash` matches no tool of this harness; nearest: `bash`". Third, the README: say for each harness where the name stands: in OpenCode on the line of a call in its terminal; in Pi nowhere on the screen, so give the rule (`mcp__<server>__<tool>`, where `pi mcp list` prints `<tool>` and the terminal `<server>/<tool>`), and say that case counts.

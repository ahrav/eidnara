OUTSIDE use: with `"enabled": false`, an Eidnara command typed in Pi goes to the model as a message, and in OpenCode answers "Unexpected server error"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1`, README install, Pi 1.10.0 and OpenCode 1.19.6, x86_64, scripted model. Persons `p1` and `o1`; the user file `~/.config/eidnara/eidnara.jsonc` with `"enabled": false` added, as step 2 of "Turning Eidnara off" says, and a new harness process.

**What I saw.** A person who has turned Eidnara off and wants to see that it is off, or what is still stored, types the two commands that the README names everywhere for that.

Pi (RPC mode, the lines as the scripted provider received them, `peer-p1/logs/look-enabled-off.jsonl`):

```
00:48:37  user messages: ["Hello.", …, "/eidnara-memory-mark list"]                      reply: "Noted."
00:48:41  user messages: ["Hello.", …, "/eidnara-memory-mark list", "/eidnara-status"]   reply: "Noted."
```

Both lines were sent to the model provider as the person's messages and stand in Pi's session file; nothing said that Eidnara is off or that the line was no command. A line such as `/eidnara-memory-mark explicit_reject <id>` would go the same way, with the id.

OpenCode (server, `POST /session/<id>/command`): each of the two answered

```
{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.","ref":"err_a3dade0f"}}
```

With `memory.enabled: false` instead, both harnesses answered in the product's words ("Eidnara Memory: Unavailable. Memory is disabled by configuration (memory.enabled = false in your own file …)").

**What the README says.** "Turning Eidnara off", step 2: "Once the setting loads, `eidnara doctor --harness opencode` prints `Eidnara is disabled (enabled: false)`; for Pi, `eidnara doctor` reports whether the user config parses and loads." Nothing says that the commands are gone with the switch, or what a typed one does.

**Where it stands.** `packages/pi-plugin/src/index.ts:727`: `if (!config.enabled) { info("plugin DISABLED via config (enabled: false) — skipping registration"); … }`, so Pi takes the line for a prompt; OpenCode's server has no such command then.

**What I would change.** Keep the commands registered while off and have each answer one line ("Eidnara is off (`"enabled": false` in <file>). Nothing was read or changed."), as the `memory.enabled` switch already does. Until then the README owes, in step 2: "While Eidnara is off its commands are not there: in Pi a line that begins with `/eidnara-` is then sent to the model as your message, and OpenCode answers it with an error. Use `eidnara doctor`."

**Limits.** One run a harness and mode. Pi's terminal does the same as its RPC mode: `/eidnara-status` typed and entered there (`out/pi-tui-enabled-off.txt`) sent one request that held the line (the footer then read "↑1.5k ↓2 $0.002").

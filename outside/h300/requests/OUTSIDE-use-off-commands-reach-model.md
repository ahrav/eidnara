OUTSIDE use: while Pi's Eidnara is off for a refused file, /eidnara-status and /eidnara-memory-mark are no commands, and what the person types as a command goes to the model

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0 in RPC mode, a scripted Bedrock peer. One run. I did not run it in Pi's terminal, where Pi itself may answer an unknown command otherwise; RPC is what an editor's or a script's client uses.

**The state.** The user's file holds a mistyped key, `"memroy": { "enabled": true }`. Pi opens with the notice: "Eidnara is off: Unknown Eidnara configuration key \"memroy\" in …/.config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it." That advice cures: with the key removed, a new session of the same Pi (and a new Pi) lists the memories again.

**What happens before the person has fixed it.** The other sentences of the product send a person to two commands for what is going on. Typed in that Pi:

```
> /eidnara-memory-mark list
(no answer of Eidnara; Pi sends the line to the model as a user message)
{"role":"user","content":[{"type":"text","text":"/eidnara-memory-mark list"}], …}
{"role":"assistant","content":[{"type":"text","text":"Noted."}], "provider":"amazon-bedrock", …}
> /eidnara-status
{"role":"user","content":[{"type":"text","text":"/eidnara-status"}], …}
{"role":"assistant","content":[{"type":"text","text":"Noted."}], …}
```

The scripted provider received both lines as conversation requests (2 of 2). With a real model the person pays for two turns and reads whatever the model makes of "/eidnara-status"; a line such as `/eidnara-memory-mark explicit_reject mem_… --yes` or a `drop-waiting all --yes` would go the same way, with the id in the transcript. OpenCode in the same state answers the commands with "Unexpected server error" (the finding `OUTSIDE-use-conflict-no-terminal.md`).

**Where.** `packages/pi-plugin/src/index.ts` near lines 252 and 288: a refused configuration returns before the commands are registered.

**What I would change.** Register the plugin's commands also when its configuration is refused, each answering with the refusal's own text ("Eidnara is off: … Restart Pi after fixing the file."), so that a command typed in that state reaches no model.

Records: `~/research/outside/out/c6-05-badkey.txt`.

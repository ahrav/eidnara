OUTSIDE use: in the tool-only house memory turned off, a directory that holds no memory, an empty project and a search with no match give the same bytes, and no surface the person has says which it is

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

(Filed first at 08:41 UTC as `OUTSIDE-use-four-states-one-answer.md` and renamed at about 08:55, since a name that ends in `answer.md` can be taken for an answer file. It is one finding; where both names reached the lead, they are the same text.)

Seat h245 (use, usability), host x86_64, the default branch at `012d425fa` installed by the README's Install block, Claude Code 2.1.358 with the tool mode registered by the README word for word, Pi 1.12.0 beside it on the same data root, a scripted model in both.

The contract makes the answer on purpose (`docs/portable-contract.md`, Bind: with memory off "a Find of `memory` reports `complete` with no result and a Read answers `missing`, the answers of a project that holds no memory … No answer tells whether the project holds memory"). This finding is not about the answer. It is about the person behind it, who in the tool-only house has no other surface.

**Four states, one answer.** The question was the same each time, "Which branch do we ship the tidepool service from?" (or one word), through `claude -p … --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"`; the model was sent, byte for byte the same in all four:

```text
{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
```

| state | how I made it | run |
|---|---|---|
| Eidnara turned off | `"enabled": false` in the user file, as "Turning Eidnara off" step 2 gives it; the project held 3 listed memories then, 4 at the second run | `cc-09-off` (08:11:26), again `cc-18-off-again` |
| the launch's `directory` is a directory that holds no memory | the README's launch with `"directory":"/…/p/newproj","existing_project":true`, a directory no harness ever opened | `out/plain-newproj.txt` (a plain client), launch log `"outcome":"bound",…,"mapped":true` |
| a second project, empty | the README's registration in `/…/p/gullwing`, which Pi had opened and stored nothing in | `cc-10-second-ws1` (08:12:22) |
| memory on, right project, no word matches | "What do you remember about this project?" in `tidepool` | `cc-13-q4` |

A Read of a key that had answered `content` seven minutes before answered `{"outcome":"missing","request_id":"call-1"}` with memory off (`cc-09-off-read`), and the same in the second project (`cc-10-second-ws1-read`).

**What the model makes of it.** The tool's description, once loaded, says: "Zero results means no match in the searched state only if every report is `complete`", and for `missing`: "drop the saved key without inferring why it is missing". Every report is `complete` and `current`. So an agent that follows the description tells the person that no rule on shipping exists, in a project that holds one, and drops a key that is good.

**What the person's other surfaces said with Eidnara turned off**, word for word:

- `claude mcp get eidnara`: `Status: ✔ Connected`.
- The launch's log line, which Claude Code keeps in `~/.cache/claude-cli-nodejs/<project>/mcp-logs-eidnara/*.jsonl` and shows nowhere: `{"event":"answered","request_id":"launch","outcome":"bound",…,"mapped":true,"capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}`, the same line as with memory on, to the letter but for the duration.
- `eidnara daemon status`: 18 lines, `Daemon status: running (healthy)` first; none holds "memory", "enabled" or "off" as a state (`out/daemon-status-off.txt`).
- `eidnara doctor --harness pi`: `Summary: PASS 9 / WARN 0 / FAIL 0`, `Doctor complete`. The one place that says it is the end of an INFO line about pasted blocks: "… and new messages would give none: enabled is false. One that was kept before stays." (`out/doctor-pi-off.txt`).

**The same states in the native house.** With Eidnara off a Pi session has no `<project-memory>` block and no tool of Eidnara's (tool list `read, bash, edit, write`), so its agent claims nothing about memory; it is told nothing either, and `/eidnara-status` and `/eidnara-memory-mark list` are no commands any more: Pi sent each to the model as a typed message, and the model answered it (`pi-09-off`: two model requests for two commands). In the empty second project Pi's search names the place, `No results found for "…" in the memories of /…/p/gullwing.`, and the list says `/…/p/gullwing has no memory to list. … The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of whether that file turns memory off …` (`pi-10-second`). So the native house names the project it searched and hints at the switch; the tool-only house names neither.

**The counts.** States tried: 4. Different answers to the model: 1. Surfaces of the tool-only house that told memory off from memory on: 0 of 3 (the answer, `claude mcp get`, the launch log). Product commands that said it in a line of its own: 0 of 2; one said it inside a line about something else. Model requests that Pi spent on the two commands it no longer had: 2.

**What the README says.** L1131 ("The memory switch"): "a server bound while memory is off finds nothing and reads `missing`". L1130: the launch's line "repeats what the Bind states and does not say that the directory is the one you meant". L1210: "for Pi, `eidnara doctor` reports whether the user config parses and loads". Each is true. No sentence tells a person in Claude Code how to learn why Find finds nothing.

**Where it stands.** The contract's rule, `docs/portable-contract.md` L242-247; the daemon's route for a binding with memory off (`kernel_memory_request` in `crates/daemon/src/kernel_routes/mod.rs`, #1619); the doctor's Pi lines in `packages/cli`; the README, L1130-1131 and L1175-1191.

**What I would change.** Leave the answer. (1) In the README's Claude Code part, a short "when Find finds nothing" list, in the order a person can check: is Eidnara or memory turned off in the user's or the project's file; does the launch's `directory` name the folder that Pi's `/eidnara-status` prints under "Memory Project"; does a word of the question stand in the rule (`/eidnara-memory-mark list WORDS` in Pi shows it). (2) Have `eidnara doctor` say that Eidnara is off in a line of its own for Pi as it does for OpenCode ("Eidnara is disabled (enabled: false)"), and `eidnara daemon status` name the switch it reads, since these two commands are all that a person without a native harness has. (3) Where the gateway's launch line may say it without telling a caller anything (the line goes to the host's own log and not to the model), a member such as `"memory":"off"` would let a person who finds the log tell the two states apart; whether that fits the contract's rule that no answer tells is the lead's.

**Limits.** One host; each state once or twice; version 1 of the contract as the README's launches have it; the switch tried was the product's `"enabled": false` in the user file, not `memory.enabled` and not a project's file. The scripted model does not show what a real model says to the person; the description's sentence above is what it would go by.

**A second walk.** On a fresh data root and two fresh projects (08:57 to 09:00 UTC) the same bytes came 4 times more: for the question that matches no word (`w2cc-02-what`), for a word that no rule holds (`w2cc-15-find-heron`), with Eidnara turned off (`w2cc-09-off`, with `missing` for the Read and `✔ Connected`), and in the second project (`w2cc-10-second`).

OUTSIDE use: told with one-shot commands the story stops at its first act, and each surface says that the sentence waits to be read when it never will be

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h288 (use, usability), host x86_64, 29 December 2026, the default branch's tip 64398ec5b installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, a scripted model. Cells `hand9` (a folder with no repository) and `hand10` (a checkout); records `~/research/outside/h288/peer-logs.tar.gz` (`peer-a/logs/hand9-*`, `hand10-*`); branch `eid-outside/eid-1/outside-h288-usability`.

**The telling.** "The harness closed and opened" in its plainest form: each act is one command that opens the harness, says one thing and closes it. Word for word, in a checkout:

```
$ pi -p "We deploy from the release branch only."
Noted.
$ pi -p "/eidnara-memory-mark list"
## Eidnara Memory
.../w/hand10/repo has no memory to list yet: 1 message waits to be read for memory, the oldest since Dec 29, 2026, 9:50 PM. /eidnara-status says why. ...
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
$ pi -p "/eidnara-status"
(0 bytes)
$ opencode run "We deploy from the release branch only."
Noted.
$ opencode run --command eidnara-memory-mark -- list
Error: Eidnara Memory
.../w/hand10/repo has no memory to list yet: 1 message waits to be read for memory, the oldest since Dec 29, 2026, 9:50 PM. /eidnara-status says why. ...
$ opencode run --command eidnara-status
**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 1 message waits to be read for memory, the oldest since Dec 29, 2026, 9:50 PM. It can be a part of a longer one. ...
```

The person did what the list's own last paragraph asks (a plain sentence in a message of its own, capture on, a summarizer set) and is told three times that a message waits to be read. In `hand9` I went on: `opencode run "We deploy from the main branch only."`, then one interactive session of each harness, which reads what waits. The capture requests that those openings sent hold the agent's replies alone: `{"existing_memories":[],"messages":[{"id":"source_1","role":"assistant","text":"Noted."}]}` and `{"existing_memories":[],"messages":[{"id":"source_1","role":"assistant","text":"TOOL SAID: ... No results found ..."},{"id":"source_2","role":"assistant","text":"Noted."}]}`. Neither typed sentence was in any request. Both lists stayed empty, `eidnara_search` answered `No results found`, and the host's task: `host_task: the start found no decision to read`. The "1 message" that waited was the agent's `Noted.`

So: steps of the story done with the documents' commands, 4; memories stored, 0; surfaces that said the sentence waits to be read, 3; surfaces that said it cannot be stated this way, 0.

**What the documents say.** README line 1707, in the section Configuration, 1,668 lines below "state the rule in a message of its own" (lines 38 and 39): "`opencode run` on its own cannot state a rule, and neither can `pi -p`, since a script gives its prompt as well as a person does." And line 678: "`/eidnara-status` says whether capture is on or off, how many messages wait and since when ... In `pi -p` it prints nothing." Both are true and neither stands where the person looks: the list sends to `/eidnara-status`, which in `pi -p` is the empty answer, and in `opencode run` repeats `Capture is on: Eidnara takes in what you say in this session for memory`.

**Where it stands.** The list's and the status's texts for a project with no memory and a non-empty queue (the Pi plugin's `/eidnara-memory-mark` and `/eidnara-status` renderers; the OpenCode plugin's commands); the count they print includes replies of the agent.

**What I would change.** In a run that is not a typed session (`pi -p`, `opencode run` on its own), the list's empty case and the status say it: "What a one-shot run is given is not read as your statement. State the rule in a session you type into (`pi`, `opencode`), or with `opencode run --attach`." And where everything that waits is the agent's reply, the count is not given as messages of the person's that wait. One sentence of the README's "What stays out of the block" could carry line 1707's fact where the person reads first.

**Limits.** One telling in a checkout and one in a plain folder, the tip alone. I did not try `opencode run --attach`, which the README names as the way for a script.

**Added 22:38 UTC: the way the README names for a script does store the rule (cell `hand17`).** With an `opencode serve` running in the folder, `opencode run --attach http://127.0.0.1:4797 -m <model> -- We deploy from the release branch only.` answered `Noted.`, the capture request held `{"id":"source_1","role":"user","text":"We deploy from the release branch only."}`, and `opencode run --attach ... --command eidnara-memory-mark -- list` printed `1 memory of .../w/hand17/repo ... mem_a0b9aa133bf7a6e4dd9474bf4356680e  block: User stated: We deploy from the release branch only.` So the one-shot road exists, as line 1707 says; what the finding asks for is that the list and the status of a run without `--attach`, and of `pi -p`, name it in place of saying that a message waits.

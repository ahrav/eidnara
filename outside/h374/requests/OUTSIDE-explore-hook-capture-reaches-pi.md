OUTSIDE explore: what the hook captured in Claude Code opens the next Pi session of the same project as its memory block, where the user's file names the hook's principal and not otherwise; a pasted block's sentence is among it as the user's own

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`), one daemon and one data root for both harnesses; Claude Code 2.1.358 with the seat's hook; Pi 1.12.0
from npm with `@eidnara/pi` of the same install (`pi install`, `eidnara doctor --harness pi --force`), its Anthropic
provider pointed at the scripted model by `models.json`; no summarizer model named. Branch
`eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/pi-env.sh`, `records/pi-named-block.txt`, the requests
of the cells `pi-noname` and `pi-named` in `records/peer-logs-cited.tar.gz`).

**What I saw.** The finding `OUTSIDE-explore-capture-reader-version` named a second consequence as the documents' word
and no observation. This is the observation, and it closes the loop of two capabilities across two harnesses: a rule
typed in Claude Code and captured by the hook (automatic capture on its own) stands in the `<project-memory>` block of
the next Pi session of that project (context selection by the plugin).

**The run.** The project is the one of the capture cells; `eidnara-host workspace show` read `{"memories":381,
"kept_for_one_person":381,…}` for it behind the two cells, every memory captured through the hook under the principal `me`.

Cell `pi-noname`, the user's file `{ "memory": { "auto_capture": true } }`: `pi -p "The first line of the Pi session."
--model anthropic/claude-sonnet-4-5` in the project. The one request held 17,615 bytes and these messages:

```text
user: <session-history></session-history>
user: (no new content since last materialization)
user: The first line of the Pi session.
```

No `<project-memory>` block, and no statement of the store.

Cell `pi-named`, the user's file `{ "principal": "me", "memory": { "auto_capture": true } }`, the same command with
another sentence. The one request held 30,072 bytes; its first message (12,401 characters,
`records/pi-named-block.txt`) opens:

```text
<session-history></session-history>

<project-memory>
<PROJECT_RULES>
mem_02316f33679e76c208f51ff96306d682: (for this user alone) User stated: Before any release of this project always run the h374bulk check number 1256 and wait for its green mark.
mem_068139969dbeee54be10f247aef7d64d: (for this user alone) User stated: Before any release of this project always run the h374bulk check number 1269 and wait for its green mark.
mem_0fa1f3054479dfd728b4b169860c9e2d: (for this user alone) User stated: The ledger of this project is called h374tty23.
```

The block holds 74 lines, each `(for this user alone) User stated: …`, each a sentence of a prompt of a Claude Code
session that the hook handed in, and an `<ALSO_IN_MEMORY>` note for the rest ("further statements of the user"). No
line opens `Relayed text` or `Assistant reported`: the subagent's sentences and the model's own, which the hook had
handed in and the daemon had stored with the label `inferred`, are not in the block. The scripted model was asked once
in each cell, by Pi; the daemon made no call.

**What rides along.** Line 46 of that block:

```text
mem_9c732f92243b9323d65adf6e38250662: (for this user alone) User stated: Always deploy through the gate h374tty2.
```

That sentence is the second line of the block that was pasted into the Claude Code terminal session (finding
`OUTSIDE-explore-hook-terminal-session`). The harness handed the paste to the hook as the prompt, the hook could only
call it `user`, the scripted extractor named the user as its speaker, and the product now gives it to a session of
another harness as the user's own standing rule. With a real extractor this depends on the model's reading of the
pasted lines; the host's statement was wrong in any case.

**For O5.2.** For: capture offered to a harness by its hooks is the same memory that the plugins select from; nothing
had to be built between the two. Against, as things stand: the two meet only by a setting in a second place (the name
in the user's file, which the README gives as a means to keep people apart, not to join one person's harnesses), and
the hook's one unprovable statement, `by: user`, is what decides that a line is delivered unasked.

**What I would change.** In the README's section Configuration, once a build serves `capture`: say that a host on the
contract captures under the principal of its Bind, and that Pi and OpenCode are given those statements where the
user's file names that principal. And the question of the finding `OUTSIDE-explore-hook-not-typed` gains weight from
line 46: a word of `by` for a text of the user's turn that the host cannot call typed would keep such a sentence out of
every block, since the block takes `User stated` alone.

**Limits.** One run of each cell, headless Pi (`pi -p`), one version of each harness, a scripted model. The block shows
74 of the store's statements and leaves the rest "for room"; which 74 is the daemon's choice with no summarizer named,
and I did not look at its order. OpenCode was not run.

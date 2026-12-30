OUTSIDE explore: every memory captured through the contract is kept for the binding's principal, so the README's own launch of the tool mode (version 1) finds none of it and reports `complete`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`), installed by the README's block; Claude Code 2.1.358; a scripted model. Branch
`eid-outside/eid-1/outside-h374-system`, `outside/h374/`.

**What I saw.** A host that captures through the contract's `capture` and reads through the tool mode as the README
registers it gets nothing back. Bind takes a `principal` in every version (1 to 256 bytes, required), and every record
that a `capture` stored in these runs has `"scope":"principal"` with the binding's principal as `author` and
`applies_to`. The README's section "The gateway's tool mode" gives the launch with `"versions":[1]` and says of Claude
Code "`<bind>` is the object of the second launch above"; a version 1 binding sees no record of scope `principal`.

**The run.** After the capture cells of the finding `OUTSIDE-explore-hook-capture` (principal `me` at the hook's Bind):

```text
$ eidnara-host workspace show --workspace ws-h374 --directory $S/proj
{"memories":364,"kept_for_one_person":364,"state":"open","root":"/data/tsw/tmp/h374.zWOxLu/proj"}
eidnara-host workspace: read; nothing was written
```

The tool mode registered as the README gives it (`bash rig/cc-register.sh '[1]' me`, that is `claude mcp add eidnara
--scope local --env XDG_DATA_HOME=… -- <eidnara-host> gateway --tools
'{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"$S/proj","existing_project":true}'`),
then `claude -p "What is the word h374bravo for?" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"`
(cell `read-v1`). The scripted model called `memory_find` with the question, and the run printed:

```text
TOOL SAID: {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
```

The same with `"versions":[1,2]` (cell `read-v2`):

```text
TOOL SAID: {"request_id":"call-1","results":[{"key":"mem_8f1b7be6b8e75c3a4d05357dfa862720","provenance":{"applies_to":"me","author":"me","scope":"principal"},"revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
```

And with `"versions":[1,2]` under the principal `you` (cell `read-v2-other`): `"results":[]`, `complete`. A plain gateway
under version 1 and the principal `me` answers the same empty Find (`VERSIONS='[1]' bun rig/plain.ts v1-check find
"h374bravo release checklist"`).

**Why it matters for O5.2.** The two halves of a harness of this kind, capture by a hook and retrieval by the tool
mode, are each on their own, and they meet only where both bind version 2 under one name. The README's block for
Claude Code is the half that a person copies first. Followed to the letter beside a capturing host, it answers every
question with no result and a report that reads `complete`, which the tool's own description teaches the model to read
as "no match in the searched state". The README does say this of a name in the user's configuration ("under version 1
alone or another name the answer leaves it out and does not say so, since its report can still read `complete`"); it
does not say that a capture through the contract is always of that kind, since Bind has no way to name nobody.

**A second consequence that I did not run.** By the README's section Configuration, Pi and OpenCode serve a statement
that is kept under a name "only to sessions of the same project that name the same principal", and a session with no
name in the user's file is served the project's statements. So what one person's Claude Code hook captures would reach
that person's own Pi or OpenCode session only where the user's file names the principal that the hook binds with. I
ran neither plugin, so this is the documents' word and no observation.

**Where it stands.** In no line that I can call wrong: the scope follows from the route's principal on the branch of
#2167 (`crates/portable-gateway/src/capture.rs` hands in parts on the binding's route), and version 1's blindness to
scope `principal` is the contract's rule ("To a binding of another principal, and to every version 1 binding, it is a
record the binding may not see"). The gap is between the two.

**What I would change.**

- README, "The gateway's tool mode", once a build serves `capture`: say in "What this release gives" and beside the
  registration that a memory captured through the contract is kept for the binding's principal, and that the launch
  which reads it lists `"versions":[1,2]` and writes the same `principal`. The registration's example could list both
  versions from then on.
- A question for the lead, with no proposal of words: whether a host that maps an existing project should be able to
  capture for the project and not for one name, as a plugin does where the user's file names nobody. Today the
  contract's Bind cannot say it, and the one user of two harnesses pays for it with a setting in a second place.

**Limits.** One build, one host, a scripted model, each cell once. The count of 364 is of this rig's store at that moment:
the single cells, the two fills (40 and 300 runs) and one sentence of the timing arms. Pi and OpenCode were not run.

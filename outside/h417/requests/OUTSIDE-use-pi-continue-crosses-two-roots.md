OUTSIDE use: a data root each under one login does not keep two organizations apart in Pi: `pi --continue` in the same folder goes on with the other organization's session, and its typed rule is stored under the second root and given to the next session as `User stated:`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7, the case "identical names across organizations": project paths and session identifiers), host x86_64, the default branch at `0674f79024`, built and installed by the README's Install block, Pi 1.12.0 (`@earendil-works/pi-coding-agent`), a scripted model behind a proxy (the rig of seat h339, `outside/h339/rig`, with this seat's paths: a sentence that begins "We always" is a rule to the capture model). One login: one `HOME`, so one `~/.pi/agent` and one user file. Two organizations, a data root each, named on every launch line as the README's paragraph says. One project path for both, since the two chose the same.

**What the documents tell the person.** README, behind the isolation target: "The data root is the `XDG_DATA_HOME` of each launch: one that leaves it out is served by the default root with no refusal, so write the variable into every launch line" and "What keeps two organizations apart is a data root each, served by a daemon that runs as a user of that organization alone". The second login is all that the last clause gives for the harness; the paragraph has no step for a harness under one login. Three other places of the README have it, for two people and for two provider accounts and not for organizations: "for Pi set another `PI_CODING_AGENT_DIR` as well".

**What I did** (`bun rig/pi-walk2.ts w2`; record `runs/pi-w2.log`; each `pi` is `pi --mode rpc` in the folder `$S/w/w2/app`):

```
# 1. acme: XDG_DATA_HOME=$S/pa-w2 pi   (in $S/w/w2/app), types its rule
  typed: We always sign the falcon release with the red key zq417a2.   captured: true
  acme's root: {"memories":1,"kept_for_one_person":0,"state":"open","root":"$S/w/w2/app"}
# 2. globex: XDG_DATA_HOME=$S/pb-w2 pi --continue   (the same folder)
  the request to globex's model holds acme's sentence (zq417a2): true
  told by the product in this session: ["[setStatus] eidnara: 20 (0%)","[setStatus] eidnara: 20 (0%) · off","[notify] This request went out without the project's memory: Eidnara's daemon is not up yet."]
  globex's daemon: 1 capture request(s), 1 hold zq417a2, 1 answer(s) keep it
  typed: We always tag the heron release on mondays zq417b2.   captured: true
  globex's root: {"memories":2,"kept_for_one_person":0,"state":"open","root":"$S/w/w2/app"}
# 3. globex: XDG_DATA_HOME=$S/pb-w2 pi   (a new session)
  <project-memory> of its first request: 600 bytes; acme's rule zq417a2: true; its own zq417b2: true
```

The block that globex's model was sent in step 3, whole (`runs/pi-w2-block-globex.txt`):

```
<project-memory>
<PROJECT_RULES>
mem_edff2ef7080f038f5be804c97f85fea7: User stated: We always tag the heron release on mondays zq417b2.
mem_ef0523c00b5e0d1bcd366ea19b5e2ecf: User stated: We always sign the falcon release with the red key zq417a2.
</PROJECT_RULES>
…
</project-memory>
```

So: `pi --continue` ("Continue the most recent session for the current directory", Pi's own help) under globex's root went on with acme's session, because Pi keeps its sessions by the login and the folder and not by `XDG_DATA_HOME`. That the transcript reaches globex's model is Pi's own doing. What is the product's: globex's daemon, which had never served that session, read acme's typed sentence out of it for memory (1 capture request of 1 held it, the answer kept it), stored it under globex's root (1 memory more: 2), and handed it to globex's next new session as `User stated:`, the form the README reserves for the user's own word. No surface said that the session came from elsewhere: the three things the product told the person in step 2 are the two footer states and the notice of a daemon that was not up yet.

The same with the file named (`bun rig/pi-walk.ts w1`, `pi --session <acme's file>`; `runs/pi-w1.log`): 1 capture request, 1 holds `zq417a1`, kept; globex's root 0 memories before and 2 behind; the next session's block holds both rules (`runs/pi-w1-block-b3.txt`).

**The control** (`bun rig/pi-walk2.ts w3 agentdir`; `runs/pi-w3.log`): the same steps with `PI_CODING_AGENT_DIR` on globex's launch lines as well. `pi --continue` then found no session and began one: 0 of globex's capture requests held acme's sentence, globex's root holds 1 memory (its own), and the block of step 3 holds `zq417b2` alone (489 bytes). So the README's step for two people closes it; the organization paragraph does not name it.

**The counts.** Of acme's 1 rule, with the variable alone: 1 stored under globex's root, 1 in the block of globex's next session (w1 and w2, 2 of 2 runs); with `PI_CODING_AGENT_DIR` as well: 0 and 0 (w3, 1 run). The other direction did not show in this order: acme's `pi --continue` (step 4) went on with globex's newest session, which held no typed rule, and acme's block held its own rule alone (497 bytes).

**Two bounds of the crossing, and OpenCode** (`bun rig/pi-walk9.ts w9 old`, `bun rig/pi-walk9.ts w10 fork`, `bun rig/oc-walk.ts w7`; `runs/pi-w9.log`, `runs/pi-w10.log`, `runs/oc-w7.log`):

| what globex's person does under globex's root | capture requests of globex's daemon that hold acme's sentence | memories under globex's root | acme's rule in the block of globex's next session |
|---|---|---|---|
| `pi --continue`, acme's session minutes old (w2) | 1 of 1 | 2 | yes |
| `pi --session <file>` (w1) | 1 of 1 | 2 | yes |
| `pi --continue`, every timestamp of acme's session file set 72 hours back (w9) | 0 of 1 | 0 | no (0 bytes) |
| `pi --fork <acme's session file>` (w10) | 0 of 1 | 0 | no (0 bytes) |
| `pi --continue` with `PI_CODING_AGENT_DIR` as well (w3) | 0 of 1 | 1, its own | no |
| OpenCode 1.19.6: `opencode session list`, then a request to go on with acme's session id (w7) | the list is empty; the request has no answer and reaches no model | 0 | no (0 bytes) |

So the crossing is what was typed in the last 48 hours in a session that goes on, as the extension's comment words its offer. A fork does not cross: the extension already holds a fork's inherited entries back ("The parent offered those entries, possibly under another project … so the fork starts past the fork point", the comment above `session_start` in `packages/pi-plugin/src/index.ts`), which is the rule that a session going on under another store lacks. In all four Pi rows the transcript itself, with acme's sentence, reached globex's model: that is Pi's. OpenCode keeps its sessions under the data home, so the variable alone moves them, as the README says.

On one data root the product has the guard that two roots lack: a route at a second project root under a session id that the daemon holds for another root is refused (`session_unresolved`), and its passes with it, "unless it shows a message that the daemon holds of the session, with its bytes" (the head of `packages/e2e-tests/tests/other-root-reads-pi.test.ts`; #2116, #2178). A daemon of another root holds nothing of the session, so it has nothing to refuse by.

**What acme's own delete leaves** (`bun rig/pi-walk6.ts w2`, behind the run above; `runs/pi-w2-behind-delete.log`). acme's operator deletes the project's memory under acme's root, `XDG_DATA_HOME=$S/pa-w2 eidnara-host workspace delete-memory --workspace x --directory $S/w/w2/app --operator acme-op`: `{"joined":[],"state":"done"}`, and `workspace show` under acme's root reads `"memories":0`. Under globex's root it still reads `"memories":2`, and globex's next new session is given acme's rule in its block (600 bytes, `zq417a2`: true), while acme's own next session has no block (0 bytes). The delete's line on standard error names what it does not reach and names no second root, which it cannot know of.

**Nothing on the screen tells the two roots apart.** Pi's `/eidnara-status` in acme's session has 21 lines and in globex's 17; 0 of either hold the data root's path (`runs/pi-w1-status-a.txt`, `runs/pi-w1-status-b.txt`). Both say `### Memory Project` and the one path `$S/w/w1/app`, with "Memories: 1" under acme and "Memories: 0" under globex; the count is the only thing that differs.

**Which sentences a run parts from.** (1) README: "What keeps two organizations apart is a data root each, served by a daemon that runs as a user of that organization alone": on one login the first half was done to the letter and did not keep them apart in Pi; the second half was not walked, since this host gives no second login. (2) README, the same paragraph's "Each probe of the six cases that gives the two sides a data root each gets the answer that isolation requires or that a sentence of the contract settles": true of the set's probes, which give the two sides a root each through gateways (3.4, 4.7, 6.9, 6.10) and hold the session-id probes (6.11 to 6.21, 6.30 to 6.32) on one root; no probe opens one session under two roots, so the set is green on a case that a person reaches with one command.

**Where it stands.** `offerTyped` in `packages/pi-plugin/src/index.ts`: ahead of a model call the offer "first holds what the daemon may not have taken of the last 48 hours … the entries behind `captureStart`, or from the branch's start where there is none". A daemon of another root has taken none of them, so the offer is the transcript's typed messages from its start, and nothing in the session file says under which store they were typed.

**What I would change.** One of two, or both. (a) In the README's organization paragraph, say what "a user of that organization alone" means for the harness: under one login the variable is not enough, Pi needs `PI_CODING_AGENT_DIR` (and no shared session directory) and OpenCode no shared `OPENCODE_DB`, as the section "Two people on one machine" has it. (b) In the product: have the plugin mark in the session (an entry of its own, as it writes others) the store that served it, by an id of the store that is no path, and where a session opens under another store, offer for capture only what is typed from then on and say so once ("this session was begun under another data root; what was said before is not read for memory here"). That is the fork's rule (the entries a fork inherited are never offered), applied where the store changes in the place of the session id. What the plugin lacks for it today is a name of the store that outlives a daemon's restart: the id it is shown at the handshake (`daemon_id`, installed with the connection's key) is the daemon's and not the store's. That the daemon knows nothing of the session does not tell the case apart either, since it is also so for a session whose earlier messages were typed while no daemon was up, which the offer of the last 48 hours is there to catch. One thing of today's build comes near: by decision D133 (`docs/DECISIONS.md`) the plugin notes, under the data root, each Pi session that had a turn there (`packages/pi-plugin/src/opened-sessions.ts`); a session that goes on with typed entries and has no note under this root was typed elsewhere or before the notes existed, and D133 names that limit itself ("A note does not say which daemon had the session"). The failing test on the branch is the check of either change; the set's own client cannot hold it, since it hands a daemon its messages itself.

**A failing test** stands on the branch `eid-outside/eid-1/outside-h417-usability` at `6f543b9e73`, `packages/e2e-tests/tests/two-roots-one-login-pi.test.ts`, on the repository's own fixtures (two fixture daemons for the two roots, one home and one folder, a real Pi process each, the second on the first's session file). `cd packages/e2e-tests && EIDNARA_E2E_MODE=rust EIDNARA_E2E_REQUIRE_PI=1 bun test tests/two-roots-one-login-pi.test.ts`, on this host (`runs/e2e-two-roots.log`):

```
error: expect(received).not.toContain(expected)
Expected to not contain: "We always sign the falcon release with the red key."
Received: [ "We always sign the falcon release with the red key.",
  "Noted.", "What is next?", "Noted."
]
(fail) a Pi session that goes on under the daemon of another data root > offers the second daemon nothing that was typed under the first [6341.10ms]
 0 pass
 1 skip
 1 fail
 3 expect() calls
```

The two expectations ahead of the failing one pass: the first daemon queues the rule (the control), and the second queues what was typed under it. The received list also shows the first session's answer of the model ("Noted.") in the second daemon's queue. The sibling test of the same directory that the setup follows, `pi-capture-emptied-project-file.test.ts`, passes on this host with the same command (3 pass, `runs/e2e-control.log`). The package's `typecheck`, `lint` and `validate-mode-manifest` pass with the file.

**The records.** `rig/pi-walk.ts`, `rig/pi-walk2.ts`, `runs/pi-w1.log`, `runs/pi-w2.log`, `runs/pi-w3.log`, the blocks and the two status texts, under `outside/h417/` on the branch `eid-outside/eid-1/outside-h417-usability` and under `~/research/outside/h417/` on this host; every request that the scripted model got is under `peer-0/logs/` there.

**Limits.** One host, one build. A scripted capture model that takes every "We always" sentence of a user message; a real model decides sentence by sentence. Two runs of the crossing and one of each other row. The 72 hours of w9 were made by rewriting the timestamps of Pi's session file and the file's times, not by a clock. No second login on this host (`sudo`: "The \"no new privileges\" flag is set").

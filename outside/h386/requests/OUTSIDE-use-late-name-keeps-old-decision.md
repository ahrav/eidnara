OUTSIDE use: a correction typed after the person named herself leaves the old decision current for the host's task

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h386 (use, usability), statement O5.5, host x86_64, 00:10 to 00:25 UTC on 31 December. Build: the default branch's tip `f33db02f65648f12846cb86cc0eedf018649dc23`, `eidnara-host` and the example `resumed_task` built by the header of `packages/e2e-tests/scripts/typed-walk.ts`, Pi and OpenCode 1.19.6 as that walk pins them, the walk's scripted model. Instrument and records: branch `eid-outside/eid-1/outside-h386-usability` (7f9306c6ce), `packages/e2e-tests/scripts/h386-named-walk.ts` and `outside/h386/runs/`; a copy under `~/research/outside/h386/`.

**The case.** One person, one project. She types a decision in the first harness with no `principal` in her user file. Then she does what the README's Configuration section tells a person to do ("name yourself in the user configuration": `"principal": "alice"`). The daemon is restarted, she opens the second harness, is given the decision, and types the correction. The daemon is restarted, she opens the first harness again. A host's task (the example `resumed_task`) that used the decision and was stopped half way is started again. This is the statement's story with one ordinary act added between the decision and the correction. The instrument's name for it is the schedule `naa`.

**The command** (from `packages/e2e-tests`, with the five build lines of the typed walk's header done):

    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of the run> H386_OUT=<a directory for the records> bun scripts/h386-named-walk.ts naa:Pi:root naa:Pi:bare naa:OpenCode:root naa:OpenCode:bare

**What I saw**, the same in 16 of 16 cell runs (Pi first and OpenCode first, a checkout's root and a folder with no repository, 4 cells in each of run1 and run2 and 8 in run3), about 12 s a cell:

1. The second harness's first request holds the decision (retrieved: met).
2. At the correction neither harness showed its user anything: `opencode showed its user: []`, `pi showed its user: []` (the `steps` of each record; Pi's requests to its screen and OpenCode's toasts).
3. The first harness's next request holds both values, with no word on which is newer (`after.block`, `run3/naa-Pi-root.json`):

        <PROJECT_RULES>
        mem_502e0a5ac8370cd8212793b18c5a62f5: (for this user alone) User stated: Name every temporary file with the prefix kw83.
        mem_3a6e73079747056c0f0049eb55eabc5b: User stated: Name every temporary file with the prefix zq17.
        </PROJECT_RULES>

4. The host's resumed task prints the old decision, told `content`, in each of its four ways of naming the person (begun without `--principal` or with `--principal alice`, started again without or with): 64 of 64 starts. Word for word (`resume_n_n`):

        XDG_DATA_HOME=<data root> resumed_task <home>/task-n.json <place> 'temporary file prefix' <eidnara-host> gateway
        {"content":{"category":"PROJECT_RULES","rationale":"Name every temporary file with the prefix zq17.","summary":"User stated: Name every temporary file with the prefix zq17."},"key":"mem_3a6e73079747056c0f0049eb55eabc5b","revision":1,"source":"memory","told":"content"}

   Its standard error holds `"outcome":"bound"`, `"outcome":"content"` and no line of the task's own. Status 0.
5. The tool mode bound as the README's first launches are (`"versions":[1]`) finds the decision alone, with no label; bound as alice with `"versions":[1,2]` it finds both, the correction with `"scope":"principal"` and the decision with `"scope":"workspace"`, neither labelled.

So the statement's last clause is not met in this case: the resumed task does not find the correction and uses the old decision in its result, and the Read that it trusts says `content`.

**Why.** The extractor was offered the decision with `"can_replace":false` and the correction was stored beside it for alice alone (`extractions` in each record). `crates/daemon/src/kernel_routes/project.rs:130`, `may_change`: "Where the route names a principal, a row of the workspace is not [its own to change]: others read it. Capture keeps to this."; `crates/daemon/src/memory_capture.rs:6232` sets `can_replace` by it. The rule is right for two people. For one person who set her name late it turns her own correction into a second rule.

**What the documents say.** The README says the rule: "a correction of another person's rule, or of what you said before you set the name, is kept for you alone and leaves the old memory as it is: `/eidnara-memory-mark mark_stale <object_id>` takes one of the project's out of everybody's block." (Configuration). No document says what follows for a host. Three sentences read otherwise to a person in this case:

- `docs/portable-contract.md`, near line 595: "Only a Read that answers `content` confirms the text as current at the revision and in the state it read." The Read answers `content` for a text that its author corrected in the other harness.
- The header of `crates/portable-conformance/examples/resumed_task.rs`: the task "goes on from the record it used: it asks the memory what that record says now". It asked, and was told the old value.
- The header of `typed-walk.ts`: it "Shows ... whether the correction typed there is what the first harness and the gateway's tool mode find behind the next restart." Its ten cells set no name; with a name set between, neither finds the correction alone.

**The cure that the README names, walked** (`cure` in `run3/naa-*.json`; the person types `/eidnara-memory-mark mark_stale mem_3a6e…` in the first harness, which answers "Disposition active -> stale"):

- the first harness's next block holds the correction alone;
- the task started again without `--principal` ends with status 1 and the lines `resumed_task: the record is gone or marked outdated; finding again` and `resumed_task: only a record marked `outdated` is left; no result` (4 of 4 cells, both state files);
- the task started again with `--principal alice` prints the correction, told `content` and never `changed` (4 of 4 cells, both state files);
- the tool mode under version 1 still finds the decision, now with `"label":"outdated"`, and nothing else.

So behind the README's cure a host that does not state the person's name has no result, and a host is never told `changed`.

**The cure that works, which no document names for this case** (`run3/naa-*-restate.json`): the person takes the name out of the user file and types the correction once more in the first harness. The project's decision is then replaced: the block holds the correction alone, the tool mode finds the correction alone under both bindings, and all four starts of the task print the correction, told `changed` (4 of 4 cells). The README names this act only for another purpose ("To share one rule with another named person, state it in a new session with the name taken out").

**The same with the name read by one harness alone** (schedule `nan`: the second harness has the name and the first does not, as where OpenCode's server was not restarted behind the change, which the README asks for, or where the two harnesses have two configuration directories): 8 of 8 cell runs. There the first harness's next block holds the old decision alone, the tool mode under version 1 the decision alone, and all four starts of the task print the decision, told `content` (32 of 32). The correction said once more in the first harness brings every reader to it (`run3/nan-*-restate.json`).

**What I would change.**

1. Say it when it happens. Where a session that names a person stores a statement beside a project's rule that the extractor named as replaced, tell the user once in that session: the correction is kept for her alone, the project's rule with its id still stands for every other session and every host, and the two ways on (mark it stale, or say it again with the name taken out). Today the only sign is the list, which she has no reason to open.
2. Give the old record a caution where the same store holds a principal's record that was stored as its replacement: the label `disputed` on the project's rule for Find and Read would let `resumed_task`, the tool mode and the block say that the decision is contested. Today it is served with no label under version 1 and version 2.
3. In the README's Configuration paragraph that names `mark_stale`, say what a host's task and the tool mode read behind each cure, and name the cure that keeps `changed` (the correction stated with the name taken out).
4. A cell `naa` in the typed walk, in both orders, so that the walk shows the limit as it shows the two it has.

**What this leaves unestablished.** The model is scripted: its extractor named the project's rule as replaced though the prompt offered it with `can_replace` false; a provider's model that keeps to the prompt names none, and the store ends the same (two rules). One host, the fixture daemon of the typed walk, each cell from a fresh data root; the README's Install block was not walked. The name was set by the harness's own configuration file as the walk writes it, not typed into a file by hand.

**Additions** (a sentence of the README that these runs contradict, the notice that exists for a correction and is not sent here, an extractor that keeps to the prompt, the correction said again, the person who stays in the session): `OUTSIDE-use-late-name-additions.md`.

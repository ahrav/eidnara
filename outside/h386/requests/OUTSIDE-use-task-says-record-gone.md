OUTSIDE use: started again without its name, the host's task says that the record is gone, and the record stands

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h386 (use, usability), statement O5.5, host x86_64, 00:12 to 00:50 UTC on 31 December. Build: the default branch's tip `f33db02f65648f12846cb86cc0eedf018649dc23`. Instrument and records as in my first finding: `packages/e2e-tests/scripts/h386-named-walk.ts` and `outside/h386/runs/` on the branch `eid-outside/eid-1/outside-h386-usability`; `~/research/outside/h386/`.

**The case.** The person has named herself from the start (`"principal": "alice"`), which is the one schedule in which the statement is met for a named person. The decision and the correction are hers alone. The host's task, the example `resumed_task`, is begun with `--principal alice`, stopped half way, and started again behind the correction and two restarts of the daemon. Where the second start names her again, it prints the correction, told `changed` (10 of 10 cell runs of the schedule `aaa`). Where the second start leaves the name out, as a second launcher, a unit file or a line from the shell's history can, this is what the task says, word for word, with status 1 (`resume_p_n` in `run2/aaa-Pi-root.json`, the same in 15 of 15 cell runs of `aaa` and `aan`, both orders, a checkout's root and a folder with no repository):

    XDG_DATA_HOME=<data root> resumed_task <home>/task-p.json <place> 'temporary file prefix' <eidnara-host> gateway
    {"event":"answered","request_id":"c1","outcome":"bound",...}
    {"event":"answered","request_id":"c2","outcome":"missing",...}
    resumed_task: the record is gone or marked outdated; finding again
    {"event":"answered","request_id":"c3","outcome":"complete",...}
    {"event":"input_ended"}
    resumed_task: the Find named no result

The record is neither gone nor marked: the same state file, started again with `--principal alice` a moment later, prints `{"content":{...,"summary":"User stated: Name every temporary file with the prefix kw83."},...,"told":"changed"}`. No line names the name as the cause, and the gateway's log reads `bound`, `missing`, `complete`, which is what a deleted record gives.

**What the documents say.** The header of `crates/portable-conformance/examples/resumed_task.rs` at the tip says it of itself: "Both starts of one task have to name the same store, the same project behind the directory and the same principal. The task does not check that: under another binding the saved pair can read `missing` though its record stands." And it tells a host what to do behind that word: "a host that goes on drops a pair that reads `missing`"; the tool mode's listing says the same ("For `missing`, drop the saved key without inferring why it is missing."). So a host that is built from the example and keeps to both sentences drops the key of a standing record at the one start that forgot the name, and its task has no result though the correction is there. The example is the tree's answer to "what does a task that was killed send when it starts again" (seat h288's third finding), and a developer copies it.

Where the decision is hers and the correction is the project's (`ann`, `ana`, `asa`, `ara`, 28 cell runs), the same second start without the name prints the correction, told `missing`: the line "the record is gone or marked outdated; finding again" is said of a record that stands there too.

The first start without the name is a stop of the same kind but a documented one: `resumed_task: the Find named no result`, status 1 (46 of 46 cell runs in which the decision is hers). The README says ahead of it: "Where your configuration names a `principal`, the rules kept under it are read only with that name and with version 2 among the Bind's `versions`." The README's list of causes for that phrase (the outcome, `enabled`, `config warning`, the query's word, the workspace) does not hold the name.

**A prototype** (commit 905aec62fa on my branch; `~/research/outside/h386/resumed-task-checks-its-name.patch`, 138 lines, applies to the tip): the state file keeps the principal of the first start, where one was given, and a second start under another name or under none ends ahead of its gateway with a phrase of its own:

    resumed_task: the task was begun under another principal

A state that was saved with no name has no new member, so the state files of the typed walk and of every test stay byte for byte as they are. The header's paragraph and its list of phrases say the new rule.

- `cargo +1.98 test -p daemon --test portable_build --locked resumed`: 5 passed with the prototype (66 s).
- The same command with the tip's example under the changed tests: 2 failed, with the lines of this finding: `left: (1, [], ["resumed_task: the record is gone or marked outdated; finding again", "resumed_task: the Find named no result"])` against `right: (1, [], ["resumed_task: the task was begun under another principal"])` behind the real gateway, and `left: (1, [], ["resumed_task: the gateway did not start"])` in the scripted row, which shows that the check comes ahead of the gateway.
- `cargo +1.98 test -p daemon --test portable_gateway --locked resumed`: 2 passed. `cargo +1.98 clippy --locked -p portable-conformance --examples -- -D warnings` and `cargo +1.98 fmt --all -- --check`: clean.
- One test of the tree started one state file under no name and then under alice, to read the two Binds; it now writes a state of alice's ahead of its second start.

**What I would change, beside the prototype.**

1. The README's list of causes for `the Find named no result` names the principal as a cause, with the argument that cures it.
2. The sentence for `missing` in the example's header and in the tool mode's listing says the one inference that is safe: a record that reads `missing` may stand under another binding, so a host checks its binding (the store, the project, the name) before it drops a key that it began under another start.

**What this leaves unestablished.** The prototype checks the name alone. A second start that names another store or another directory still reads `missing` for a standing record and then finds again in the other project, where a record of that project that matches the query would be printed as the task's result with `told` reading `missing`; I did not run that. A state file that an earlier build saved under a name has no member for it and is refused by the prototype where the second start names the principal: the example has been in the tree since 30 December and no release ships it, so I added no reading of the older form.

**Additions** (the ticket in work that stands nearest, #2426, and the prototype as it stands at commit 4a6cec56ec, which replaces what this request says of its first form): `OUTSIDE-use-two-findings-additions.md`.

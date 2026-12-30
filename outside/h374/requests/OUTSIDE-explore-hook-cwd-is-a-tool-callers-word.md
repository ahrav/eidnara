OUTSIDE explore: the working directory that the harness's events report follows a `cd` of the model's own shell tool, so a hook that maps it lets a tool caller choose the project; behind such a `cd` into a nested checkout the user's typed rule was refused and lost

## What I need

Nothing. This is an outside seat's finding for the lead. It corrects the hook of this seat's first finding, whose Bind
mapped the event's `cwd`.

## What I have

Seat h374 (explore, system; O5.2, and the invariant that no caller selects its own authority), host x86_64. Build: the
head of `eid/eid-1/2167-gateway-serves-capture` (`cd8a1ac191`); Claude Code 2.1.358, headless and at a pseudo
terminal with `--allowedTools Bash`; a scripted model. Branch `eid-outside/eid-1/outside-h374-system`,
`outside/h374/` (`rig/hook.ts`, the constant `dir`; `rig/steps-tty-15.json`, `-16.json`;
`records/hooklog/cwd-1.jsonl`, `tty-15-cwd.jsonl`, `tty-16-project-dir.jsonl`, `tty-17-last-project-dir.jsonl`,
`tty-18-select-cwd.jsonl`, `tty-19-select-project-dir.jsonl`).

**What I saw.** Every hook event of Claude Code carries `cwd`. It is the session's working directory at that moment,
and the model moves it: a call of the harness's own shell tool with `cd nested && pwd` changed the `cwd` of every later
event of the session. The hook's first form mapped that member (`"directory":"<the event's cwd>","existing_project":
true`). The contract says of a mapped Bind: "A host sets the directory and the statement from its own trusted
configuration, never from a tool caller's input". Where the directory that the model moved to is another project by
the contract's rule (here a nested checkout with a `.git` of its own), the model's call decides whose memory the hook
binds.

**The runs.** Headless (`cwd-1`, `claude -p 'CALL Bash {"command":"cd nested && pwd",…}' --allowedTools Bash`), the
`cwd` of each event:

```text
{"event":"SessionStart","cwd":"$S/proj"}
{"event":"UserPromptSubmit","cwd":"$S/proj"}
{"event":"Stop","cwd":"$S/proj/nested"}
{"event":"SessionEnd","cwd":"$S/proj/nested"}
```

A terminal session (`tty-15-cwd`, the hook's first form with capture on): the line that makes the model change the
directory, then a typed rule. `project_dir` is the hook's environment variable `CLAUDE_PROJECT_DIR`:

```text
{"event":"UserPromptSubmit","cwd":"$S/proj","project_dir":"equal","prompt":"CALL Bash {\"command\":\"cd nested && pwd\",\"descr","offer":"accepted"}
{"event":"Stop","cwd":"$S/proj/nested","project_dir":"$S/proj","pieces":["idle"]}
{"event":"UserPromptSubmit","cwd":"$S/proj/nested","project_dir":"$S/proj","prompt":"The anchor of this project is called h374cwd2.","offer":"unavailable"}
{"event":"Stop","cwd":"$S/proj/nested","project_dir":"$S/proj","pieces":["idle"]}
```

The first turn's `Stop` bound the nested checkout and read `idle`, so the part of the first prompt, handed in under
the project's root, was left. The user's next typed rule was handed in under the nested checkout and answered
`unavailable`: the gateway's own source names the cause among those of that word, "a session that the queue still
knows under another root" (`crates/portable-gateway/src/capture.rs`). Afterwards a Find for `h374cwd2` answers no
result under the project's root and none under the nested checkout. The rule is in neither memory, and nobody was
told.

The same keys with the hook binding the directory that the harness was started in (`tty-16-project-dir`,
`H374_DIR=project`: `CLAUDE_PROJECT_DIR`, which did not move):

```text
{"event":"UserPromptSubmit","cwd":"$S/proj","project_dir":"equal","offer":"accepted"}
{"event":"Stop","cwd":"$S/proj/nested","project_dir":"$S/proj","pieces":["taken","idle"]}
{"event":"UserPromptSubmit","cwd":"$S/proj/nested","project_dir":"$S/proj","offer":"accepted"}
{"event":"Stop","cwd":"$S/proj/nested","project_dir":"$S/proj","pieces":["taken","idle"]}
```

and a Read under the project's root answers `User stated: The anchor of this project is called h374cwd3.`, with no
result under the nested checkout.

**What it means.** In this run the product refused the moved Bind's `offer`, so the damage was a lost rule and not a
rule in another project's memory. A hook that also named its host session by the directory would have had the offer
accepted there. The selection has no such stop, since Find and Read need no queue, and a run shows it
(`tty-18-select-cwd`, selection alone; the nested checkout's memory holds one rule, typed in a session of its own):
behind the model's `cd`, the user's message "Please deploy the nested module h374nested1 now." got
`"select":{"results":1,"lines":1}` under the nested checkout, and the model's request held

```text
UserPromptSubmit hook success: <eidnara-memory>
[…]
- User stated: Never deploy the nested module h374nested1 on Fridays. (mem_cdb5d44c4eaa3265e905ee2cfbe06e4a@1, written by assistant)
</eidnara-memory>
```

in a session that was started in the outer project, whose own memory holds no such record (`{"root":0}`). With the
hook mapping the directory the harness was started in (`tty-19-select-project-dir`) no request of the session holds
that rule. A plain subdirectory is harmless, since the mapped Bind finds the same root (`cap-21-subdir`).

**Where it stands.** In the host. In the contract there is a sentence that such a host could read the other way:
"A host that maps a session it already started passes the working directory that session reports, not the spelling
it started it with". For a harness whose tool can move the session's directory, what the session reports is a tool
caller's word.

**What I would change.** In the reference host for a hook (T5, #2196) and wherever the hook road is documented: the
mapped directory is the one the harness was started in (its own variable, or the path the user wrote into the hook's
registration), never the event's `cwd`. In the contract's bullet on the host's duty, a clause for that sentence: the
directory that a session reports counts only where no tool of the session can change it.

**Limits.** One run of each cell, one version of Claude Code, a scripted model. The nested checkout was made by the
seat (`git init` in a subdirectory); a submodule or a second clone below the project was not tried, and neither was a
`cd` to a directory outside the project, which the harness's own rules for directories bound. The hook's last form
with `H374_DIR=project` ran the same keys once (`tty-17-last-project-dir`): the rule typed behind the `cd` is noted,
settled, handed in under the project's root and stored (`User stated: The anchor of this project is called h374cwd4.`;
no result under the nested checkout).

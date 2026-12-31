OUTSIDE use: additions 2, a fourth cause of the same `missing`, and what the prototype costs

## What I need

Nothing. This is an outside seat's addition for the lead, behind `OUTSIDE-use-additions-1.md`.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. The tip is `3e3647d13c315b07269661fe9cf0387a148b221d`; the prototype stands at `a9271ad0e2` on `eid-outside/eid-1/outside-h412-ergonomics`, with the records in `outside/h412/` at `cff71fb8cb` and under `~/research/outside/h412/`.

**1. Memory turned off between the two starts reads as a record that is gone** (`out/tip-daemon-by-hand/memory-off.txt`; the tip's real daemon, by hand, one round). The task was begun, the daemon stopped, the user's file written as the README writes it, `{ "memory": { "enabled": false } }`, the daemon started, and the task started again. The tip's example, status 1:

```
{"event":"answered","request_id":"c1","outcome":"bound","duration_us":9140,"wait_us":712,"data_root":"/data/tsw/tmp/h412.3Lvk/t/data"}
{"event":"answered","request_id":"c2","outcome":"missing","duration_us":971,"wait_us":60}
resumed_task: the record is gone or marked outdated; finding again
{"event":"answered","request_id":"c3","outcome":"complete","duration_us":693,"wait_us":16}
{"event":"input_ended"}
resumed_task: the Find named no result
```

With the file taken away and the daemon started again, the same start prints the record, told `content`. The contract says that no answer tells of the switch, and the place that does tell is the daemon's log, which reads well: `2026-12-31T06:30:54Z daemon: the user's configuration file <config>/eidnara/eidnara.jsonc was read whole and turns memory off`. So the wrong sentence now has four causes that I or h386 ran, none of which is a record that is gone: another principal (h386), another directory, another data root, and memory turned off. It is the third case of the contract's row ("hidden from the binding"). The prototype's sentence covers it in words ("it is gone, or this start reaches another memory than the first") and cannot name it; one clause more, that the daemon's log says whether memory is off, would send the reader to the one place that knows. A daemon that a unit starts with another `XDG_CONFIG_HOME` than the person's reads another user file by the same rule; I did not run that start.

**2. A moved or renamed folder is the row `b8`.** The README says it of the harnesses ("A project is the path of a folder, not a repository ... a checkout you moved or renamed ... starts with an empty one"), so a unit that is brought to the new path binds an empty project: the tip says that the record is gone and that the Find named no result, and the prototype says that the directory is another.

**3. What the prototype costs, beside what `OUTSIDE-use-table-1.md` and the first additions name.**
- A false alarm by construction, not run: a second start that names a directory below the checkout of its first start, in the same project, whose record really is gone, ends with 1 and "under another directory than the first start's", where the tip finds again and would be right. The example compares the directories' real paths, since the project root is the gateway's to find, and one rule should have one owner; a `project_root` on the log's `bound` line would let a host compare what the gateway found.
- The state file's two forms are read by both builds of the example (`out/tip-daemon-by-hand/state-forms.txt`): the tip's example reads a state with `first` and prints the record, and the prototype reads the tip's state and checks nothing.
- The tree's own walk reads the same with the prototype as at the tip, line for line: `bun scripts/typed-walk.ts`, "8 cells as expected, 2 of them known limits", status 1, which is seat h369's finding of 30 December and stands (`out/control/`, `out/control-prototype/`).
- One commit more, `a9271ad0e2`: five sentences in the README beside its one sentence on the example, for an operator whose unit or crontab line starts it again. The README's test of the install text and the tool mode's tests that read the README pass with it (1 and 29 passed).

**4. The checks of GitHub.** Read once at 06:31 UTC for `cff71fb8cb`: no check had run on the branch's head.

**5. To `OUTSIDE-use-second-start-other-directory-prints-old-decision.md`: where the wrong result needs a typed rule.** I ran the row `b8x` by hand on the tip's real daemon as well (`out/tip-daemon-by-hand/other-folder.txt`): two folders with no repository, the corrected rule seeded into one and the old one into the other by `gateway --seed` with `"source_kind":"user"`, the task begun in the first and started again with the second. There the tip's example ends with 1, `resumed_task: the record is gone or marked outdated; finding again` and ``resumed_task: only a record marked `inferred` is left; no result``: every record that the seeding mode writes is served with that label, and the example takes no labelled record behind a `missing`. So the old decision with status 0 is printed where the other directory holds a record with no label, which is what a rule that the person typed in a harness is (8 of 8 in the walk's tellings), and not where its records came by the seeding mode. The sentence is wrong in both: the record of the first folder stands. The prototype's example ends with 1 and ``the record reads `missing` under another directory than the first start's; no result`` on the real daemon as on the fixture.

**What this leaves unestablished.** Points 1 and 5 are one round by hand each. The false alarm of point 3 is an argument from the code and has no run.

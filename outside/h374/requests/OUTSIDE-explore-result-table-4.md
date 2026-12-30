OUTSIDE explore: result table, part 4 of 4: the rows that came behind the lead's reading of parts 1 and 2 (the hook's last form and its time)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h374; the builds, the rig and the place of the records are as part 1 names them. The lead's answers to parts 1
and 2 are of 23:13 UTC. Part 2 held 56 rows then; at 23:15 I appended rows 57 to 59 to that file, so they may be
unread. They stand here again, word for word, with one further row, so that this part is whole by itself. Part 3
(the cases, the sentences, the decisions, what failed, the limits) counts 59 rows and names row 60 nowhere; it holds
for row 60 as well.

| # | Cell | Build | What I did | What I saw | For O5.2 |
| --- | --- | --- | --- | --- | --- |
| 57 | `final-1` | A | the hook's last form, headless: a submit is only noted; at `Stop` a process of the hook's own settles each noted prompt by the session file's word, hands in and asks the work | the typed sentence: `"settled":{"handed_to_the_spool":1,…}`, `"from_spool":{"parts":1,"accepted":true}`, `taken`, `User stated: … h374final1.`; the harness's notice: `"dropped_as_the_harness_own":1`, `{"word":"h374final2","n":0}` | the notice is never handed in |
| 58 | `final-2` | A | the same with the selection off | the submit takes the hook 1 ms, the `Stop` hook 4 ms; the process of its own hands in and works in 190 ms; `{"h374final5":1}` | nothing of capture stands between a submit and the model's request |
| 59 | `tty-14-final` | A | the last form in a terminal session: a typed rule; a rule whose turn is interrupted with Esc; the input emptied; `/clear`; a line; `/exit` | at `SessionEnd` with `"reason":"clear"`: `"settled":{"handed_to_the_spool":1,…}`, `taken`; `{"word":"h374final4","n":1}` | the rule that row 51 lost is kept |
| 60 | `time-2` | A | the wall time of one headless run under five arms, 20 runs each, the arms turned each round (`bash rig/time-series-2.sh 20 out/time-2.tsv`); the prompt holds no marked word | medians: no hook 194 and 185 ms (the same arm twice; single runs 161 to 216), a hook that only writes its line 314, the first form 502, the last form 326; no run failed. The hook's own clock, 20 runs each: first form 17 ms at the submit (15 to 21) and 172 ms in the `Stop` hook (170 to 177); last form 1 ms at the submit and 4 ms in the `Stop` hook, and each of its 20 processes `taken`, `idle` | the last form costs a headless run 12 ms over a hook that does nothing, the first form 188 |

`time-2`, as `bash rig/stats.sh out/time-2.tsv` prints it (`records/time-2.tsv`):

```text
first    n=20 median=502 ms least=496 greatest=536 failed=0
last     n=20 median=326 ms least=321 greatest=375 failed=0
log      n=20 median=314 ms least=304 greatest=364 failed=0
none-a   n=20 median=194 ms least=162 greatest=216 failed=0
none-b   n=20 median=185 ms least=161 greatest=212 failed=0
```

What the row measures and what it leaves: the wall time ends when the harness exits. In the last form that is before
the hook's own process has finished the work, so the 326 ms hold no model time: the work's time is moved out of the
person's path, not saved. The two no-hook arms stand 9 ms apart at the median here (2 ms in `time-1`), which is the
spread to read the 12 ms against: the last form's cost over an idle hook is not told apart from none by this table.
The model is a script, so the first form's 172 ms in the `Stop` hook is the hook's own work around a model call of
about 120 ms and says nothing of a real model's seconds; row 52 set that time to 5 s and measured what it holds.

The finding behind rows 57 to 60: `OUTSIDE-explore-hook-last-form`.

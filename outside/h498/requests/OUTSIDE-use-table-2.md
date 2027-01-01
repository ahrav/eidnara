OUTSIDE use: the result table of seat h498, second part: six cells that came behind the first part

## What I need

Nothing. This is the second part of an outside seat's result table for the lead; the first part is `OUTSIDE-use-table`, which stands at its 15,000 characters.

## What I have

Seat h498 (use, usability; O4.5), the same build, rig and records as in the first part.

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| a late reply at the first opening behind the return: a sentence waited from before the off time, and the model answered the opening's capture call 100 s late | `v1-wait`, `turn-off-late`, `turn-on-late`, `v2-late-at-return`, `v3-after` (`p2`) | 90 s behind the call Pi said `Eidnara could not read your last messages for memory: the model's provider gave no answer. What still waits is tried again. `/eidnara-status` says how many.`; `/eidnara-status`: `4 messages wait to be read for memory`; the late answers found no reader (`"readerGone":true`, twice); at the next opening the sentence was read | 1 notice, 1 memory (`1 of 5 memories … with "qvx66"`), 0 twice | yes | yes |
| the prototype over `pi remove` and `pi install`, two sessions deleted meanwhile | `m1`, `m2`, `pi-delete-m2-while-removed`, `pi-delete-m1-while-removed`, `forget-two`, `n1-second-opening` (`p4`) | the first Pi said `Pi has no file any more of 2 sessions of this project. …` and claimed nothing in 40 s; `/eidnara-forget` and `yes` deleted the first; the second, left for a later Pi, was read at that Pi's opening | first session 0 of 1 read; second 1 of 1 read, 1 memory | the first yes; the second no: one opening's grace | in the prototype's request |
| a refused answer at the first opening behind the return: a sentence waited from before the off time, and the provider refused the opening's capture call | `x1-wait`, `turn-off-miss`, `turn-on-miss`, `x2-refused-at-return`, `x3-after` (`p2`) | Pi said `Eidnara could not read your last messages for memory: the provider refused the key. What still waits is tried again. `/eidnara-status` says how many.`; `4 messages wait to be read for memory`; at the next opening, with the provider back, the sentence was read | 1 notice, 1 memory (`1 of 6 memories … with "qvx67"`), 0 twice | yes | yes |
| OpenCode, the model answers a capture call 100 s late | `late1`, `late2` (`o2`) | the call was given up 90 s behind its start and the late answer found no reader; over the server's events no toast in 100 s; `/eidnara-status`: `4 messages wait to be read for memory`; read at the next start | 0 toasts, 1 memory (`1 of 2 memories … with "qvx68"`), 0 twice | yes for the effect; the gap shows on asking | - |
| OpenCode, the daemon hangs for 20 s (stopped and continued by signal) | `hang1` (`o1`) | the turn waited 5 s and went out with the block that the session had; one toast: `Eidnara memory capture: Not handed in for memory: Eidnara's daemon is still starting.`; behind it one capture request offered what was typed meanwhile | 1 toast, 1 memory (`1 of 8 memories … with "qvx69"`), 0 twice | yes | yes |
| OpenCode, `eidnara daemon stop` while a capture call waited for its answer (15 s) | `stop1`, `stop2` (`o1`) | `Daemon stop: stopped (stopped)`; the sentence went to the model three times (two answers found no reader) | 3 requests, 1 memory (`1 of 9 memories … with "qvx70"`) | yes | - |

With these the bet's own list is run whole: the off time and the return, the deletions inside it, the restart, the project's own file, and a late and a missing answer of the model at the first opening behind the return.

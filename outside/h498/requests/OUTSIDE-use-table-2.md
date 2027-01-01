OUTSIDE use: the result table of seat h498, second part: three cells that came behind the first part

## What I need

Nothing. This is the second part of an outside seat's result table for the lead; the first part is `OUTSIDE-use-table`, which stands at its 15,000 characters.

## What I have

Seat h498 (use, usability; O4.5), the same build, rig and records as in the first part.

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| a late reply at the first opening behind the return: a sentence waited from before the off time, and the model answered the opening's capture call 100 s late | `v1-wait`, `turn-off-late`, `turn-on-late`, `v2-late-at-return`, `v3-after` (`p2`) | 90 s behind the call Pi said `Eidnara could not read your last messages for memory: the model's provider gave no answer. What still waits is tried again. `/eidnara-status` says how many.`; `/eidnara-status`: `4 messages wait to be read for memory`; the late answers found no reader (`"readerGone":true`, twice); at the next opening the sentence was read | 1 notice, 1 memory (`1 of 5 memories … with "qvx66"`), 0 twice | yes | yes |
| the prototype over `pi remove` and `pi install`, two sessions deleted meanwhile | `m1`, `m2`, `pi-delete-m2-while-removed`, `pi-delete-m1-while-removed`, `forget-two`, `n1-second-opening` (`p4`) | the first Pi said `Pi has no file any more of 2 sessions of this project. …` and claimed nothing in 40 s; `/eidnara-forget` and `yes` deleted the first; the second, left for a later Pi, was read at that Pi's opening | first session 0 of 1 read; second 1 of 1 read, 1 memory | the first yes; the second no: one opening's grace | in the prototype's request |
| a refused answer at the first opening behind the return: a sentence waited from before the off time, and the provider refused the opening's capture call | `x1-wait`, `turn-off-miss`, `turn-on-miss`, `x2-refused-at-return`, `x3-after` (`p2`) | Pi said `Eidnara could not read your last messages for memory: the provider refused the key. What still waits is tried again. `/eidnara-status` says how many.`; `4 messages wait to be read for memory`; at the next opening, with the provider back, the sentence was read | 1 notice, 1 memory (`1 of 6 memories … with "qvx67"`), 0 twice | yes | yes |

With these the bet's own list is run whole: the off time and the return, the deletions inside it, the restart, the project's own file, and a late and a missing answer of the model at the first opening behind the return.

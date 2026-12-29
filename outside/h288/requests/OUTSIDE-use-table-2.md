OUTSIDE use: the table of telling by step, part 2 of 2: the four tellings by restart, the variants, the counts and the times

## What I need

Nothing. This is an outside seat's result table for the lead (seat h288, use, usability). Part 1 holds the install and the nine steps.

## What I have

72 tellings by the rig's `cell.ts` (one data root, one home and one folder each) and eleven by hand (one of them void by a fault of my own scripted model), on the release `eidnara-2026.12.28.4` (a932e6fb7, "rel") and the default branch's tip 64398ec5b ("tip"), 29 December 2026, host x86_64. R: the old decision's value stands at that place. M: the correction's. "Right at": seconds from the first command of the telling to the host's `RESULT` line with the correction, the typing done by the rig.

### C. The four tellings by the meaning of "a restart" (the correction typed as a sentence)

Each cell: seconds to the right result. In all 28 cells: step 2 R, step 3 R, step 5 R, step 6 M, step 8 M with `changed`, step 9 M in the block, the search and the list.

| Restart, twice in a telling | What I typed | What it said | Pi first, checkout | OpenCode first, checkout | Pi first, no repository | OpenCode first, no repository |
| --- | --- | --- | --- | --- | --- | --- |
| H, the harness closed and opened; rel | (close; open) | `Daemon status: running (healthy)` | 17.6 | 22.8 | 22.0 | 22.9 |
| H; tip | | | 20.1 | 20.7 | 20.1 | 20.8 |
| D, the daemon restarted; rel | `eidnara daemon restart` | `Daemon restart: running (started)`, 1.8 s and 2.2 s | 22.7 | 22.6 | 22.0 | 22.5 |
| D; tip | | | 21.7 | 22.2 | 21.4 | 21.6 |
| K, every process of the person ended with SIGKILL, the second time with the second harness open; rel | (kill), then at step 8 `eidnara daemon start` | step 8 first: `{"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"dial_failed",...}`, `host_task: the Bind was refused`; `eidnara daemon status`: `stopped (not_running)`, `Remediation: run_daemon_start`; then `Daemon start: running (started)` and the right result | 22.1 | 22.1 | 21.5 | 21.9 |
| K; tip | | | 21.6 | 22.0 | 22.3 | 22.1 |
| U, the release updated to the tip in place by the README's six steps, between the decision and the correction | `eidnara daemon stop`; `rm -rf node_modules package-lock.json`; `npm install`; `eidnara daemon stop`; `pi install`; `doctor`; `setup` twice | `stopped (stopped)`; manifest `52acc2a5...` then `5c330759...`; `stopped (already_stopped)`; `PASS 8 / WARN 0 / FAIL 0`; both setups exit 0; 128 s, of it `npm install` 114 s | 150.3 | 178.3 | 152.3 | 177.2 |

The same telling against itself (Pi first, checkout, H, tip, five times): 18.8 to 23.1 s; Pi first, no repository, four times: 17.3 to 22.7 s. I compare no two builds by these times.

### D. The variants

| Variant | Tellings | What differed | Outcome |
| --- | --- | --- | --- |
| `stale`: the README's other cure, `/eidnara-memory-mark mark_stale <id>` and the new rule stated without the old value; H, tip | 4 | Pi asks in a dialog, OpenCode answers `Nothing was written. To apply it, run: /eidnara-memory-mark mark_stale <id> --yes`; then `Applied` | 3 right at 17.6 to 27.4 s; the scripted model named the stale rule under `replaces`, so step 8 read `changed`. The fourth met the unread first sentence (below). |
| `dtool`: the decision recorded by asking the agent to use `eidnara_memory`; H, rel and tip | 8 | the tool answered `"served":"search_only"` (in 2 of 8, both Pi on the tip, `Error: The memory request was cancelled before it completed.` at the first message behind the start); the typed sentence was captured beside it | 8 right at 25.5 to 31.1 s; the typed correction replaced both |
| a checkout and a plain folder under the home directory; H tip and K rel | 8 | none | 7 right at 20.4 to 24.7 s; the eighth met the unread first sentence |
| repeats of H, Pi first | 16 | none | 15 right; the sixteenth met the unread first sentence |
| the unread first sentence, by itself (no act of mine) | 3 of the 64 above | step 2: `has no memory to list yet: 2 messages wait to be read for memory ... /eidnara-status says why` (tip), `has no memory to list. ... The daemon may read memory as off for this project.` (rel) | step 5: `No results found`. In the two with Pi first, Pi's next session read the waiting decision and it replaced the correction: step 9's list R. Finding `OUTSIDE-use-first-message-waits`. |
| `late`: the summarizer slow once while the first harness is open; H; rel and tip, both orders, both places | 4 | steps 2 and 5 as in the row above; the right value stated in the second harness and stored; the host's task started behind it | first harness opened again: the list R in both harnesses, the second harness's next block R; the host's task resumed: `RESULT: ... release branch only. [the Read of the saved pair answered changed ...]`. 4 of 4. Finding `OUTSIDE-use-late-decision-replaces-correction`. |
| `hand5`: no summarizer named at the decision (Enter at setup's question), named before the correction | 1 | Pi: `Memory waits for a model: run eidnara setup` | the same end as `late`, with nothing delayed. Finding `...-replaces-correction-2`. |
| `cut`: K at the worst moment, the power cut behind the agent's `Noted.` to the correction; tip | 4 | no list between | step 8 (after `eidnara daemon start`): `RESULT: ... release branch only. [the Read of the saved pair answered content: unchanged since the task read it]`; step 9: block, search and list R; no surface of the first harness or of the host said that a correction waits. Opening the second harness again read it (4 of 4), and the host's task then printed the correction with `changed`. |
| `hand8`: U into another install directory, the host's task left on the old gateway | 1 | `daemon_unreachable`, `another_build` | a loop of two notices. Finding `OUTSIDE-use-another-build-loop`. |
| `hand9`, `hand10`: each act one `pi -p` or `opencode run` | 2 | `1 message waits to be read for memory` | no memory at all. Finding `OUTSIDE-use-one-shot-says-waits`. |

### E. The counts

| Count | Number | Where |
| --- | --- | --- |
| Steps at which I had to guess | 5 of the 11 install steps; 3 of the 9 steps of a telling; a fourth with "every process ended"; a fifth with the update into another directory | part 1, the rows marked G; `hand8` |
| Tellings in which every step held (the decision retrieved, the correction in the next session of the first harness and in the host's resumed result) | 61 of the 64 tellings that had no fault put in | table C and the first four rows of D |
| Tellings in which the first sentence was not read while its session was open | 3 of those 64 (Pi first 2 of 40, OpenCode first 1 of 24); alone on the host 0 of 24; eight sessions at once 29 of 160 with Pi and 10 of 80 with OpenCode | `OUTSIDE-use-first-message-waits` |
| Steps at which the old decision was served where the correction should be | 0 in the 61. `late`: 5 in each of 4 tellings (the first harness's list, the host's result, and the second harness's next block, search and list). `hand5`: 3. The two unread tellings with Pi first: the list of step 9 in each. `cut`: 4 in each of 4 tellings (the host's result; the first harness's block, search and list), until the second harness was opened again. | table D |
| Tellings in which the resumed task printed the old value | 9: `late` 4 of 4 and `hand5` with the word `changed`; `cut` 4 of 4 with the word `content` | table D |
| Tellings in which the two harnesses disagreed about the project in a folder with no repository | 0 of 35 (a plain folder outside and under the home directory; in each the list of both harnesses named the one path) | tables C and D |
| Corrections that the second harness accepted and the first harness's next session did not have | 0 in the 61; 4 of 4 in `cut`, where the second harness's `Noted.` was all that it had said | table D |
| Seconds from the first command to the right result | H, D and K: 17.3 to 31.1, the median 22 (57 tellings); U in place: 150 to 178 | table C |

### F. What the tables leave unestablished

- The model is scripted. It answers in about 100 ms, names a replaced rule whenever the capture prompt's rule allows one, and never errs; a provider's model was not asked. Where a finding rests on the model's `replaces`, its request says so.
- No telling was typed into a terminal: Pi's RPC mode, OpenCode's server, `pi -p` and `opencode run` stood for the person's hands. What a terminal shows unasked (the footer, toasts, dialogs) I have as the texts those roads carry.
- One host, tmpfs under every data root, no `principal`, version 1 of the contract in the host's task, the summarizer and no other model work configured. The update was release to tip alone; the way back was not walked (seat h242's ground).
- The times are the rig's typing. A person's are longer by the typing and by reading; the order of the steps and their words are what the tables give.
- Further avenue, one line: a host's Read answers `content` for a record whose correction waits unread in a harness's queue (`cut`); the daemon holds that queue, and a source report or a word in Find's freshness could say that typed text of the project waits (region: `crates/portable-gateway/src/find.rs`, the capture queue's count per project; numbers: 4 of 4 `cut` tellings printed the old value with `unchanged`).

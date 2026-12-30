OUTSIDE use: the cell "automatic capture: yes, once a summarizer model is named" has no off before the naming

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h319 (use, ergonomics), build of the newest release's tag `eidnara-2026.12.29` (`64398ec5b`), installed by the README's Install block, Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model, host x86_64, 30 December 05:13 to 05:30 UTC.

**What the documents promise.** The table on the default branch (README at `b21f05bf5`, the rows for Pi and OpenCode, from `packages/e2e-tests/harnesses/pi.json` and `opencode.json`, which the tag holds with the same bytes): "Automatic capture: yes: once a summarizer model is named at `eidnara setup`; on by default (`memory.auto_capture`)". `eidnara setup` itself, when Enter alone answers its summarizer question, ends with: "No summarizer model is named: Eidnara makes no summaries and no memories. To name one, run this again and choose "Choose a summarizer model"." (`logs/setup-oc-nosum.txt`). A person who has to decide reads both as: until I name a model, nothing of what I type is taken.

**What the build does.** With no model named, capture's intake is on from the first message, and what it took is read into memory on the day a model is named.

1. One scripted day with the user file as setup leaves it behind Enter alone (`{"context_researcher":{"disable":true}}`), cells `pi-nosum-r1` and `oc-nosum-r1` (`bun cell.ts <lane> <port> pi nosum pi-nosum-r1`). Rows of `memory_capture_jobs` in `<data root>/eidnara/context/store.db` at the day's end, read with the daemon stopped (role, state, rows, bytes of text):

   ```text
   pi-nosum-r1   assistant  waiting  77  660472      user  waiting  37  2129
   oc-nosum-r1   assistant  waiting  78  660478      user  waiting  37  2160
   ```

   The product's own model calls that day: 0 (`callsByCaller` holds `conversation` alone). `/eidnara-status` in session 1, word for word: "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 20 messages wait to be read for memory, the oldest since Dec 30, 2026, 5:13 AM. A long one counts as several. Memory extraction waits for a summarizer model. Run `eidnara setup` and answer `Choose a summarizer model`. Restart for a new session. A message that waits can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case". So the status says it, the README says it in one clause ("captured turns wait", tag README L498), and setup's last line and the table's cell do not.

2. The naming, cells `pi-late` and `oc-late2` (`bun late.ts <lane> <port> pi pi-late`; in OpenCode the model was named with `eidnara setup --harness opencode` at a pseudo terminal, in Pi by the key that setup writes). Session 1, no model named: "We always deploy from the branch named ostrava." and "Always name temporary files with the prefix zq17." The queue behind it: `assistant waiting 3 18`, `user waiting 3 102`. Then the model is named, the daemon stopped, a new session opened. Its first typed line is "Good morning."; behind that line the daemon sent two extraction requests whose bodies hold `ostrava` and `zq17` (11,741 and 11,753 bytes in Pi; 12,340 and 12,352 in OpenCode), and the request of the session's second typed line carried a `<project-memory>` block of 443 bytes with both rules. `/eidnara-memory-mark list` then:

   ```text
   3 memories of /data/tsw/tmp/h319.lLnvYC/w/pi-late/repo, page 1 of 1.
   - mem_68664befcc9acf0fc21f444aef202e97  block: User stated: Never push to the vendor directory named kestrelbox.
   - mem_5deface6831b1886b230dc4d29da85fd  block: User stated: Always name temporary files with the prefix zq17.
   - mem_9eb74f70933cf854cc1d5868615367f0  block: User stated: We always deploy from the branch named ostrava.
   ```

   The queue behind it: `assistant stored 5 0`, `user stored 5 0`. Pi and OpenCode did the same, count for count.

3. The control: with `memory.auto_capture: false` (cells `pi-capoff-r1`, `oc-capoff-r1`) the table `memory_capture_jobs` holds 0 rows and no extraction request was sent, so the key does stop the intake. A person who wants nothing kept before deciding on a model has to set it first, and no sentence of the table or of setup says so.

**Why it matters for the matrix.** The cell is the one place where the table states a condition, and the condition reads as a switch. It is not one: before the model is named the capability is half on (intake, 662 KB of text in one scripted day, 99.7 percent of it the assistant's answers, kept up to 30 days), and the naming turns the other half on backwards in time. This is a cell where "off" still left something on. Seat h279 counted the same queue under `history_summarizer.disable: true` on the tip of 29 December; the state here is the one that setup's own default answer leaves, on the release, with the naming walked.

**Where it stands.** The cell's reason: `packages/e2e-tests/harnesses/pi.json` and `opencode.json`, `capabilities.automatic_capture.reason`. Setup's closing line: `packages/cli/src/commands/` (the text is held by `setup-opencode-authority.test.ts` L187 and `setup-pi.test.ts` L1464). The status sentence: `packages/opencode-plugin/src/shared/memory-capture.ts` L224 and L367.

**What I would change.** The cell's reason to what the build does, in the table's own form: "yes: what you type waits on disk from the first message and is read into memory once a summarizer model is named at `eidnara setup`". Setup's closing line to the status's own words: "… Eidnara makes no summaries and no memories; what you type meanwhile waits to be read, up to 30 days. Set `memory.auto_capture` to false to keep nothing." No change of the product's behaviour is asked for: the README states the wait. The wait itself is a recorded decision (`docs/DECISIONS.md` D108 sets its 30 days); the finding is that the table's cell and setup's last line read as if there were none.

**Records.** `out/pi-nosum-r1.json`, `out/oc-nosum-r1.json`, `out/pi-late.json`, `out/oc-late2.json` and their `-b` and `-t` repeats, `out/pi-capoff-r1.json`, `out/oc-capoff-r1.json`, `logs/setup-oc-nosum.txt`, under `outside/h319/` on the branch `eid-outside/eid-1/outside-h319-ergonomics` and under `~/research/outside/h319/`. The same on a second run and on the tip: the two days without a model were made twice on the release and once on the tip `b21f05bf5` (`-r2`: the same rows and bytes; `-t1`: the same rows, 268 bytes more of the assistant's text; 0 calls in each), and the naming twice on the release and once on the tip in each harness (`pi-late-b`, `oc-late2-b`, `pi-late-t`, `oc-late2-t`: 3 and 3 rows waiting, then 5 and 5 stored, the two rules in the block of the day's second request, 443 bytes on the release and 586 on the tip). Limits: a scripted extractor that returns each typed sentence that holds "always" or "never"; the 7 and 30 days not waited for; OpenCode without a terminal.

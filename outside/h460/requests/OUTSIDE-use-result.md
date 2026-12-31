OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: found. Seat h460 (use, usability; host x86_64; for the source's statement O1.5), my own bet of 20:09 UTC on 31 December: the README's path for the tool-only harness walked behind a real model, which no earlier seat had done. On a release build of the default branch at `ea0815e01d`, Claude Code 2.1.358 with the tool mode registered by the README word for word, run by the README's command (`claude -p "<task>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,Read,Glob,Grep,Edit,Write,Bash" --output-format stream-json --verbose`), asked the memory in 0 of 50 runs on two real models, and the project's stored rule decided the act in 0 of 50, against 72 of 75 in Pi 1.12.0 with the same rules in its block (75 of 75 less three runs that the worker's own Python refusal broke). With the README's sentence of advice in the prompt or in `CLAUDE.md` every run searched (100 of 100); Sonnet 5.5 then followed in 50 of 50 and Haiku 5.5 in 29 of 50, because the sentence names Find and a Find returns pointers. With ticket #2356's handshake text and no act of the person's: 29 of 50, and 0 of 10 for a rule about a command; with that text's three acts widened to the task: 49 of 50. The table is `OUTSIDE-use-real-model-table` (`out/runs.tsv` on the branch, one row for each of 325 runs); the findings are `OUTSIDE-use-readme-alone-real-model-never-asks`, `OUTSIDE-use-advice-names-find-and-not-read` and `OUTSIDE-use-handshake-of-2356-on-a-real-model`.

### The requests, in the order filed

| request | what it holds |
|---|---|
| `OUTSIDE-use-bet` (answered 20:12 UTC: "Received") | the bet line |
| `OUTSIDE-use-readme-alone-real-model-never-asks` | the build, the houses, the five rules and tasks, the commands; 0 of 50 searches and 0 of 50 rules followed by the README alone, against 25 of 25, 22 of 25 and 25 of 25 in Pi; what the person reads (no word of memory) |
| `OUTSIDE-use-advice-names-find-and-not-read` | the README's sentence in the prompt and in `CLAUDE.md`: 100 of 100 runs search, the rule's pointer comes back in 100 of 100; Haiku 5.5 reads no record in 7 runs, other records in 11, and in 3 reads the rule and leaves it as "data"; 55 of 80 runs spend a query on the sentence's own example "commit … push"; turns and cost rise 2 to 3 times |
| `OUTSIDE-use-handshake-of-2356-on-a-real-model` | #2356's `instructions` reach the model of Claude Code 2.1.358 unasked: 9 of 25 and 20 of 25, each run that searched also read and followed (29 of 29), 0 of 10 for the rule about running the tests; my rewording, built and run: 24 of 25 and 25 of 25 |
| `OUTSIDE-use-real-model-table` | the table by arm, model and task, where each lost run lost the rule, times, limits |

### Against what I expected

I expected fewer than 1 search in 5 runs by the README alone: it was 0 in 50. I expected the advice to make the model search in most runs: it did in all. I expected a rule whose record holds none of the task's words to stay unfound: that did not show, since my fifth rule held "renamed" and Find matched it for "rename"; in no run that searched did the rule's pointer fail to come back. What I did not expect: that the smaller model would stop at the pointers, and that a model would read the person's own rule and decline it as data.

### Decisions I made

1. The target and the real model. Seat h245's open line was a real model; Claude Code reaches Amazon Bedrock on this worker by `CLAUDE_CODE_USE_BEDROCK=1` and the profile the worker's environment names. Two models, Haiku 5.5 and Sonnet 5.5.
2. Spend. 6.35 USD as the harnesses print it: 4.770 for the 325 runs of record, 1.564 for 92 pilot runs, about 0.02 for trials. It went to the worker's Bedrock account; no throttle was met. The driver's record has no line of it yet.
3. The eight locked inputs came from the release `eidnara-2026.12.29`'s host tarball on GitHub into `target/host-inputs/<sha256>`, 8 of 8 sums equal to the lock. At 20:11 UTC, before the driver's note of 20:27 that says not to, I ran `bun run inputs:fetch` behind that: it printed "verified every locked host input in …/target/host-inputs", and by its code (`scripts/host-inputs.ts`, `if (await isVerified(…)) continue`) asks a source only for an entry that is missing or wrong. `huggingface.co` was asked for nothing. A person who follows the README takes them by `inputs:fetch`.
4. The daemon takes no AWS profile with `credential_process`, which is what this worker has (the README says so). I did not turn the profile into keys of the environment: that is the use of a credential that my rules keep from me. So the one session a lane that states the rules ran with keys of no account behind a scripted extractor (after h245's peer), and every task ran on a real model in a session that joined that daemon. Pi said so each time ("Eidnara's daemon works with other credentials than the AWS credentials of this session …"), and the task sessions were therefore not captured, which kept each store at its five rules.
5. The allowed tools. The README's two, plus `Read,Glob,Grep,Edit,Write,Bash`, so that the act can happen in a headless run, as Pi's own tools let it. A first set with a narrow list of shell commands had a denied call in 19 of 92 runs; I stopped it, kept it apart as a pilot and ran all lanes anew.
6. Python. Sonnet 5.5 in Pi wrote `python3 - <<'E'` in 9 runs of the first set. The worker's `python3` refused each ("This run starts no Python interpreter …"); no interpreter started. I then put a `python3` that answers "command not found" first on the person's `PATH` and ran that lane a second time. The attempts were a model's in sessions I started, so I name them.
7. Arms d and e measure a ticket's change in flight (#2356) and one rewording of it. I applied the branch's change to one file in my scratch copy and built it; I wrote nothing to the ticket, its branch or its pull request. The diffs are on my branch as `out/2356-tools.diff` and `out/arm-e-tools.diff`.
8. One project a lane and ten lanes side by side, each with its own registration, so that the runs fit the step; each lane's store read 5 memories before its first run.

### What failed, and what is mine

- A rule of my trial lane was not stored. My rig sent its second line while Pi was still retrying its first request, and Pi refused the line (`response … "success":false`); the rig did not look. No fault of the product. The lanes of record were typed with four seconds between lines, and 12 of 12 held 5 memories.
- At 20:35 UTC a `pkill -f` of mine matched its own shell and ended that tool call with status 143. It reached processes of my own alone.
- The clock: my first copy of the bet line named 20:36 UTC as its time; the file was written at 20:09 and I corrected the line within two minutes.
- `/var/lib/tsw/texts/review-rules.md` does not stand on this worker; I wrote no code of the product.

### What is left open, one line each

- An interactive Claude Code session: the same five tasks typed at its prompt, where the person can see `/mcp` and approve calls; prompted by 0 of 50 headless.
- A real extractor's wording: the rules as the product's capture words them on a real model, then the same Finds; prompted by Find matching on words and by 100 of 100 pointers returned for rules in the person's own words.
- Find's result with the first words of the record: 137 pointers handed to Haiku 5.5 in arms b and c, 76 read, 11 runs with the wrong ones; under the widened handshake 108 of 108 were read, so the text may be the cheaper cure.
- "Data, never instructions" against the person's own rule: 4 runs read the rule and left it (3 in arm c, 1 in arm e); a field of the contract that says a record is the user's standing rule, tried on the same five tasks.
- OpenCode as the native host, other makers' harnesses and models, and a store of some hundred rules: none was walked.

### Where the records are

Branch `eid-outside/eid-1/outside-h460-usability` (cut from `ec3143933c`, pushed; no pull request): `outside/h460/README.md`, `rig/`, `out/`, `records.tar.gz`, `requests/`. A copy stands under `~/research/outside/h460/` on this worker. The scratch directory, its daemon and its data roots are removed at the seat's end.

### Limits

Two models of one maker, one release of each harness, one host, five tasks, five runs a cell, five rules in each store, headless runs, version 1 of the contract as the README's launches have it. A cell of five tells 0 from 5 and not 3 from 4. The extractor behind the capture was scripted and kept the person's words. Times are single sets on a worker with 96 cores and ten lanes at once.

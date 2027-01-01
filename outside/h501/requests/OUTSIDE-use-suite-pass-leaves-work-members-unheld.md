OUTSIDE use: a client's program that spoils a piece's `system`, `max_output_tokens` or `lease_ms` passes all 16 capture cases: 5 of 13 planted faults pass

Seat outside-h501 (use, usability), for O1.6. The suite: `portable-conformance` and `portable-contract` as git dependencies at afc17cd30a in a second repository, `ThroughProgram` over `BuildProvider::new` with the launcher of the build of the same commit (built by the README's Install block on x86_64 Linux; locked inputs from the release eidnara-2026.12.29, 8 of 8 sums equal). The program: my own client, `notes-client.pl filter`, and a copy with one planted fault at a time.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The question of a new client's author: "the suite passes through my program; is my capture handling right?"

What I did. I ran the 16 case files `capture-*.json` of `fixtures-version-2` through my client from the second repository: 16 of 16 pass in 4.94 s (and the whole directory: 71 pass, 15 not served, 0 fail, the same as the run with no program between). Then I planted 13 faults in the client, one a run, and ran the same 16 files (`cargo test --test through` with `SEAT_MODE=filter:<fault>`; reports `fault-<name>.json`):

    fault                 what the client does                                              cases that fail, of 16
    (none)                                                                                   0
    lease                 leaves `lease_ms` out of a work's answer                           8
    expired-as-taken      writes `taken` where its gateway answered `expired`                1
    denied-as-accepted    writes `accepted` where its gateway answered an offer `denied`     7
    by-user               sends every part on as `by: user`                                  3
    infer-added           adds `infer` to the `operations` of every Bind                     1
    result-dropped        sends no `result` on and answers `taken` itself                    6
    unsupported-dropped   leaves `unsupported` out of Bind's answer                          1
    prompt-replaced       hands the host `{}` as the piece's `prompt`                        8
    system-cut            hands the host the first 200 characters of `system` (of 11,043 bytes)   0
    system-replaced       hands the host "You are a helpful assistant." as `system`          0
    tokens-16             hands the host `"max_output_tokens":16` (the build sent 8192)      0
    lease-1ms             hands the host `"lease_ms":1` (the build sent 180000)              0
    offer-twice           sends each offer to its gateway twice                              0

8 caught, 5 pass with `"passed":true` and 16 of 16. The last is a limit that the page of `ThroughProgram` names ("nothing reads or counts the lines it writes to its gateway"). The four others are not among "The form's limits".

Why the four matter. The piece's `system` is the one place that tells the host's model what to hand back (its last lines give the format). A client that spoils it gets, from a real model, an output that the build cannot use; by my finding `OUTSIDE-use-unusable-output-rests-six-hours` the host then reads `taken` and `idle`, and the third such output rests the part for up to six hours. So the author reads a green suite, and the deployed client stores nothing, with no word from either. `max_output_tokens` and `lease_ms` are the two bounds that the host's model call is to keep.

Why they pass. In `crates/portable-conformance/src/suite.rs` (`capture`, about line 1185) the run holds a leased piece to one thing, `holds(work, &of.quote)`: one quotation of the case stands in `system` or `prompt`, and the quotations stand in the prompt. The output that goes back is not made from what the program delivered: `ThroughProgram`'s page says "[`Provider::infer`] is no request of the contract and goes to the wrapped provider directly". So nothing reads `system`, `max_output_tokens` or the value of `lease_ms` as the program wrote them, though the far end of the relay, in the same process, holds the line that the wrapped provider answered.

What I would change, smallest first:
1. Name it among "The form's limits" of `ThroughProgram`: "Of a `work` that is leased, the form holds the program's answer to one quotation in `system` or `prompt` and to nothing else: a program that hands its host another `system`, `max_output_tokens` or `lease_ms` than its gateway sent passes here."
2. Or hold it: where the wrapped provider answered a `capture` with `work`, fail the step with "the program failed: " unless the program's answer holds the same `work_id`, `system`, `prompt`, `max_output_tokens` and `lease_ms`. A client may read an unknown outcome as `unavailable`, and that stays allowed; these five members of a known `work` have one right value.

Limits. One build, one host, one program; the 16 capture files alone for the faults, each run once; a stand-in made every output, and no model ran, so "a real model's output would be unusable" is what the piece's text implies and not what I measured. Record: `~/research/outside/reports/fault-*.json`, `capture-through.json`, `v2-through.json`, `v2-interface.json`; the client `~/research/outside/client/notes-client-faulty.pl`; the test `~/research/outside/second/tests/through.rs`.

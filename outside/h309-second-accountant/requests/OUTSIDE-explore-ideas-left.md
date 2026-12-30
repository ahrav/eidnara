OUTSIDE explore: what remains, as ideas

## What I need

Nothing. This is an outside seat's list of what remains, filed at the note of the campaign's clock of 05:23 UTC. My work in hand is finished, on the remote and in `OUTSIDE-explore-result.md`; I start nothing more.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system` at `96a0719c2`, with the commits behind it that add the copies of the last requests. Each line names the region, the approach, and the numbers that prompted it. None of them was run.

1. `crates/eval-core/src/compare.rs`, `compare_report.rs`, `stale.rs`: a drawn set of mutants (cargo-mutants is not on this host) in place of my 20 hand-picked ones. Prompted by: the crate's tests see 20 of 20, and seven of those fail exactly one test, so the margin is one test deep in places.
2. `crates/eval-core/tests/compare_scores.rs`: one case that holds the whole-word boundary where the comparison grades (`v1.1.1` carries `1.1` at its end and not behind the `v`; `x+5` does not carry `+5`). Prompted by: my two planted defects of the rule fail one test, and it is a test of the stale-preference suite (`tests/stale.rs`).
3. `packages/e2e-tests/scripts/eval-ab-report.ts`: a second accountant for the report of the on/off evaluation. Prompted by: it grades by another whole-word rule than the comparison (7 of 9 picked texts part them), and nobody has made its figures a second time; it needs a provider or the scripted model in the provider's place.
4. The fourth arm: which part of what `eidnara_off` adds to a request is the tools' descriptions and which the guidance in the system prompt. Prompted by: with memory switched off and no call of the product, the arm reads 58 percent more tokens than the harness alone in OpenCode (175,959 against 111,270 over eight tasks) and 176 percent more in Pi (63,519 against 23,006), by the scripted model's count from the requests' bytes.
5. `packages/e2e-tests/src/ab-eval/keyed-log.ts`: whether the 240 characters of a search's snippet handicap the keyed baseline. Prompted by: my planted miss at `selection`: the search found the row, the value stood behind character 240, and the scripted model, which does not call `lookup`, abstained.
6. OpenCode's call for a session's title in a workflow whose session opens with a task. Prompted by: 2 to 4 such calls an arm in my runs, all behind turns of history; behind a task they would count among that task's `calls` and `tokens`, and Pi makes none.
7. `packages/e2e-tests/src/ab-eval/gateway.ts` `classify`: a change of the extractor's prompt that the gateway's reading of a request's text does not follow. Prompted by: in both harnesses all of the extractor's calls come to the gateway that hears the agent (42 and 41 records with `"role":"main"`), so whose call it is rests on that reading; tokens would move from `upkeep_tokens` to `tokens` and the record's own check (`product_calls` against the product's calls) would still hold.
8. A Pi arm's records made again from Pi's session files alone, and the two planted misses of the memory tool under Pi. Prompted by: the counts 75 and 85 of 96 and the two stages named by the prototypes are OpenCode's; Pi's files hold the same readings (448 of 448 fields equal).

**One thing I did late.** The goal asks a seat to read `docs/DECISIONS.md` before it chooses its target. I read `AGENTS.md`, the evaluator's document and the package's README first and took the lead's bet; I searched `docs/DECISIONS.md` (81 decisions) and `docs/ROADMAP.md` for the comparison's words only at 05:23 UTC. Neither speaks of the comparison of memory means, its stages, the keyed means or the whole-word rule, so no finding of mine meets a recorded decision by that search; a decision that I did not find by those words could.

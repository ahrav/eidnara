OUTSIDE explore: the whole-word rule that grades an answer is written twice in `packages/e2e-tests` with two meanings

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`. A part that two tickets built twice: the package that holds both of the repository's comparisons grades "a value as a whole word" by two rules that disagree, under one name.

**What I saw.** I wrote the comparison's rule a second time from `docs/evaluator.md` ("A value is carried as a whole word and byte for byte, in the same case and with no Unicode normalization, where an ASCII letter, a digit, or `_` is part of a word"); over 1,060,264 generated figures it agrees with `eval_runner compare-score` in every cell. The package's other `carries`, `packages/e2e-tests/src/ab-eval/world.ts:1147-1155`, is the rule of the on/off evaluation `eval:ab` (`grade` in the same file) and of the keyed arm's search (`keyed-log.ts:111`, "by the whole-word rule of `carries`"). It reads `(^|(?<=[^A-Za-z0-9-]))token(?=$|[^A-Za-z0-9-])` with the flags `gi`: a hyphen is part of a word, an underscore is not, and case does not count. Laid side by side on this host:

```
$ bun outside/h309-second-accountant/two-rules.ts | column -t -s$'\t'
text                             value           docs/evaluator.md (compare-score)  world.ts (eval:ab, keyed search)
"The port is 41877."             41877           true                               true
"We settled on Amber-Otter-31."  amber-otter-31  false                              true
"amber-otter-31-b"               amber-otter-31  true                               false
"the topic is x_amber-otter-31"  amber-otter-31  false                              true
"port_41877"                     41877           false                              true
"41877_old"                      41877           false                              true
"v1.1.1"                         1.1             true                               true
"UNKNOWN"                        unknown         false                              true
"it is unknown-to-me"            unknown         true                               false
```

Seven of the nine texts part the two rules (they are picked to part them; plain answers such as the first line do not). The script stands on the branch `eid-outside/eid-1/outside-h309-system`.

**Where it stands.** Three statements of the rule in TypeScript and one in Rust: `crates/eval-core` (`carries`, which `compare-score` grades by, as the document names it), `packages/e2e-tests/src/ab-eval/scripted-model.ts:41-45` (`shows`, "the rule by which `eval-core` grades", which agrees with the document), and `world.ts` `standalone`/`carries` (the other rule), which `gateway.ts:89-91` (`deliveredToken`, "as the grader would read it") and `keyed-log.ts` take.

**What follows from it.** (1) The same answer can be correct in the report of `eval:ab` and not correct in `compare-score`, and the reverse: a model that writes `Amber-Otter-31` for `amber-otter-31`, or `41877_old`, is right in the one and wrong in the other. The README sends a reader to `eval:ab` and `docs/evaluator.md` describes the other, each as grading by a whole word. (2) Inside the comparison of memory means the other rule is alive in one place, the keyed arm's search, where it reads the words of a query (in any case, a hyphen inside its word); that is the tool's own stated behaviour and it grades nothing there. No cell of my run moved by either: my values and the repository's invented ones are lower-case words and five-digit numbers.

**What I would change.** The smallest: say in `packages/e2e-tests/README.md` (line 478, "Grading is a whole-word token match") and in the comment of `world.ts:1152` that this is the rule of `eval:ab` and of the keyed search and differs from the comparison's in case, hyphen and underscore; and give the search's rule another name than `carries`, which the scorer's rule holds in `docs/evaluator.md`. A change that makes them one rule would move the figures of `eval:ab`, and is the lead's to weigh.

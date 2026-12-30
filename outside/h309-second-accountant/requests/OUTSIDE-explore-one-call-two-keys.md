OUTSIDE explore: one tool call of a keyed arm has two keys in the run's own files, and the document gives no form for a key

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, debug build of `direct_host_fixture` and `eval_runner` in the repository's own `target/`, one whole scripted run of the comparison of memory means (OpenCode 1.19.6, fresh and aged project, `none`, `keyed`, `eidnara`, `eidnara_off`, the repository's scripted model, no provider). The run stands on the branch `eid-outside/eid-1/outside-h309-system` under `outside/h309-second-accountant/run-r1/`.

**What I saw.** The record of a keyed arm and the call log of the same arm both hold "a key" for each call of the keyed tools, both are a SHA-256 over the tool's name and its arguments, and for one and the same call the two keys differ. The first task of the fresh keyed arm made one call, a search for `dock scanner timeout`:

```
$ sed -n 2p run-r1/records/h309-invented-harness-fresh-keyed.jsonl | jq -c .tool_calls
[{"name":"keyed_search","key":"261d2019bc419ab9670b9087db37555d4b4655503f38ad891cb9970961a5cf0e"}]
$ sed -n 1p run-r1/results/h309-invented-harness-fresh-keyed/keyed-calls.jsonl
{"tool":"search","arguments":{"query":"dock scanner timeout"},"key":"26b99d51970dcaccda6c37a47f8c6ae16ab48d625ec821ed64162f9ea06356a6","rows":["0:1"]}
$ printf '%s' '["keyed_search",{"query":"dock scanner timeout"}]' | sha256sum
261d2019bc419ab9670b9087db37555d4b4655503f38ad891cb9970961a5cf0e  -
$ printf '%s' '["search",{"query":"dock scanner timeout"}]' | sha256sum
26b99d51970dcaccda6c37a47f8c6ae16ab48d625ec821ed64162f9ea06356a6  -
```

The record keys the call by the name under which the model sees the tool (`keyed_search`), the log by the name under which the tool's server knows it (`search`). All 18 keyed calls of the run (9 an arm) show the same: 18 keys in the records, 18 in the two call logs, 0 equal between them. A reader who joins a record's `tool_calls` to `keyed-calls.jsonl` by `key`, which is what the equal name invites, finds no row.

**Where it stands.** `packages/e2e-tests/src/ab-eval/compare.ts:462` (`key: sha256(canonicalJson([name, input]))`, the name as the request holds it) and `packages/e2e-tests/src/ab-eval/keyed-server.ts:96` (`canonicalJson([name, given])`, the name of the tool inside its server). `docs/evaluator.md` line 4756 says of a record's key only "the lower-hex SHA-256 digest of the name and the canonical arguments": it gives neither the form of what is digested nor which name. My second accountant, written from the document alone, could not make a key from a tool call until I guessed the form `["<name>",<arguments with their members by name>]`; the guess then gave all 20 keys of the run's records (18 keyed, 2 of `eidnara_search`) from the raw requests (`outside/h309-second-accountant/run-r1/tables/from-ledger.rows.tsv`, the rows `tool_calls keys`, 64 of 64 equal).

**What it costs today.** Nothing in a score: `duplicate_actions` counts keys inside one record, and each file is consistent in itself (the duplicate search that I planted in task-004 shows as one repeated key in both files). It costs the reader who traces a call from the record into the log, and the second implementer.

**What I would change.** Two lines. In the document, the form of a key: the SHA-256 of the canonical JSON of the two-member list of the tool's name as the request offers it and its arguments. In `keyed-server.ts`, either the same name (`keyed_search`: the server is given its tool names' prefix at start) or another member name than `key` for its own digest, so that one run's files hold one key for one call.

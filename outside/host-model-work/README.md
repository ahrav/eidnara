# A host that runs a store's model work under its own meter, deadline and stop: one recorded run

For #1324. This directory is a prototype host and the records of its runs against the real build. Nothing here is built
or run by the repository's checks, and nothing in the product was changed.

The contract says of leased model work: "The host runs it on a model of its own, under its own accounting, deadline and
cancellation, and the provider learns of each only by the `result` the host hands back"
(`docs/portable-contract.md`, Capture). These runs show one host doing that against `eidnara-host gateway`, and compare
two books at the end of each: the host's meter, and what the product says was asked and taken.

## What ran

- The build: the default branch at `54de8f1f3376db657370b846210cee3849c06116`,
  `cargo build --release --locked -p daemon --bin eidnara-host`, on x86-64 Linux, 1 January 2027. The program's sha256
  is `511ecc8b14668b98ae478e340d97aa88e9500dccbd515777f2bacadc9f933cfc`; each record's second line repeats it.
- `start` wants a payload, so the build was staged with `scripts/build-host-payload.ts --release`. Its eight locked
  inputs were taken out of the release `eidnara-2026.12.29`'s package `eidnara-host-linux-x64-gnu-0.1.0.tgz` (checked
  against the release's `SHA256SUMS`, then each of the eight against `release/production-inputs.lock.json`) and not by
  `bun run inputs:fetch`, which the README's Install block uses.
- Each case ran on a fresh data root beside a daemon of that build, started by `eidnara-host start` with an
  environment of `PATH`, `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` alone: no key and no profile of any model
  provider. The host, its gateways and the reader got the same environment.
- No model was called. The host's model is `host/model.ts`, a script that runs as a process of its own for each call
  and answers in the form that the `work` line's `system` asks for, `{"version":1,"decisions":[...]}`: one memory for
  each message of `user`, quoting it whole, and an empty list for each other message.

## The files

- `host/host.ts`: one gateway command, Bind, the client rule on when a `capture` may be sent. Every line sent and
  read is printed whole, and the gateway's own log lines are counted for the store's book. Changed from
  `outside/h367-usability/host/` at commit `710404c90e`, which was written against a scripted provider.
- `host/lease.ts`: the host side of a lease. The meter is a journal on disk with one line for a call's start and one
  for its end: bytes in and out, tokens as the host counts them (one for every four bytes, rounded up), the time, and
  what ended the call. The host's deadline and the person's stop (`cancelAfterMs`) each kill the model's process and
  look that it is gone before the host hands back `failed` or `cancelled`. A piece that the budget does not hold is
  handed back as `refused` ahead of any call.
- `host/reader.ts`: one reader on a gateway of its own, bound for `find` and `read` alone, which finds by one query
  and reads each result.
- `host/walk.ts <case> <gateway command>`: the cases. Behind a handed-back piece the host asks again after two
  seconds. At the end of a case, and at its turning point, it prints the two books and each place where they differ.
- `host/run.sh`, `host/all.sh`: a fresh data root, `start`, the case, the daemon's child processes (listed again and
  again while the case runs: a model that the daemon ran itself would be a child of it), the files under its
  `model_execution/runs`, its log, `stop`. `all.sh` runs every case twice and each control once.
- `records/<case>-<run>.log` is what a run printed; `records/<case>-<run>.meter.jsonl` is the host's meter journal.
  `<scratch>` stands for the directory the runs used.

To run one case with a staged payload and its manifest digest:

```bash
outside/host-model-work/host/run.sh stop 1 <payload dir> <payload manifest digest> <roots dir> <records dir>
```

## What each case showed

Both runs of a case showed the same, down to the counts; call times differed by a millisecond or two.

| Case | The host's meter | What the product said |
| --- | --- | --- |
| A piece done (`done`) | 1 call: 11,255 bytes in (2,814 tokens), 305 bytes out (77 tokens), 332 ms, ended `answered` | `work` 1, `taken` 1; `workspace show`: `{"memories":1,"kept_for_one_person":1,"state":"open"}`; Find: 1 result, whose Read gives "User stated: We deploy on Fridays only after the smoke test passes."; the daemon had no child process in any look that the run took at it while the case ran, and no file under `model_execution/runs` at the end |
| The person's stop (`stop`) | call 1 ended `person_stop` at 403 ms, its process killed and gone, 2,814 tokens in and none out; call 2 `answered` | `taken` for `cancelled`; Find 0, memories 0; two seconds later `work` with the same two parts under a new `work_id`; `taken`; Find 1, memories 1 |
| The host's deadline (`deadline`) | call 1 ended `host_deadline` at 403 ms, its process killed and gone; calls 2 and 3 `answered` | `taken` for `failed`; Find 0, memories 0; two seconds later the piece came back as two, each part alone under a `work_id` of its own; both `taken`; Find 1, memories 1 |
| The host refuses by its budget (`budget`) | 2 calls (2,814 and 2,858 tokens in) of a budget of 8,000; the third piece (2,904) and the same part handed out again (2,884) were each refused with no call | `taken` for each `refused`; Find 1, 1 and 0 for the three rules; memories 2; two seconds behind the `refused` the third rule's user part came again under a new `work_id` |
| A late answer (`late`) | call 1 `answered` after 183,032 ms (run 2: 183,033) on a lease of 180,000 ms; call 2 `answered` | `expired` for the first `work_id`; Find 0, memories 0; the next `work` gave the piece under a new `work_id`; `taken`; Find 1, memories 1 |
| The host stops with a piece in hand (`crash`) | call 1 has a start and no end, closed by the next host as `host_stopped`; call 2 `answered` | the host was ended with SIGKILL; its gateway and its model's process were gone a second later; the next gateway, bound with the same `host_session`, was offered the piece at its first `work` under a new `work_id`; `taken`; Find 1, memories 1 |

## Where the two books differ

| Case | The host's meter | The product | |
| --- | --- | --- | --- |
| `done` | 1 call, 1 answered | `work` 1, `taken` 1, memories 1 | no difference |
| `stop` | 2 calls: 1 stopped, 1 answered | `work` 2, `taken` 2, memories 1 | no difference |
| `deadline` | 3 calls: 1 at the deadline, 2 answered | `work` 3, `taken` 3, memories 1 | 2 calls answered, 1 memory: behind `failed` the parts come one at a time, and the stand-in answers the assistant's part alone with no memory |
| `budget` | 2 calls, 2 refusals with no call | `work` 4, `taken` 4, memories 2 | 4 leases and 4 results taken against 2 calls: the product's lines do not tell a refusal from a call |
| `late` | 2 calls, 2 answered | `work` 2, `taken` 1, `expired` 1, memories 1 | 2 calls answered and paid for, 1 result taken, 1 memory |
| `crash` | 2 calls: 1 with no end, 1 answered | `work` 2, `taken` 1, memories 1 | 2 calls against 1 result: the first lease has no result line at all |

The product keeps no count of a contract host's calls: `status` says `running` and `healthy` and no more, the
gateway's log names each answered line by its outcome word, and `workspace show` counts memories. So the comparison
rests on those three and on the reader's Find.

A row of the meter cannot be joined to the product's lines by its `work_id`: the product writes a `work_id` in the
`work` answer alone, and by the contract's rule on diagnostics in no log line; `workspace show` and `status` hold
none, and a Read of the stored memory names none. The join that works is by `request_id`: the gateway's log names each
`work` and each `taken` or `expired` by the request id that the host chose, and the host's own lines pair that id with
the `work_id`. In `deadline-1`, call 2 of the meter is the `work` of `host-5` and the `taken` of `host-6`, and call 3
those of `host-7` and `host-8`. Two things stay unjoined. Nothing in a `work` answer says that its piece was handed
out before under another `work_id`, or that it is one part of an earlier piece: the ids inside a `prompt` are the
build's own (`source_1`, `source_2`) and not the ids of the offered parts, so only the text tells. And nothing in the
store says which call a memory came from.

## The two controls

- `stop-control`: the person's stop, but the host hands back `{"output":""}` in the place of `cancelled`. The record
  tells it from `stop` in three places: the result line itself; the line `differ: call 1 ended person_stop on the meter
  and was handed back as output`; and the store's next pieces, which came as two, each part alone (3 calls, `work` 3),
  where `stop` got one piece back (2 calls, `work` 2).
- `deadline-control`: the deadline, but the host hands back `failed` and leaves the model's process running. The
  product's side is the same as in `deadline`. The host's record tells it: `process_gone` is `false` on the meter, the
  line `differ: call 1 ended host_deadline on the meter while the model's process ... still ran`, and the line that the
  call ended by itself 7,632 ms behind the deadline with 305 bytes of output.

## Limits

One machine, one build, two runs of each case and one of each control. The model is a script, so nothing here says how
a real model's answer is read. The host counts tokens by bytes. The waits behind a handed-back piece were read at two
seconds and no shorter.

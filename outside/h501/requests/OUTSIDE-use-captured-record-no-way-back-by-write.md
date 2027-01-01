OUTSIDE use: a host cannot correct or retire by `write` what its own capture stored, and the row for `record_protected` names no way on, though two ways work

Seat outside-h501 (use, usability), for O1.6. Build: default branch at afc17cd30a, built by the README's Install block on x86_64 Linux (locked inputs from the release eidnara-2026.12.29, 8 of 8 sums equal). Client: my own step driver (Perl) at the gateway's pipes; hand-made outputs in the place of a model.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The step on a host developer's road: the client has captured a sentence of its user, and the user says "that was wrong, take it out". The contract gives a host `write` with `correct` and `retire`, so that is what the client sends.

What I did (runs `takeback`, `takeback2`). On a binding of version 2 whose Bind listed `find`, `read`, `write`, `capture` and `infer`, under the principal that captured the record, my client found the record and sent a `retire` and then a `correct` of the found pair:

    << {"request_id":"f-1","results":[{"source":"memory","key":"mem_fee8bede06c0237fbd525fedb1a883e4","revision":2,"provenance":{"scope":"principal","author":"ada","applies_to":"ada"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
    >> {"write":{"request_id":"w-1","handle":"<handle>","source":"memory","write_id":"h501-takeback-1","deadline_ms":5000,"retire":{"key":"mem_fee8bede06c0237fbd525fedb1a883e4","revision":2}}}
    << {"request_id":"w-1","refusal":"record_protected"}
    >> {"write":{"request_id":"w-2","handle":"<handle>","source":"memory","write_id":"h501-takeback-2","deadline_ms":5000,"correct":{"key":"mem_fee8bede06c0237fbd525fedb1a883e4","revision":2,"content":{"category":"PROJECT_RULES","summary":"Dates are written as year, month, day.","rationale":""}}}}
    << {"request_id":"w-2","refusal":"record_protected"}

The same two refusals for the record that the capture stored of a part of `assistant` ("Assistant reported: The build uses Rust 1.98 for all crates.", label `inferred`). 4 writes, 4 `record_protected`; a Find behind each pair of them answered the record unchanged.

What the documents give the developer there. The action table: "`record_protected` | `write` | Not retryable: this change is not allowed for the requested pair." That is the end of the row. The build's section says why in a list ("It also protects ... each record that an integration captured for the binding's principal alone"; the integrations of this document are the product's own, as in "the product's integrations", and the sentence does not name a record that a host's capture stored), and no sentence says what a host does for its user instead.

Two ways that work, neither named where the refusal is:
1. A correcting sentence through `capture`. My client handed in the part "Correction: from now on write dates as year, month, day in this project, not day, month, year."; the piece's prompt listed the old record as `{"id":"m1",...,"can_replace":true,"user_statement":true}`; an output whose memory names `"replaces":"m1"` was `taken`; a Find then answered the same key at revision 2, a Read of the old pair `{"outcome":"changed","key":"mem_fee8...","revision":2}` and a Read of the new pair the correcting sentence (runs `corr1`, `corr2`). This rests on the host's model naming `replaces`; a host cannot ask for it, and it gives no way to take a record out without a new one in its place.
2. The operator's erase. `eidnara-host workspace erase-record --workspace asst-ws --key mem_1d8a... --operator ada` answered, exit 1: "no memory of that workspace has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>. ..."; with `--principal ada` it answered `{"joined":[],"state":"done"}`, exit 0, and the Find then answered no result and the Read `missing`. That message is a good one: it named the missing option at the first try.

What I would change: let the row say the way on, as other rows do. "`record_protected` | `write` | Not retryable: this change is not allowed for the requested pair. Where the record is one that a `capture` stored, the user states the correction in a part that the host hands in, and the operator's `workspace erase-record`, with `--principal` for a record kept for one principal, takes a record out." And in the build's sentence, name a host's capture beside "an integration". Whether a host should have a request of its own to retire what its capture stored is a ticket's question.

Limits. One build, one host; two records (one of a part of `user`, one of `assistant`), unmapped workspaces. Record: `~/research/outside/runs/takeback.log`, `takeback2.log`, `corr1.log`, `corr2.log`, `after-erase.log`.

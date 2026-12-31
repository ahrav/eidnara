# The sentences a ticket would add (a draft of the outside seat h379; none of them stands in the documents)

The prototype reads one new member, `cut`, and changes what three places of the documents say. `AGENTS.md` has a
change of a wire name land in one pull request with the document and every peer, so the sentences stand here beside
the prototype and nowhere else.

## `docs/host-wire-protocol.md`, section 7.9

Behind "The harness submits either bounded `output` with matching `model`, or one content-free `error`: ...":

> A submit with `output` can hold `cut`, one of `cancelled`, `provider_unavailable` and `output_limit`: the word that
> the harness has for an answer that ended ahead of its end, with the answer as far as it came in `output`. For an
> extraction the daemon reads such an output for the decisions that closed ahead of its end. Each of them is settled
> as a whole answer's decision is. A source with no decision among them has its dispatch taken back and is due again,
> and no failure is recorded for it. Where no decision closed, and for a statement reading or a change reading, the
> submit stands as an `error` of that word, and the text is dropped. An output that is a whole answer is read whole,
> whatever `cut` says. `cut` with no `output`, or with another word, is refused.

Behind "`processed` acknowledges processing the proposal, not successful capture of every source.":

> Behind a submit that holds `cut` it says that at least one decision was read, and nothing of the sources behind the
> cut: they are leased again.

## `docs/host-wire-protocol.md`, section 7.6

In place of "A submit with `cancelled` adds nothing, even with a report; one with `provider_unavailable` counts only
with a valid `usage`.":

> A submit with `cancelled` and no `cut` adds nothing, even with a report; one with `provider_unavailable` and no
> `cut` counts only with a valid `usage`. A submit that holds `cut` says that an answer began: it counts whatever its
> word, with its `usage` or as a call without a report.

## `docs/portable-contract.md`, Capture, the form `result`

Behind "`result` is an object that holds `work_id` and exactly one of `output`, a string of at most 131,072 bytes,
and `outcome`.":

> Beside `output` it may hold `cut`, `true`: the host's call ended ahead of the answer's end, by the host's deadline,
> by its cancel or at the model's output limit, and `output` holds the answer as far as it came. A provider that
> lists `cut` among what it reads takes what it can use of such an output and leases the rest of the piece again; the
> answer is `taken` as for any output. A host sends `cut` only where Bind's answer says that the build reads it.

The contract's version rule decides whether this is a member of version 2 or of a later one; the prototype does not
touch the contract crate.

## What the README would say, in "Model calls Eidnara adds"

In place of "Some calls or token reports can be missing.":

> A call that the time limit, a lost connection or your stop ended is counted once its harness hands back what the
> model had written, with no token report. One that ended ahead of its first text is not counted.

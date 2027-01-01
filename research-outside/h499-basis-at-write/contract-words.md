# The words the contract would take for a write's basis

A proposal of the outside seat h499, beside its prototype. It changes no document: `docs/portable-contract.md` and the
crate `portable-contract` change together in a ticket's pull request. The prototype does what the unmarked sentences
say; a sentence marked (ruling) states a choice that the prototype made one way and that a ticket may make another.

## Write's request: one more row, and its paragraph

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `basis` | list | 1 to 16 objects, each a `key` and a `revision` with Read's bounds, no pair twice | no; never beside a `refer` |

A `write` of `memory` may name the pairs that the caller made it from, as its Reads answered them. The provider judges
each pair of the basis as a Read of it on the write's binding would: the write takes effect only where, in the state in
which it takes effect, a Read of each pair would answer `content`. An empty list, a seventeenth pair, a pair named
twice, a pair with a further member and a basis beside a `refer` are refused with `malformed_request`. (ruling: the
bound of 16.)

## Write's answer

Where a pair of the basis is not current, the write takes no effect, and it answers what a Read of the first such pair
answers: `changed` with the key and the revision that stand, or `missing`. A pair that the binding may not see answers
`missing`, as a key never written. These answers come behind `written` and `write_id_reused` of a write sent again and
ahead of what the write's own pair answers. (ruling: the answer names the pair that stands and not which pair of the
basis moved; a member for that pair is open. ruling: the basis is judged ahead of the write's own pair.)

The label is no part of a pair: a record of the basis that was marked since the caller read it stops no write. (ruling.)

## A write sent again

The basis is part of what a `write_id` names: the same `write_id` with another basis, or with none, is refused with
`write_id_reused`. A write that took effect answers `written` when it is sent again, whatever became of its basis since.

## The caller's action for each word

| Word | Where | What the caller does |
| --- | --- | --- |
| `changed`, for a pair of the basis | `write` | This send changed nothing. Read the pair that the answer names, decide again from what stands, and use a new `write_id` if you make a new write. |
| `missing`, for a pair of the basis | `write` | This send changed nothing. Drop the key saved for that source, decide again without it, and use a new `write_id` if you make a new write. |

## Client rules

- A `changed` answer fits also a `put`, a `correct` or a `retire` that names a basis, where it names another key or
  another revision than a pair of that basis. `missing` fits also a `put` that names a basis.
- A host sends `basis` only where Bind's capabilities list it. (ruling: the capability's word.)
- For a task that will start again: where the use of a memory from a saved pair is a `write`, the host may name the pair
  as the write's basis in place of the Read ahead of it. A use that is no `write` keeps the Read.

## What a build serves

The prototype serves the member on every binding of version 2 that allows `write`, for `put`, `correct` and `retire` of
`memory`. It reads the heads of the basis with one lookup and one read where every pair is current, and hands them to the
store as the tokens of the write's one commit, which the store checks in the transaction that applies the write.

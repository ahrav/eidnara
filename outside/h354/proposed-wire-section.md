# A draft of one section for `docs/host-wire-protocol.md`: what makes two `kernel.commit` requests one

Seat h354 (use, ergonomics), statement O5.1, read and run at `e5bbd3833`. This file is a draft beside the finding
`OUTSIDE-use-write-identity-in-no-document.md`. It changes no document and no behavior. Behind each sentence stands
what it rests on: `run` with the cell of `result-table.md`, or `code` with the file and line. A sentence marked `code`
alone was not run by this seat.

## The draft

1. A `kernel.commit` carries the object `intent` with five members and no other, each a string: `producer`,
   `operation_key`, `request_digest`, `actor` and `cause`. A blank `operation_key` answers `invalid_params`.
   (code: `crates/daemon/src/kernel_routes/project.rs` 252 to 262; `commit.rs` 1709 to 1713)
2. The identity of a commit is its `producer` and its `operation_key`, within the route's project, within the family
   of its operations (an operator's order, which is an erase of a record or of a project or an archive, has a family of
   its own) and, where the route names a principal, within that principal. (code: `project.rs` 134 to 147,
   `commit.rs` 107 to 113; run: T6, V5, A5 for the principal)
3. The project is the digest of the route's canonical root: a root reached through a link has the receipts of the
   root it resolves to. (run: T7, S5, E5)
4. A commit under an identity that no applied commit holds is judged as a first commit, and where it is applied its
   receipt is stored with it. (code: `commit.rs` 1; run: T1, V1, A1)
5. A commit under the identity of an applied commit with an equal `request_digest` writes nothing and is answered as
   the first was, with `receipt.replayed` set to `true`. Section 7.16 says what that member tells. (run: T2, V2, A2,
   S2, and T11, A7, S12 behind a restart of the daemon)
6. A commit under the identity of an applied commit with another `request_digest` answers
   `invalid:operation_key_reused` and writes nothing. (run: T8, T10, S3, Z2 to Z5)
7. `request_digest` is the sender's: the daemon compares it and does not derive it from the operations. A sender
   makes it over each member that decides what is stored and over none that may differ between two sends of one
   request. (code: `commit.rs` 1552; `packages/opencode-plugin/src/shared/kernel-client/client.ts` 321 to 338)
8. `actor` and `cause` are recorded with an applied commit and are no part of its identity or of its digest.
   (run: A6 for `cause`; `outside/h354/records/store-commit-log.txt` shows both as stored)
9. A commit that is refused stores no receipt and spends no key. (code: `commit.rs` 61 and 62, "Each refusal writes
   nothing"; Section 7.16 says it of an unknown operation)
10. A receipt is kept for as long as the store stands. (code: `crates/kernel/src/schema.rs` 42, the trigger against
    deletion; run: T11, A7, S12)
11. Three refusals come ahead of the look-up of a receipt, so a commit sent again under them is answered as a first
    send is and the answer does not tell whether it was applied: a route of another harness than `cli` whose memory is
    off, an archived project, and a transient result that waits (Section 7.21). (code: `commit.rs` 56 to 65)
12. Behind an erase of a text that a commit wrote, Section 7.16 holds.

What a sender puts into `operation_key` is the sender's own. The senders of this repository at `e5bbd3833`:

| Sender | What its key is made of | Where |
| --- | --- | --- |
| the TypeScript client, for every commit | a digest of `producer`, `actor` and the caller's operation id | `kernel-client/client.ts` 342 to 347 |
| `eidnara_memory` in Pi and OpenCode | operation id: the session's id and the provider's tool-call id; the new ids: the root's digest, the session, the call id | `tools/eidnara-memory/execute.ts` 608, 237 to 246 |
| `/eidnara-memory-mark` | operation id: the session, the event, the memory's id, the evidence | `shared/memory-mark-command.ts` 312 to 317 |
| `eidnara-host gateway --seed` | the statement's name and scope; a `retire`: the memory's id and revision | `crates/portable-gateway/src/seed.rs` 180 to 194, 348 |
| `eidnara-host workspace erase-record` | the key and the operator's id | `crates/portable-gateway/src/erase.rs` 95 to 98 |
| the gateway's `write` (ticket #2079, not on the default branch) | the workspace's root, the binding's principal and `write_id` | issue #2032, KTD5 |

## What the draft would let a reader see

- That the memory tool's key holds nothing of the request (row 2 of the table against sentence 6): a second request
  under a repeated call id is a reused key.
- That a receipt is kept apart by the route's principal (sentence 2): the same call from a route that now names a
  person is no replay.
- That the TypeScript client hashes `actor` into the key: the same operation id from the other harness is another
  commit.

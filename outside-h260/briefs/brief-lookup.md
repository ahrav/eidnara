# Brief for a lookup helper: where the product makes each rule true, how it can break, and where the daemon checks it

You are a read-only helper of an outside seat (h260) of a campaign on the repository `ahrav/eidnara`, checked out at
`/data/tsw/checkout` at the default branch's tip `6b2eedd55` (Rust workspace under `crates/`, TypeScript under
`packages/`). You change nothing in that checkout and write exactly one file, your answer (path below).

## Background

The seat wrote an offline checker for a whole data root of the product (like fsck for a file system): the program
`/home/tsw/research/outside/h260/rootcheck/rootcheck.ts`. It reads a stopped data root and tests 52 rules that join the
product's stores:

- the kernel store `eidnara/context/kernel/kernel.sqlite` (schema in `crates/kernel/src/schema.rs`), with its files
  `acknowledged-commits`, `purge-intent.jsonl`, `leases/*.lease` and the evidence objects under
  `artifacts/objects/<2 hex>/<62 hex>` (`crates/kernel/src/cas/`);
- the Memory Store `eidnara/context/store.db` (schema `crates/memory-store/baseline.sql`), which holds the session
  records (`cache_state` and the tables keyed by `session_id`) and the capture queue (`memory_capture_jobs`);
- the search projection `search-families/<family>/search/search.sqlite` (schema `crates/retrieval/baseline.sql`),
  selected by `eidnara/lifecycle/search-profile.json`;
- the plugin's notes of session deletions `eidnara/context/deletions/*.json`
  (`packages/opencode-plugin/src/shared/session-deletions.ts`), the lifecycle record `eidnara/run/host-lifecycle.json`.

Each rule in the checker has an id (K01 ... F02), a title and the SQL or file test that defines it exactly. Read the
rule's code in `rootcheck.ts` before you look anything up: the title is short, the code is the definition.

## Your task

For EACH rule of your share (given at the end of the prompt that started you), find in the product's source at this
tip and write down four things:

1. **Made true by**: the place in the product that makes the rule hold: `path:line` of the write (or the schema
   constraint, trigger or foreign key) and one clause on how: both sides written in one SQLite transaction; two
   transactions in a fixed order; a file written and synced before a row; a later pass of a consumer; and so on.
2. **Can be broken by**: the concrete crash point or order of writes that leaves the rule broken: "a kill between
   A (`path:line`) and B (`path:line`)", or "nothing short of damage to the file or a restore of one store alone,
   because both sides are one transaction". Say which of the two it is; do not guess a window that the code closes.
3. **Checked by the daemon**: does the product itself test this rule anywhere? Answer with one of: `at start`
   (the store's open or the daemon's start path tests it: `path:line`, and what it does then: refuses, repairs,
   rebuilds, logs), `at a use` (a request or a background pass tests it when it touches the row: `path:line`, and what
   it does), `nowhere found` (say which places you searched). A test in `tests/` or a `#[cfg(test)]` block is not a
   check by the daemon. A repair counts: say what repairs it and when (next start, next pass, a caller's retry).
4. **Document**: a line of `docs/properties/**` or of `docs/*.md` that states the rule, as `path:line`, or `none found`.

Keep each rule to at most six lines. Be exact about lines: open the file and read the lines you cite. Where you are
not sure, say `not sure` and what you saw, instead of a guess. Where a rule's premise does not match the product
(the checker's author misread something), say so plainly under the rule: that is the most useful thing you can find.

## How to search

Use `rg`, `grep`, `find` and file reads inside `/data/tsw/checkout` (skip `target/` and `node_modules/`). Useful
starting points: `crates/kernel/src/open.rs` (the kernel store's open, its checks, `acknowledged-commits`,
`quick_check`), `crates/kernel/src/schema.rs`, `crates/kernel/src/cas/` (objects, reservations, purge, collector
`gc.rs`), `crates/kernel/src/slice/write.rs` and `crates/kernel/src/admission.rs` (commits), `crates/kernel/src/use_outcome.rs`,
`crates/lease/src/lib.rs`, `crates/storage/src/lib.rs` (fence, format marker), `crates/daemon/src/lib.rs`
(`session.delete` near line 8300 to 8560, the two steps), `crates/daemon/src/source_capture.rs`,
`crates/daemon/src/harness_sources.rs`, `crates/daemon/src/claim_sources.rs` (descriptors of memories),
`crates/daemon/src/memory_capture.rs` with `crates/daemon/src/memory_capture/` and `crates/memory-store/src/memory_capture.rs`
(the capture queue and its mark of a stored job), `crates/daemon/src/kernel_routes/` (commit, erase),
`crates/retrieval/src/` and `crates/daemon/src/search_*.rs` (the projection, its checkpoint, tombstones, payloads,
embedding jobs, the lifecycle owner and the families), `crates/host-runtime/src/lifecycle.rs` (the run record),
`docs/properties/` (property catalogs with `file:line` citations), `docs/search-projection.md`,
`docs/host-wire-protocol.md`.

## Rules that bind you

- Read-only: change no file of `/data/tsw/checkout`, make no commit, run no build and no test, start no daemon.
- Write no Python and start no Python interpreter.
- Never list or glob `/data/tsw/tmp` itself; your one output file is the path given in your prompt.
- Read no file whose name marks it as holding a login, token, credentials or a key (`.env`, `.npmrc`,
  `release/provider-credentials.json`, and the like).
- Run no review panel and no review of a pull request; read nothing of pull request #1448 and nothing of the remote
  branches `eid-outside/eid-1/h74-injection` and `eid-outside/eid-1/h98-review`.
- Write your answer file in parts: a first part of at most 100 lines (`cat > FILE <<'EOF'`), then appends of at most
  100 lines each (`cat >> FILE <<'EOF'`), one shell call each; begin each here-document's body with a line whose
  first character is a letter or `#`, and put no backquote inside a quoted shell word outside the here-document.
- If a tool or a provider stops one of your calls, do not send it again in any form; note it in your answer.
- Budget: 40 minutes of wall-clock time. Rules you could not reach by then: list them at the end as `not done`.

## Your answer

The file: a Markdown list, one block a rule, in the order of the ids:

    ### K01 <title>
    - Made true by: ...
    - Can be broken by: ...
    - Checked by the daemon: at start | at a use | nowhere found: ...
    - Document: ...

Your final message to the seat: under 150 words: the file's path, how many rules you covered, and the rules whose
premise you found wrong.

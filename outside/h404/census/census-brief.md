# Brief: census of the daemon's process-local tables (read-only research, no code changes)

You are helping an outside reviewer of the repository at `/data/tsw/checkout` (Rust workspace, checked out at
commit 97144c3e11 of `main`). Your job is READ-ONLY research: classify a list of in-memory tables. Write no code,
change no file in `/data/tsw/checkout`, run no build and no test.

## What the question is

The product is a daemon (`crates/daemon`, with `crates/host-runtime`) that serves memory to several tenants out of one
process. Within one data root the tenants are:

- the **project**: a canonical project root path, usually carried as `ProjectBinding` / `kernel_project`, its
  `digest()` (sha256 of the root) or its root `PathBuf`;
- the **principal** (a person): a route may name one; it shows as `principal`, `principal_term()`, `person`,
  `reader_key()` / `reader_id()` (project digest plus the principal's term), `capture_project(binding)`,
  `marked_root(root, person)`.

A harness **session id** is a host-chosen string that is a name of the whole store: two projects or two persons can
choose the same session id. A `RouteHandle` (a channel/route of one connection) is NOT host-chosen and is unique.

I read each in-memory table as a kernel reads a translation cache (TLB): an entry serves the right tenant only if the
tenant is part of the entry's key (its tag), or the entry is re-validated against the asking route's scope on every
use, or the table is flushed when the tenant changes. I want to know, for every long-lived in-memory table, which of
these holds.

## Your input

A file with one line per candidate: `path:line:declaration`. Each is a struct field (or a `static` / `thread_local!`)
whose type is a map, set, queue or cache. Your slice is the file named at the end of this brief.

## What to do for each line

1. Open the file at that line with the `read` tool (use offset/limit; these files are large: NEVER read a whole file,
   read 40 to 120 lines around what you need). Read the doc comment and the surrounding struct.
2. Decide the table's **lifetime**: `process` (lives in the daemon's handler/core or a static, across requests of
   different routes), `route` (owned by one route/connection/binding), `request` (a per-request or per-pass scratch
   struct, a function parameter, a borrowed `&` field, a value built and dropped inside one call), `test` (only under
   `#[cfg(test)]` or a test-support feature), or `config/static-data` (configuration or constant data, no tenant data).
   For `request`, `test` and `config/static-data` write the class and move on: no further work.
3. For `process` (and `route` where one route can be used by two tenants) find how the key is built: grep the field
   name for `.insert(`, `.entry(`, `.get(`, `.contains(`, `.remove(` and read the call sites until you know exactly
   what string/tuple the key is. Then record:
   - `key`: what the key is made of (e.g. `session id alone`, `project digest + session id`, `reader_key (digest +
     principal term)`, `root path bytes`, `RouteHandle`, `store rowid`, `sha256 of content`, `64-bit hash of ...`).
   - `holds`: what a value holds (text served to a model or a host? a flag? a count? a cancellation token?).
   - `project_in_tag`: yes / no / n-a.
   - `principal_in_tag`: yes / no / n-a (n-a where the value can hold nothing that differs by principal).
   - `guard`: if the tenant is not in the key, what else keeps one tenant's entry from serving another: a
     re-validation on use (name the function), a lineage rule asked before use (name it), a flush (name where), or
     `none found`.
   - `verdict`: `TAGGED`, `REVALIDATED`, `GUARDED-ELSEWHERE`, `CONTENT-ADDRESSED` (key is a digest of the value's own
     input, so equal keys mean equal content), `NO-TENANT-DATA`, or `SUSPECT` (an entry made for one project or one
     principal can be read, or can change an answer, for another, and you found no guard). For `SUSPECT` add two or
     three sentences: the exact call path (function names, file:line) by which tenant B meets tenant A's entry.
4. Be exact. Do not guess: where you could not determine the key in the time you have, write `UNDETERMINED` and say
   what you read.

Pay special attention to tables keyed by a **project alone** (digest or root) whose values hold or decide something
that belongs to one **principal** (principal-scoped records, a person's captured messages, a person's session, a
person's notes), and to tables keyed by a **session id alone**.

## Output

Write your result as a tab-separated file at the output path named below, one row per input line, columns:
`path:line	field	lifetime	key	holds	project_in_tag	principal_in_tag	guard	verdict	note`
Write it in parts: a first write of at most 100 lines, then append each further part of at most 100 lines in a call
of its own (`cat >> FILE <<'EOF'` ... `EOF`, the here-document's body starting with a letter or `#`). One response
that carries a whole long file is cut off after 300 seconds and lost.

Then answer me with: the count of rows by verdict, and the full text of every `SUSPECT` and `UNDETERMINED` row with
your reasoning. Keep the answer under 600 words.

## Rules of this host (they bind you)

- Read-only: change nothing under `/data/tsw/checkout`. No `git checkout`, no `git stash`, no build, no test run.
- Write no Python and start no Python interpreter. Use `grep`, `rg`, `sed -n`, `awk`, `wc` and the `read` tool.
- Scratch files go only into the directory `/data/tsw/tmp/h404.3cf1hi/` (it exists). Never list or glob the
  directory `/data/tsw/tmp` itself (it is shared and huge): name full paths inside `/data/tsw/tmp/h404.3cf1hi/`.
- Read no git branch other than the checked-out tree, no pull request, nothing on the network.
- Leave unread every file whose name marks it as holding a login, a token, credentials or a key (`.env`, `.netrc`,
  `.npmrc`, key files).
- Work for at most about 35 minutes. If you run short of time, finish the `process`-lifetime tables first and mark the
  rest `UNDETERMINED`; an honest partial table is worth more than a guessed full one.

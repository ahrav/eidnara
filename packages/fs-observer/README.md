# fs-observer

`fs-observer` is the credential-free reference script provider for local filesystem and
Git predicates. It reads exactly one JSON request from stdin and writes exactly one JSON
response to stdout.

```json
{"scalar":null,"config":{"kind":"path_exists","path":"/workspace/result.json"}}
```

A successful check exits `0` and returns `{"events": [...], "scalar": {...}}`. An empty
`events` array means the filesystem or repository was checked and the condition did not fire.
A check that could not be performed exits nonzero, writes no stdout, and writes one JSON line
to stderr: `{"code":"...","message":"..."}`. The message of a `git_error` names the Git command
and its exit status, and repeats none of Git's own words, which can quote a line of any file
that a link in the repository leads to.

## Configuration

A request's `config` is one atomic predicate or `{ "any": [...] }` containing one to four
atomic predicates. Unknown fields are rejected. Every atomic predicate may also carry the optional
authoring audit field `resolved_path_exists`; authoring sets it to `false` when the source path was
relative or the resolved path did not exist yet, and the provider otherwise ignores it.

| Kind | Fields | Fires when |
| --- | --- | --- |
| `file_contains` | `path`, `needle`, optional `absent` | The readable regular file contains `needle`, or does not contain it when `absent` is true. The file is scanned in bounded chunks; a FIFO, device node, or directory is `unreadable_path`. `needle` is at most 64 KiB of UTF-8. |
| `path_exists` | `path`, optional `gone` | The path exists, or does not exist when `gone` is true. A missing path is an observation, not an error. |
| `mtime_after` | `path`, `since_ms` | The readable path's mtime is later than `since_ms`. Each later mtime is a new occurrence. |
| `git_commit_after` | `repo_path`, optional `ref`, `sha` | The local ref (default `HEAD`) is a strict descendant of `sha`. Each newly observed descendant commit is a new occurrence. |
| `git_tag_matching` | `repo_path`, `pattern`, optional `above` | A newly observed local tag matches Git's tag-list glob and, when supplied, is semantically newer than `above` (SemVer 2.0.0 precedence with exact numeric identifiers and ASCII order for alphanumeric ones). `above` must be a valid SemVer version; a tag that is not one never counts as newer. `pattern` must not start with `-`. A tag listing above 16 MiB is `git_error`, and so are a poll over a directory of the repository's loose tags that cannot be listed, one over more than 8,388,608 names that Git reads in those directories, and a listing at which Git warns that it ignored a broken ref: one such tag, also outside the pattern, ends every poll of that repository until it is mended. |

The scalar is opaque to callers and must be passed back unchanged. It is a scalar-diff value
(observed-vs-stored, emit-on-change) that records the last state of each predicate. The wire
field was renamed from `cursor` to `scalar` to match the contract note's scalar-diff naming pin
before any consumer existed, so no compatibility shim is needed. A condition fires on its first
matching observation and when it enters a matching state again; unchanged states emit nothing.
Each event has this shape:

```json
{
  "id": "provider-minted sha256",
  "kind": "path_exists",
  "path": "/canonical/path",
  "predicate": {"kind":"path_exists","path":"/requested/path"},
  "observed": {"exists":true},
  "fired_at_ms": 1786320000000
}
```

The identity preimage is
`local-fs:<canonical_path>:<canonical-predicate-sha256>:<occurrence_marker>`. The predicate hash
covers every field except `resolved_path_exists`, so an authoring pass that updates the audit
marker after the path appears keeps the same scalar key and does not re-fire. The occurrence
marker combines the observed value (mtime, commit, tag, or boolean state) with a per-predicate
firing counter carried in the scalar. Re-polling the same state from the same scalar therefore
preserves identity, while every firing, including a return to a previously reported mtime,
commit, or tag, receives a distinct marker.

## Path fence

Paths are made absolute and symlinks are resolved before the provider evaluates this belt.
The runner remains the authoritative fence. The managed subtree, runtime directory, and
storage subdirectory names come from `release/host-release.json` `layout`; `$XDG_DATA_HOME`
replaces `~/.local/share` when it is set to an absolute path.

| Rule | Exact match |
| --- | --- |
| Fenced roots | `~/.local/share/eidnara/run` and `~/.local/share/eidnara/context`, each including everything under it |
| Fenced basenames | `*binding-key*`, `*.handle`, and `*.lease` at any location |

Other children of `~/.local/share/eidnara/` are admitted unless their basename matches a
fenced basename. A consumer that resolves this package's source through a `tsconfig` path
alias needs `moduleResolution: "bundler"` and `resolveJsonModule: true`, because the fence
imports the release contract JSON.

A link among a repository's loose tags that leads through `/proc` or `/dev/fd` is `fenced_path`
wherever it ends, since each process finds another thing there.

The fence is re-checked immediately before each filesystem or Git operation. `file_contains`
additionally binds the check to the opened descriptor: the file is opened with `O_NOFOLLOW`,
and on Linux the descriptor's `/proc/self/fd` target must equal the canonical path, so a
symlink swapped in at any path component between the check and the read is `fenced_path`
rather than a read of the fenced file. The other predicates rely on the re-check alone.

## Local conformance

```sh
bun test
bunx tsc --noEmit
bunx biome check .
bun run build
bun run smoke
```

`bun run check:repo` at the repository root runs the first four for every package.

The smoke example creates a real temporary file, invokes the executable twice, and verifies
that the returned scalar suppresses the unchanged second observation.

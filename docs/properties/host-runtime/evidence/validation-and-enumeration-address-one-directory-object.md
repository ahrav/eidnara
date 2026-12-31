# validation-and-enumeration-address-one-directory-object

Scope note: the directory objects here are payload generations - content-addressed
on-disk directories under `generations/`, named by the SHA-256 of their canonical
manifest bytes. Nothing in this record concerns the connection generations of
`connection.rs`, which have no filesystem identity at all.

## Discovery trigger

The class recurred. `a9489c35` fixed it in validation; `0827dbc8` fixed the same
split in `prune` eight review rounds later, and its own message says so: "the same
correction already applied to validation's unlisted-entry walk". Two independent
discoveries of one shape is the trigger to sweep rather than patch.

## Evidence trail

Both instances read as diffs. In `a9489c35` the unlisted-entry walk re-resolved
the digest pathname while the manifest-listed files were verified through the
retained descriptor, so a replacement holding only the expected names satisfied
the walk while the returned `ValidatedGeneration` still pinned the original
directory and its unlisted content. The fix is `walk_generation_tree(dir, ...)`
at `crates/host-runtime/src/generation.rs:1238`, with the reasoning recorded at
`:623`. In `0827dbc8` `prune` enumerated with
`std::fs::read_dir(self.root.join(GENERATIONS_DIR_NAME))` while every
`remove_tree` below it acted on `generations_fd`, so a replacement directory at
that name, populated with chosen names, could drive deletions inside the pinned
store. The fix is `read_dir_names_partitioned(&self.generations_fd)` at `:1964`,
reasoning at `:1961-1962`. `read_dir_names_partitioned` (`store_fs.rs:371`) and
`read_dir_entries` (`:348-358`) enumerate the open directory
description through `Dir::read_from` (`:350`), which is what makes the listing
unredirectable.

## The sweep

Inside `generation.rs`, no third instance of that shape exists. Every
directory-relative operation in production code resolves against a pinned
descriptor - `root_fd`, `generations_fd`, `temp_fd`, or a `dir`/`parent`
argument. The only non-descriptor filesystem call in production code is
`open_source_file` (`generation.rs:2157-2170`), which opens a pathname from `CWD`
with `O_NOFOLLOW`, and its subject is a staging
*source*, not a store object; `preflight_source` (`:2147`) uses it for capacity
sizing, and `copy_source_into` re-opens the same source by pathname at `:2195`
under a before/after identity check (`:2196`, `:2222`).

The class does survive, in two weaker forms.

First, at the `ValidatedGeneration::descriptor_root_path()` boundary. That
accessor (`crates/host-runtime/src/generation.rs#descriptor_root_path`) is the
deliberate escape hatch, documented there as proving no content of a later open.
It answers a path rooted in the generation's descriptor, `/proc/self/fd/<n>` on
Linux (`crates/host-runtime/src/harness_closure.rs#descriptor_path`). Two
consumers read through the descriptor itself, by `open_verified_file`:
`crates/daemon/src/bin/eidnara-host.rs#generation_launcher` and the search
selection's copy of a seed
(`crates/daemon/src/search_replacement/selection.rs:538`). The other hands the
rooted path down:
`crates/daemon/src/bin/eidnara_host/serve.rs#local_embeddings_component`, from
which `crates/daemon/src/bin/eidnara_host/payload_local_embeddings.rs#component`
makes the paths of the model's bundle and of the ONNX Runtime library. The
serving process holds the descriptor until it ends
(`crates/daemon/src/bin/eidnara_host/serve.rs#run`), so a directory replaced at
the digest's name redirects neither. What stays is by entry: the loader opens the
files below the root again by name, and compares them with the hashes of the
generation's manifest and of the bundle's own, which the first authenticates. So
two store objects are guarded by the descriptor against a replaced directory, and
by content hash against a changed file.

Second, entry-level double resolution under an identical pinned parent, at four
sites. In `prune`, a name comes from the pinned listing (`generation.rs:1964`),
`is_quarantined_schema` re-opens it (`:2012`, opening at `:1808`),
`rename_to_temp` moves a directory to a staging temp's name (`:2018`), and
`remove_tree` opens that name, a third open
(`:2019`, then `store_fs.rs:239`): the classification descriptor and the
removal descriptor are distinct opens. `discard_unselected` validates the
directory of the digest (`generation.rs:1875`), then renames what stands under
the digest's name (`:1884`). In `promote_temp`, `valid_occupant` at `:1577` and,
behind the exchange, `validate_full_start` at `:1609` each open the digest name
fresh (`:1087`), and both generations are discarded. In `walk_generation_tree`,
`statat` decides an entry's type (`generation.rs:2353`) and `open_child_dir` then
opens it (`:2368`), while the `S_IFREG` arm (`:2372-2373`) records a name from
`statat` alone even though the hash check opened that file separately at
`:1222`.

These are not the fixed shape: the parent is identical in each, so nothing at the
`generations` name can redirect them, and `open_child_dir` re-applies the
owner-only predicate on every open (`generation.rs:2269-2276`). What they share
with the class is exactly what the property statement names - the read, walk, or removal does not
go through a descriptor the operation pinned for that entry. One limit is
structural: `remove_tree`'s final `unlinkat(parent, name, AtFlags::REMOVEDIR)`
(`store_fs.rs:250`) has no fd-based equivalent, so a fully descriptor-relative
removal is
not expressible and the property can only ever be about the parent.

## Failure scenario

Both shipped instances turned a validation or a deletion into a decision about a
directory other than the one the operation was holding. The prune instance is the
worse of the two, because `0827dbc8` notes the consequence is unrecoverable: "the
later namespace-anchor failure cannot bring those bytes back." The model's
files fail differently: a directory replaced at the digest's name is not reached,
and a file changed under the pinned directory ahead of the load is caught by its
hash, so the embedding lane is disabled.

## Timing windows and dependencies

Fault class H6: a directory replacement between the pin and the use, under the
transaction lock. The window of the model's files is wider than the in-store
ones, since it spans from the validation at the start
(`crates/daemon/src/bin/eidnara_host/serve.rs#prepare_running_generation`) to the
lane's first use, in a process that holds `lifetime.lock` rather than
`transaction.lock`. A replaced directory does not enter it, a changed file does.

## What a test must construct

For the in-store shape, a replacement directory planted at the operation's name
between the pin and the walk or removal - Linux-gated, and the two fixed
instances have regressions. For the model's files, two halves, and each stands:
`crates/host-runtime/src/generation.rs#descriptor_root_survives_generation_path_replacement`
replaces the directory at the digest's name and reads the old bytes through the
rooted path, and
`crates/daemon/src/bin/eidnara_host/serve.rs#a_full_child_forgets_its_stamp_when_first_use_refuses_an_asset`
changes the model, and in a second pass the library, behind the check, and the
lane refuses each by its hash. Nothing prevents a later consumer of the rooted path that
checks no content.

## Investigation log

### Q: How many more instances exist? A sweep of every pathname-based call in the store would settle it

- Sources examined: every filesystem call site in `generation.rs`
  (`std::fs::*`, `openat`, `statat`, `chmodat`, `mkdirat`, `unlinkat`,
  `renameat`, `renameat_with`, `Dir::read_from`), production code only;
  `git show a9489c35` and `git show 0827dbc8` for both diffs; all consumers of
  `ValidatedGeneration::descriptor_root_path()` and `open_verified_file` in
  production code
  (`crates/daemon/src/bin/eidnara_host/serve.rs#local_embeddings_component`,
  `crates/daemon/src/bin/eidnara-host.rs#generation_launcher`,
  `crates/daemon/src/search_replacement/selection.rs:538`).
- Findings: as above. Zero remaining instances of the directory-level shape
  inside `generation.rs`, and none in `serve.rs`, whose paths are rooted in the
  generation's descriptor; four entry-level double resolutions under an identical
  pinned parent.
- Missing evidence: whether any of the four entry-level resolutions is reachable
  by a writer that is not excluded by `transaction.lock`.
- Conclusion: the sweep is done for `generation.rs` and answers the question
  there - no third instance. `ValidatedGeneration` hands out no pathname of its
  directory, only the path rooted in its descriptor, and the loader's own check
  covers the content behind that. No test sweeps later call sites, so the property
  stays open to a new one.

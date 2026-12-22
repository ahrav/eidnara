# Generated root vectors

An outside seat's research lane (h80, attack, review) of the campaign `eid-1`, kept on the branch
`eid-outside/eid-1/h80-review` by the lead's ruling of 22 December 2026 so that a ticket's author can run it. No
gate runs these files, and they belong to no pull request.

The identity a mapped Bind selects stands twice: `mapped_root` in `crates/portable-gateway/src/identity.rs`, and
`resolveProjectRootDirectory` with the home rule of `resolveProjectIdentityForSession` in
`packages/opencode-plugin/src/features/context/project-identity.ts`. `../fixtures/root-parity.json` holds them
together by hand-written vectors. This lane generates vectors: random trees of directories, files, links and `.git`
entries, and for each tree a set of directory spellings and home directories, with the plugin's own answer.

## The files

- `gen.ts` builds the trees under a directory and writes their entries and cases, each path relative to its tree.
- `trees.ts` holds what `gen.ts`, `check.ts` and `fixture-under.ts` share.
- `check.ts` asks the plugin again under the runtime that runs it and compares with the gateway's answers; with
  `--build` it stands the trees of a written file up under another directory.
- The ignored test `the_generated_root_vectors` of `src/identity.rs` is the gateway's side.
- `fixture-under.ts` runs the cases of `root-parity.json` through the plugin under either runtime.
- `plugin-home.ts` and `bind-once.sh` answer one directory under the `HOME` of the environment, the plugin and a
  built gateway.
- `bind-many.ts` sends the cases of a written file to a built gateway as mapped Binds and compares each refusal
  with the test's answer.
- `output/` holds what the runs below wrote: `seed-*.json.gz` from `gen.ts`, `answers-*.json.gz` from the test.

## A run

From the repository's root, with `G=crates/portable-gateway/tests/generated-roots` and an empty directory `$B`
that no checkout holds:

```
bun run $G/gen.ts 11 400 60 $B seed-11.json
GENERATED_ROOT_VECTORS=seed-11.json GENERATED_ROOT_TREES=$B GENERATED_ROOT_ANSWERS=answers-11.json \
    cargo test --locked -p portable-gateway --lib the_generated_root_vectors -- --ignored
bun run $G/check.ts seed-11.json $B answers-11.json
bun build $G/check.ts --target node --outfile check.mjs && node check.mjs seed-11.json $B answers-11.json
```

`GENERATED_ROOTS=wide` adds names that are not ASCII, composed and decomposed, a name with a blank, one with a
line feed, names of dots, a name of 200 bytes and chains of 39 and of 45 links. `GENERATED_ROOTS=closed` makes one
directory of some trees a directory nobody may enter. A file of `output/` runs without `gen.ts`: `gunzip -k` it and
stand its trees up with `bun run $G/check.ts --build seed-11.json $B`.

## What the runs gave

At the default branch's `1d13738972`, on an aarch64 host, with Bun 1.3.14, Node 26.15.1 and rustc 1.98.1. A case
falls under a difference the fixture names where its folded spelling does not resolve, or resolves to no directory:
the gateway binds nothing there. Every other case is held to one answer.

| run | cases | does not resolve | no directory | held to one answer | agree, plugin under Bun | differ under a home with a parent component | differ otherwise | agree, plugin under Node |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| seed 11 | 24,000 | 9,269 | 1,117 | 13,614 | 13,453 | 161 | 0 | 13,614 |
| seed 12 | 24,000 | 9,336 | 1,151 | 13,513 | 13,346 | 167 | 0 | 13,513 |
| seed 13 | 24,000 | 9,336 | 1,115 | 13,549 | 13,365 | 184 | 0 | 13,549 |
| seed 14 | 24,000 | 9,381 | 1,127 | 13,492 | 13,319 | 173 | 0 | 13,492 |
| seed 21, wide | 18,000 | 7,761 | 719 | 9,520 | 9,394 | 126 | 0 | 9,520 |
| together | 114,000 | 45,083 | 5,229 | 63,688 | 62,877 | 811 | 0 | 63,688 |

Seeds 11 to 14 are 400 trees of 60 cases each, seed 21 is 300 trees. The gateway bound none of the 50,312 cases
under a named difference. The 811 cases are one fault: Bun's `realpathSync.native` folds a parent component out of
the home directory's spelling before it follows a link, where `std::fs::canonicalize` and Node follow the link
first. The three vectors this branch adds to `root-parity.json` hold its smallest tree. No generated case holds an
empty home directory, which is the second fault the seat reported: `HOME= node plugin-home.mjs <the account's home>`
binds it, since Node's `os.homedir()` answers the empty string there, where `HOME= bun run $G/plugin-home.ts` and
`$G/bind-once.sh "" <the account's home>` refuse it.

Seed 2 with `GENERATED_ROOTS=closed`, 200 trees of 60 cases: beside 89 cases under a home with a parent component,
the gateway bound 2 of the cases whose spelling Bun does not resolve. Each is a link whose target ends in `/.`
inside a directory nobody may search: glibc's `realpath` names that directory without searching it, and Bun's
fails with EACCES. No session runs in such a directory. Under Node the 6,616 cases held to one answer agree.

The built gateway, `target/debug/eidnara-host gateway` of the same commit with no daemon behind it, answered each
case of the six files as the test's `mapped_root` did (`bun run $G/bind-many.ts seed-11.json $B answers-11.json`):
of 126,000 mapped Binds, each with its home directory in `HOME`, it refused 57,543 with `directory_unresolved` and
passed 68,457 on to `daemon_unreachable`, and 0 differ from the test's answers.

By hand, the three readers also agree where `HOME` is unset (the account entry's home directory is refused) and
where it is relative, with and without a leading parent component, each reader started in one directory.

## What the runs do not establish

The trees hold at most ten directories and no name that is not UTF-8, no path near 4,096 bytes and no mount
point, and no tree changes between the two readings. One Bun and one Node were run: Bun 1.3.14, which the
repository's README names, and Node 26.15.1, this host's. The Bun that OpenCode ships and Node 24.24.0, which the
Pi closure pins, were not. The cases' answers come from the plugin's functions with git answered by a stub, as
the fixture's test answers it.

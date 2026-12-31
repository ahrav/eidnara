OUTSIDE use: a joint run passes with no host revision: the empty string and the README's placeholder are both taken

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h381 (use, ergonomics; O4.4). Host x86_64, rustc 1.98.1; crates at the tag `contract-release-1` (`9e3cff10a6`) in a second repository as the README of the default branch (`33bded449b`) gives them; pinned build `560a3d1a…5b13`. Records: `~/research/outside/h381/other/D2-empty-host-revision.txt` and `green/D2-keep-with-serde-json-nocapture.txt` on the seat's host and, once pushed, under `outside/h381/records/` on `eid-outside/eid-1/outside-h381-ergonomics`.

**What I did and saw.** The README's block calls `run_dir(&mut provider, &fixtures, "the revision of your host")`. A person who types the block and forgets that one string keeps a result that reads, word for word:

```
  "contract_version": 1,
  "build": "560a3d1ae62ec984050837f0bcc4422e988bb2a185566ef3dd3b7c5b40e15b13",
  "host_revision": "the revision of your host",
```

and the same block with `""` in that place (`tests/d2empty.rs`, `cargo test --test d2empty -- --nocapture`) prints

```
  "host_revision": "",
```

and `test result: ok. 1 passed`. Both runs pass, 31 cases of 37, and nothing in the output says that the result names no host. The tree does the same once on purpose: `crates/daemon/tests/portable_gateway/planted.rs:1292` runs `portable_conformance::run(&mut memory_only(), &[case], "")`.

**For O4.4.** "Each joint test result names the host revision": the suite holds its caller to nothing here, so a result can be green and name none. Of the three names it is the only one that a person supplies, and the only one with no check: `contract_version` is a constant of the crate and `build` comes from the provider.

**Where it stands.** `crates/portable-conformance/src/suite.rs`, `run` and `run_dir` (`host_revision: &str`, copied into the report as it is); `README.md`, the block under "A second repository, with Rust 1.98 or newer".

**What I would change.** At the boundary that owns the name, `run`: a host revision that is empty or blank fails the run before any call, as an empty run does today ("An empty run fails"), with a reason that names the argument. That is one check and one test; it turns the tree's one `""` into a named lane. A placeholder cannot be caught by the suite; the README's block can stop offering one: `option_env!("HOST_REVISION").expect("HOST_REVISION names the commit or the release of the host")`, or a line that says "replace this string" where the string stands. I did not prototype this one: it changes what a run that passes today does, which is the contract owner's to weigh.

**Limits.** Two runs, on the pinned build; the default branch's `run` has the same signature and copies the string the same way (`suite.rs`, `host_revision: host_revision.to_owned()`), which I read and did not run with an empty string.

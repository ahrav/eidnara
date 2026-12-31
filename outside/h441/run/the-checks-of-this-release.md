# The checks of eidnara-2026.12.29

The release is the merge of #2367, commit `64398ec5bae7`, whose tree is `6ce5fcf81c4e`. Times are UTC on 29 December 2026. "The seventh" is `eidnara-2026.12.28.4`, the release before.

**What was checked where.** All on x86-64, on one machine with 48 threads, with Node.js 24.24.0, OpenCode 1.19.6 and, but where a row says otherwise, Pi 1.10.0.

- **The release's tree** is `6ce5fcf81c4e`. The walks ran on the five packages built from commit `f1ac75d9d2e8`, which has the same tree. The packages were built once more from `64398ec5bae7` on the same machine, with the daemon, the addon and all JavaScript compiled anew, and their five digests are the same.
- **The packages** hold the tree's files and, beside them, the licence of the repository and the notices of the libraries of others. The daemon and the addon are linked for glibc 2.28 with zig 0.15.2 and cargo-zigbuild 0.24.1. All else is built by README's "Install".
- `R` is a build of main at `027f3421b58a`, at 18:53, 70 files behind the release's tree. No row counts by `R` alone.
- **From the seventh to this one:** 905 commits with those of the merges. The stored form is the same: `baseline.sql` of the Memory Store, of storage and of retrieval, and the Kernel's `schema.rs`, byte for byte.

## The suites

| Check | Result |
| --- | --- |
| The whole Rust suite on the release's tree | **13,108 of 13,109, 22:40Z.** The one red, `sticky_shared_ancestors_admit_only_private_descendants`, wants a temporary directory that is shared, and this machine gives each run one of its own. In two jobs of main's hosted run on the release's own commit, where that directory is shared, it passed |
| Clippy over the whole workspace with warnings as errors, format, the tests in the documents, on the release's tree | **green, 22:40Z** |
| TypeScript, types, lint, on the release's tree | **green, 22:40Z:** 6,964 of OpenCode's plugin, 1,591 of Pi's, 1,044 of the CLI's, 1,115 of the end-to-end package's scripts, 307 of the root's scripts |
| End to end with a real daemon, and the drills, on the release's tree | **green, 22:40Z:** 252 passed, 43 skipped, 0 failed; the five drills each red under its break and green behind it |
| Citations, the verifiers, documents with warnings as errors | **green** in main's hosted run, the row below |
| Hosted runs | **green, 21:31Z:** main's whole run on the merge of #2367, the release's own commit, 15 of 15 jobs that ran |

## What had a user in the seventh that he has not in this one?

| Check | Result |
| --- | --- |
| By source, by a reader who wrote none of it, from the seventh to main at 18:53 with #2260 | **No loss that holds the release.** Sixteen points in which some user gets less or other than before, each read in the code. Those that a user can meet stand on the page |
| By packages, the seventh beside this release, fourteen users of OpenCode with other keys, sign-ins and providers | **as listed, 20:20Z, 14 of 14:** nobody gets less. On `R` the same, 19:52Z |

## Walks on packages

| Check | Result |
| --- | --- |
| An open session over the update from the seventh, both harnesses, idle and with a summary at work | **green, 20:17Z:** 24 of 24. On `R` the same 24, 19:50Z |
| **The way back, from this release to the seventh,** an open session in both harnesses | **green, 20:17Z:** 24 of 24. Each message stands once, itself or in a summary, nothing is summarized twice, the rules are in every session. On `R` the same 24, 19:50Z |
| The update by `eidnara daemon restart`, from `eidnara-2026.12.27.2`, both harnesses | **green, 20:28Z:** 10 of 10 |
| The same from the seventh | **green, 22:45Z:** 8 of 8 with the walk as it was, and 8 of 8 with a count that leaves out the processes named here. An earlier run, at 21:15Z, was red in one case of the eight: in Pi with no daemon left, the walk found one process more with the daemon's program when it counted. A probe beside the later runs shows such processes: 32 times a daemon started Pi or OpenCode for a model call, and for 3 to 13 ms the new process still had the daemon's program. In no home did a second daemon run beside the first |
| One store opened in turn by an older release, by this one, by the older one and by this one: `contract-release-1`, `eidnara-2026.12.27` and `eidnara-2026.12.27.2` | **green, 20:21Z:** 3 of 3 |
| The old copies of transcripts that `eidnara-2026.12.27` left | **green, 20:21Z:** 1 of 1 |
| **A session deleted in Pi, and `/eidnara-forget`** (new) | **green, 20:17Z.** Behind "no" nothing goes. Behind "yes" the memory store names the session no more, its rule keeps both memories, and the other session keeps every row |
| Rules that arrive in the next session, made-up messages (new) | **green, 20:17Z:** 6 of 6 |
| The last message ahead of an end, OpenCode and Pi, alone on the machine | **green, 20:43Z:** 7 of 7, 0 of 108 messages lost. On `R` the same, 20:03Z |
| No model, by the step of the page | **green, 20:28Z:** 14 of 14 |
| Going back with `disable` in the file | **green, 20:25Z:** 3 of 3 |
| The gateway, and the older release beside it | **green, 20:24Z:** 5 of 5 |
| A user of a gateway who opens a session without it, from `eidnara-2026.12.27` | **green, 20:23Z:** 2 of 2 |
| A session with a summary in Pi 1.10.0, 1.11.0 and 1.12.0 | **green, 20:23Z:** three of three cases each |

## The five files

| Check | Result |
| --- | --- |
| `bun run smoke:tarballs` on the build for glibc 2.28, with the notices in it | **green, 20:15Z:** 125 steps |
| The highest glibc symbol that the files ask for | **2.28** in the daemon and in the addon, 2.27 in ONNX Runtime, 20:44Z |
| A scan of all files for paths, host names, logins and keys of the machines that built them | **nothing of ours, 20:44Z.** One path of the form `/home/user` stands in the daemon, as an example. Five strings in the form of an AWS key id stand in a fixture of the redaction, which the repository has too |
| The notices of the libraries of others | **in each package that holds one, 20:07Z:** 299 crates and three parts more in `host-linux-x64-gnu`, ten libraries in `cli`, two in `pi`, one in `opencode`, none in `shm-native`. Each of the 127 crates that the binaries name is among them. A program collected them, and no lawyer read them |
| An install by README's words on a login with no compiler and no repository, Debian 10 (glibc 2.28) and Ubuntu 24.04, with `setup` and a session in both harnesses (new) | **green, 21:21Z:** 13 of 13 cases in both. In a first run, at 20:49Z, one case of the 13 was red in both: what was typed at Pi's terminal was not in the queue for memory. That walk had set another address for Anthropic in `models.json`, and README says that this keeps it out while no summarizer model is named |
| The five digests of a second build, from the release's commit, against those of the packages that were walked | **the same, five of five, 21:10Z** |

## On a quiet host

| Check | Result |
| --- | --- |
| First starts from an install, ten times | **ten of ten green, 20:35Z:** OpenCode first and then Pi and a second OpenCode in 22.5 to 23.2 s, Pi first and then OpenCode in 10.7 to 11.0 s, on a load of 0.3 to 1.6 |

## The standing check

**Inside the bounds, 22:32Z.** Four readings of later sessions, made on the release's own commit: 1,666, 1,500, 1,563 and 1,630, a mean of 1,590. The bounds were written ahead of the numbers: a mean of 1,545 and none under 1,430, else two more; a mean under 1,466 stops the tag. In each reading none of the 4,843 jobs that read messages for memory was given up, and no call to the model stayed unanswered.

## Not checked

- Any host but Linux on x86-64, and any with musl.
- A kernel older than that of the machine. Debian 10 and Ubuntu 24.04 were walked as file systems on its own kernel.
- A real provider, a real key and a real sign-in: every peer of the walks was made up.
- A real content filter.
- A build of the five files by somebody else, which would have to give the same digests.
- OpenCode with a Bedrock key stored in it beside an AWS profile.

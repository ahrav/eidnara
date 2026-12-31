OUTSIDE use: the build that the README's Install section tells a person to make takes 1 of the hand-over section's 6 lines (release `eidnara-2026.12.29`: no `show`, `archive`, `restore`, `export` or `import`)

## What I need

Nothing. This is an outside seat's finding for the lead. It is a matter of the next release more than of the code, and small; I file it because the documented path of the statement O2.6 begins at the Install section.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6.

### The path

The README of the default branch (ef6c644f22), which is the page that the repository shows, says under Install: "Build them from the newest release: in a clone of this repository, take its tag with `git checkout`. `main` holds changes that no release has yet." The newest release is `eidnara-2026.12.29` (commit 64398ec5ba; `gh release list` marks it `Latest`; the default branch is 2,174 commits ahead of it). The same page has the sections "Handing one workspace's memory to another data root", the archive's paragraph under "Turning Eidnara off", and the sentence "in this release only the seeding mode and an operator's `workspace import` add a memory to it" under the gateway's tool mode.

### What I typed and saw

The program of that release, taken from the release's own tarball (`eidnara-host-linux-x64-gnu-0.1.0.tgz`, checked against its `SHA256SUMS`; `eidnara-host --version`: `sha256: 4e85fc7e31a70feb5dcedda743a9b11b22f9b0e00392275be4ace92c7ddeb53d`), under an empty data root of the seat's own:

```
$ eidnara-host workspace import --workspace w --operator me --from /nonexistent
eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], or delete-memory --workspace <id> [--directory <dir>] --operator <id>
usage: eidnara-host <command>
...
[exit 2]
```

The same first line and status 2 for `workspace export --workspace w --operator me --to <file>` and for `workspace show --workspace w`; the usage lists `workspace erase-record` and `workspace delete-memory` and no other line of a workspace. Of the six lines that the hand-over's section has a person type (`show`, `archive`, `export`, `import`, `delete-memory`, `restore`) the release's program takes 1.

Counts of each line's name in the two READMEs (`git show eidnara-2026.12.29:README.md | grep -c`, and the same on the default branch): `workspace show` 0 and 3, `workspace archive` 0 and 1, `workspace restore` 0 and 2, `workspace export` 0 and 2, `workspace import` 0 and 2, `workspace delete-memory` 1 and 5. So the release's own README is consistent with its program: a person who reads the README inside the checkout of the tag meets neither the section nor the lines. The person who reads the repository's page, follows its Install section to the letter and then follows its hand-over section gets status 2 and a usage text at the first line, `workspace show`.

### For O2.6

Of the statement's four acts, the newest release that a person can install has a line for two: a workspace's memory is created by its first write and deleted with `workspace delete-memory`. It has none to archive it and none to transfer it. Everything else that this seat reports was typed on a build of the default branch's tip, which the README's Install section tells a person not to take.

### What I would change

Either of two, whichever the lead's release plan gives: cut a release that has the five lines; or, until one is cut, have the default branch's README say at the head of the three passages which lines need a build of `main`, as it already does for single commands elsewhere ("The contract release's pinned build does not have the command", "A build from this checkout's source has the mode").

The record: `~/research/outside/h482/out/release-probe.txt`.

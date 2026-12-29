OUTSIDE use: the Install needs a C compiler and linker that its prerequisites do not name, and no release holds built packages

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), condition 8 of the work laptop: the machine has no compiler. Build: `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, host x86_64 (Amazon Linux 2023), Rust 1.98.1, Bun 1.3.14, Node.js 24.24.0, npm 11.21.3.

**What I saw.** The README's Install names its build prerequisites in one sentence: "Build prerequisites: Rust 1.98 (`rust-toolchain.toml` selects it), [Bun](https://bun.sh) 1.3.14, Node.js 24.24, and `npm`." A person who has exactly these four, and no C compiler, stops at the second line of the block, 6 seconds in (2 seconds in a repeat with the crates already fetched):

```
$ cargo build --release -p daemon --bin eidnara-host --locked
    Updating crates.io index
error: linker `cc` not found
  |
  = note: No such file or directory (os error 2)

error: could not compile `quote` (build script) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `proc-macro2` (build script) due to 1 previous error
... (25 lines of "could not compile `<crate>` (build script) due to 1 previous error" in the repeat of the run)
```

The words are cargo's, and they lead a person who knows Rust to the cure; the README says nothing of it. With the C compiler and binutils back on the path (gcc 11.5.0 as `cc`, binutils 2.41) and still no `g++`, no `clang` and no `cmake`, the whole walk went through as written: all seven lines of the build block, `npm install`, both setups, a rule stored in Pi (`Memories: 1`) and found in the block of a second Pi session and of an OpenCode session. So the unnamed prerequisite is one: a C compiler with its linker (`cc`, `ld`, `as`). A C++ compiler and cmake are not needed (one run each way).

**No way round it.** The README says "The packages are at version 0.1.0 and are installed from tarballs built from this repository. They are not on the npm registry." The newest release holds no tarball either: `gh release view eidnara-2026.12.28.4 --json assets` lists one asset, `the-checks-of-this-release.md` (9,613 bytes). So on a machine where a person may not install a compiler, which is the usual state of a company laptop outside engineering, there is no documented way to an installed Eidnara: the count of install paths that need no C toolchain is 0.

**How the condition was made.** The seat may neither mount nor remove system files, so the person's `PATH` was `/opt/node/line-24/bin`, the person's npm prefix, a directory with `cargo`, `rustc` and `rustdoc` alone, and a directory of links to every program of `/usr/bin` except `cc c89 c99 gcc g++ c++ cpp clang* x86_64-amazon-linux-* gcc-ar gcc-nm gcc-ranlib ld ld.bfd as ar nm ranlib strip objcopy objdump cmake* ccmake* llvm-* gcov*` (and no Python, by this run's rule). Round 2 put back `gcc cc cpp x86_64-amazon-linux-gcc(-11) gcc-ar gcc-nm gcc-ranlib ld ld.bfd as ar nm ranlib strip objcopy objdump`. Limit: a program that names `/usr/bin/gcc` by its whole path would still have found it; cargo, rustc and the `cc` crate look the name up on `PATH`, and the failure above shows they did. One run of each round.

Records on the seat's host: `c/c8/log/02-cargo-build.round1.log` (the repeat of the first round, the text above) and `c/c8/log/02-cargo-build.log` (round 2), `c/c8/log/steps.tsv`, `c/c8/sessions/c8-pi1.txt`, `c8-pi2.txt`, `c8-oc1.txt`.

**What I would change.** (1) Add the C toolchain to the prerequisites sentence, with the package a person installs: "a C compiler and linker (`gcc` with binutils, or `clang`), which Rust needs to link". (2) Either attach the five tarballs that `npm pack` makes (or one archive of them, with its SHA-256) to each release, so that the install block from `package.json` on needs Node.js and npm alone, or say in the Install's first paragraph that there is no built package and what the build takes on disk (the control: `target` 1.9 GB with the 602 MB of fetched inputs in it, `~/.cargo` 365 MB, `~/.bun` 510 MB, `~/.npm` 999 MB; sizes on disk, not downloads).

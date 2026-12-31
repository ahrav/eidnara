OUTSIDE use: the README's Install section has a person build what the release's own page gives built, and names the page's packages in 0 lines

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h441 (use, usability). Host x86_64 (`uname -m`), 31 December, 13:13 to 14:20 UTC. This one stands beside the seat's statement (O3.3): it is a wasted step on the path the seat walked, and it serves the source's condition of an installable release. I file it short.

**What I saw.** I took the README of the default branch (`a90cd67be2`) as the page, and did what its Install section says (lines 528 to 560): "The packages are at version 0.1.0 and are installed from tarballs built from this repository. ... Build them from the newest release: in a clone of this repository, take its tag with `git checkout`", with "Build prerequisites: Rust 1.98 ..., Bun 1.3.14, Node.js 24.24, and `npm`". That was a clone, the tag `eidnara-2026.12.29`, and the block's seven commands: 160 s on 96 cores, with the fetch of the payload's inputs ("about 600 MB").

An hour later I opened what the section's link "newest release" points at (`https://api.github.com/repos/ahrav/eidnara/releases/latest`, `tag_name` `eidnara-2026.12.29`, `published_at` `2026-12-29T23:05:00Z`; the body is `~/research/outside/h441/run/release-page-body.md`). Its first section reads: "**From this release on you can install without building.** The five packages stand at the foot of this page, with `SHA256SUMS`. You need no clone, no compiler, no Rust and no Bun. You need Linux on x64 with glibc 2.28 or newer ... `npm`, and Node.js 24.15 or newer. ... 3. Go on in README under "Install" at "Install the tarballs into a directory of their own"." I did that: five files and `SHA256SUMS` loaded with `curl -L` (377 MB the largest, under a minute here), `sha256sum -c SHA256SUMS` gave five lines `OK`, the five paths of `package.json` changed, `npm install`. The install works (`payload-manifest.json`: `9eef827b...`; the cases on it are in `OUTSIDE-use-table-1-sentences.md`, the part added at its end).

**Where the two texts part.**

- The README has 0 lines that name the built packages: `grep -n -i 'SHA256SUMS\|without building\|built packages' README.md` prints nothing at `a90cd67be2`, and nothing at the tag. Its Install section says "Build them", so a person who reads the page in order builds, and needs Rust 1.98 and Bun 1.3.14 for it.
- Node.js: the README asks for 24.24, the release's page for "24.15 or newer".
- The README's update step 1: "For a new build of Eidnara, build and pack the tarballs as above." The release's page: "In an update this takes the place of step 1, the build".
- The page a person lands on by the link is long (14,593 characters, nine sections), and the sentence that saves the build is its first; the README's sentence with the link does not say that the packages are there.

**What I would change.** One sentence at the head of the README's Install section, ahead of "Build them": "Each release's page holds the five packages built for Linux on x64, with `SHA256SUMS`: load them, check them, and go on at "Install the tarballs into a directory of their own"; build them yourself as below for another platform or for `main`." And in update step 1, "or load the release's five packages". I changed nothing: the README is edited by tickets in work.

**Limits.** I read the release's page through GitHub's API from this host, without a login, and loaded its files once. I did not compare the built packages with my own build beyond the cases named above; the page itself says that their digests differ from a person's own build.

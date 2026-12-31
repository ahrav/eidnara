OUTSIDE use: a prototype by which the schema line names the schema of the build that wrote it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h441 (use, usability), for the source's statement O3.3. It is the prototype for `OUTSIDE-use-schema-line-names-main.md`: the release's own setup writes the address of the schema on `main` into the person's file, and that schema says of `retention.transient_tools` what the release does not do.

**Where it stands.** Commit `6e4fbe555a` of the branch `eid-outside/eid-1/outside-h441-usability`, on origin/main `a90cd67be2`: 8 files, 134 insertions and 12 deletions, all in `packages/cli`. No pull request.

**What it does.**

- `packages/cli/src/lib/schema-url.ts` (new, 41 lines): `schemaUrl(ref)` gives `https://raw.githubusercontent.com/ahrav/eidnara/<tag>/assets/eidnara.schema.json` for a ref of the form of a release's tag (`eidnara-2026.12.29`, `eidnara-2026.12.28.4`) and the address on `main` for every other ref; `schemaLine(existing, ref)` says what setup writes over a line: its own address where there is none, its own address over one that another build of Eidnara wrote, and nothing over any other value.
- The three places that held the literal use it: `setup-pi.ts`, `setup-opencode.ts`, and `writeEmptyUserConfig` in `jsonc-config.ts`, which `doctor --force` uses.
- The package's build script finds the tag with `git describe --tags --exact-match --match 'eidnara-*' HEAD`, or takes `main`, and hands it to both bundles with `--define`. A person who builds as the README's Install section says stands at the tag, so their build names the tag's schema. Where the sources run unbundled, as under `bun test`, nothing is defined and the address is the one on `main`, as before.
- `packages/cli/README.md` says it in the one line that names the `$schema` URL.

**The runs.**

- Red on the earlier code, green with the change: with `setup-opencode.ts` as it stands on `a90cd67be2`, the new case of `setup-opencode.test.ts` fails with `Expected: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json"`, `Received: "https://raw.githubusercontent.com/ahrav/eidnara/eidnara-2026.12.29/assets/eidnara.schema.json"` (a setup that fills only an absent line leaves the other build's line); with the change it passes. `schema-url.test.ts` (11 cases) holds the address of a release's tag against a value written by hand and rejects seven refs that are no release tag, among them the form that `git describe` prints behind a tag (`eidnara-2026.12.29-3-gabc1234`).
- The package's checks on the commit: `bun test` in `packages/cli` 1,085 passed, 3 skipped, 0 failed in 49 files (93.6 s); `tsc --noEmit` clean; `biome check .` no error and the one warning that `main` has (`src/lib/prompts.ts:356`); `scripts/forbid-comment-markers.sh` and `bun scripts/check-doc-anchors.ts HEAD^1` clean. `bun run check:repo` on a clone of the commit (typecheck, lint, test and build of every package): exit 0, 0 tests failed; by package 30, 47, 7,806, 1,830, 1,085, 1,283 and 307 passed, 30 skipped in all (`run/prototype/proto-check-repo.summary.log`).
- Run as a person: a clone of the commit with a made-up tag on its head (`eidnara-2099.01.01`, in the clone alone), `bun run --cwd packages/cli build`, `npm pack`, and that CLI installed with the tip's four other tarballs. The bundle holds `function buildRef() { return "eidnara-2099.01.01"; }`; without the tag it holds `return "main";`. Then: (1) person `p`, no user file, `eidnara doctor --harness pi --force` wrote `"$schema": "https://raw.githubusercontent.com/ahrav/eidnara/eidnara-2099.01.01/assets/eidnara.schema.json"`; (2) person `o`, whose file held the address on `main` from the release's setup, `eidnara setup --harness opencode` by Enter alone: the line reads the tag's address, every other member as before, the doctor `PASS 10 / WARN 0 / FAIL 0`; (3) person `q`, the same through `eidnara setup --harness pi`, with the list `["bash"]` still in the file; (4) person `r`, whose line I had set to `https://example.test/eidnara.schema.json`: unchanged behind setup. Records: `~/research/outside/h441/run/prototype/`.

**What it leaves open, each the lead's.**

- The step that builds a release's packages has to run in a checkout that stands at the tag, or the line names `main` as today. I could not read that step: no workflow of the repository holds it.
- A tag's address serves only once the tag is pushed; a build from a tag that is not on the remote yet writes an address that answers 404 until then.
- The README's Configuration section (line 1854) still links the default branch's schema; tickets in work edit it.
- A person who updates and does not run setup keeps the earlier line; the README's update steps have setup run.
- The other way to the same end, with no code: one sentence in the README, as `OUTSIDE-use-schema-line-names-main.md` has it under (b).

**Decisions of mine in it.** I let setup move a line that names Eidnara's own schema at another ref, since the README's update steps run setup at each update and a line pinned to the last release would otherwise describe less than the new build does; a value that is not Eidnara's address stays the user's. I kept the rule of what counts as a release tag in `schemaUrl`, so the build script hands over whatever `git describe` found and one place decides. I added no setting.

**Added 14:47 UTC: the address is there for the release that is out.** `curl -s https://raw.githubusercontent.com/ahrav/eidnara/eidnara-2026.12.29/assets/eidnara.schema.json | sha256sum` gives `29c0d5502c190653ccc94e54d30dfd6b198ce95f251f5867594ec87aaf75e9a0`, which is the tag's own file (`git show eidnara-2026.12.29:assets/eidnara.schema.json | sha256sum`), with the release's description of the list ("No text and no digest of such a result is stored, summarized or captured; the harness's own transcript still holds it."). The made-up tag of my run answers 404, as a tag that is not pushed does.

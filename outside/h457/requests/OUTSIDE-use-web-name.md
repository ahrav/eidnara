OUTSIDE use: web-name: huggingface.co, which the README's install step `bun run inputs:fetch` asks

## What I need

Nothing for this seat, which went on without the name. This is the `web-name` request that the owner's rule of 31 December asks for where work needs a name outside the list: the name is `huggingface.co`, and the lead rules whether it joins the list or the build takes its inputs another way.

## What I have

Seat h457 (use, usability). The README's Install block at the default branch's tip (`a0b06f5f818c57633a6afdde93d02b7b5226b084`) holds `bun run inputs:fetch` (`scripts/host-inputs.ts`), which fills `target/host-inputs` from the sources of `release/production-inputs.lock.json`. Of its eight inputs, five have a source at `https://huggingface.co/` (`model_onnx`, 596,392,315 bytes, at `Alibaba-NLP/gte-modernbert-base`; `config`, `special_tokens_map`, `tokenizer`, `tokenizer_config` at `keisuke-miyako/gte-modernbert-base-onnx-f16`), two come from the repository itself, and one from a GitHub release of this repository (`host-inputs-1`, the ONNX Runtime).

**Purpose.** Without those five files `bun run payload:release` builds no payload, so no session of this run can build and install a default-branch build by the README's block on a host that may ask only the listed names.

**What I did in its place, with no request to that name.** The release `eidnara-2026.12.29` on GitHub carries `eidnara-host-linux-x64-gnu-0.1.0.tgz` (377,311,794 bytes; its sum in the release's `SHA256SUMS` checked `OK`), whose `payload/` holds each of the eight inputs. I copied each to `target/host-inputs/<its sha256>` and checked it with `sha256sum -c` against the lock (8 of 8 `OK`); `bun run payload:release` then verified them itself and built the payload. `bun run inputs:fetch` was not run.

**What I would change.** One of: the name on the campaign's list; or the five files as assets of the repository's own `host-inputs-1` release, with the lock's `source` pointed there (the lock already pins size and SHA-256, so the bytes stay the same); or one sentence in the README's Install block that the inputs can be taken from a release's host tarball, as above.

**Limits.** I did not ask huggingface.co, so I do not know what it answers from this host today.

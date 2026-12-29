OUTSIDE use: three small stops of the Install block (a loop that is bash alone, no line that installs Pi, a refused download with no word on carrying the file in)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), the work laptop's walks. Build: `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, host x86_64. Three places where the README's Install stopped a person or needed a guess; each is small, and each has its run.

**1. The tarball loop is the one block that is not the person's shell (condition 5: the login shell is fish 4.10.1, with a profile that prints a line).** Every block of the Install was given to `fish -l -c '<block>'` as it stands, which is a login shell and no interactive one. 16 of 17 steps ran as written; `export PATH="$PWD/node_modules/.bin:$PATH"` works in fish too, and so did the same line with the full path in `~/.config/fish/config.fish`, as the README asks of "your shell's profile". `zsh` is not on the seat's host and was not run. The profile's printed line (`Acme Corp managed device. Activity on this system is monitored.`) came ahead of every command's output and broke none: 0 of 17. The one stop:

```
$ mkdir -p dist-tarballs
  for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
    (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
  done
fish: Missing end to balance this for loop
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
^~^
```

exit 127, and nothing of the block ran, the `mkdir` neither. The cure was a guess that fish's word supports: the same block under `bash -c`, 26 seconds. The block is fenced as `bash`, and nothing says that it needs bash. Change: five plain lines in place of the loop (`npm pack --pack-destination ../../dist-tarballs` run in each package directory by `(cd ...)` is the bash part; `npm pack -w packages/<name> --pack-destination dist-tarballs` from the root is one line a package in any shell, if the workspace run packs the same files, which I did not run), or the sentence "the blocks are bash; in another shell start `bash` first".

**2. The Install has no line that installs Pi (every condition, 13 of 13 walks).** For OpenCode the README gives the command: "install release 1.19.6: with npm (`npm install -g opencode-ai@1.19.6`)". For Pi it says "register the installed package by its path" and goes on with `pi install "$PWD/node_modules/@eidnara/pi"`; a person on a clean machine has no `pi`. The package's name stands 150 lines earlier in the table of harnesses (`@earendil-works/pi-coding-agent`), so the step worked behind a guess: `npm install -g @earendil-works/pi-coding-agent`, which brought 1.12.0, a release the daemon takes as it is. A newer Pi than the daemon's three releases would lead to setup's question about fetching a Pi of its own, which the README describes. Change: one line beside OpenCode's, with the release that needs no fetch.

**3. A proxy that refuses the model's host: the word names the address, and nothing says where a carried file goes (condition 1 with a host policy).** Company proxies refuse hosts by category. With `huggingface.co` and `hf.co` refused (the proxy answers the CONNECT with `403 Forbidden` and a line of the company's web policy), in a clone whose cache of inputs was moved aside:

```
$ bun run inputs:fetch
$ bun scripts/host-inputs.ts
host inputs: https://huggingface.co/keisuke-miyako/gte-modernbert-base-onnx-f16/resolve/3d5fc87c1790e6846bad06013655b0703da47be9/config.json answered HTTP 403
error: script "inputs:fetch" exited with code 1
```

The word leads to one cure: ask for the host to be allowed. It names the first of 5 files of that host (of the 8 inputs, 5 come from two Hugging Face repositories, the model file of 596 MB among them, 1 from this repository's release page and 2 from the clone itself), so a person who gets one address allowed, or fetches one file elsewhere, meets the next. The other cure a person at a company has is to carry the files in. The script supports it, since it verifies what stands in the cache before it fetches: a file placed as `target/host-inputs/<its SHA-256>` is taken (run: with the 9 cache entries in place and the same proxy, `bun run inputs:fetch` answered `verified every locked host input in .../target/host-inputs` and asked the proxy for nothing). Neither the message nor the README says so, and the addresses with their digests stand in `release/production-inputs.lock.json` alone. Change: on a failed fetch print every input that is still missing with its address, its size and the path under which a copy is accepted; one sentence in the Install that names the lock file and `--inputs-dir`.

Records on the seat's host: `c/c5/log/07-npm-pack.log`, `c/c5/log/steps.tsv`, `c/c1/log/05j-inputs-fetch-hf-denied.log`, the proxy's `corp2/proxy.jsonl` (`403-policy` lines), `rig/corp-proxy.mjs` (`H250_PROXY_DENY`). One run each.

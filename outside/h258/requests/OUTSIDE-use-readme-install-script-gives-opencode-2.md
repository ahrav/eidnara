OUTSIDE use: the README's second way to install OpenCode 1.19.6, "OpenCode's own install script", installs OpenCode 2.7.0 today

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h258 (use, ergonomics), 29 December, host x86_64. The README of the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, lines 520 and 521: "For OpenCode, install release 1.19.6: with npm (`npm install -g opencode-ai@1.19.6`), with OpenCode's own install script, or from its release archive for Linux x64. All three hold the same program." The sentence names the version for npm alone. It came with the roadmap's entry of 26 December, "OpenCode may come from its own install script" (#1753). Records: `~/research/outside/out/install-script-o3.txt`, `install-script-o4-1196.txt`.

**The run**, in a home of its own with nothing in it, the script as OpenCode's site gives it:

```
$ curl -fsSL https://opencode.ai/install | bash -s -- --no-modify-path
Installing opencode version: 2.7.0
…
exit 0
$ ~/.opencode/bin/opencode --version
opencode v2.7.0
```

The script asks `https://opencode.ai/update/api/latest/cli/npm` where no version is given (its lines 201 to 203), and that answers `"version":"2.7.0","package":"@opencode/cli"` today. With the version named, the script does what the README says:

```
$ curl -fsSL https://opencode.ai/install | bash -s -- --version 1.19.6 --no-modify-path
Installing opencode version: 1.19.6
$ ~/.opencode/bin/opencode --version
1.19.6
$ sha256sum ~/.opencode/bin/opencode
aab0a58cd7fc5a1f17495b76c08e79989d331653d8b63156aca2f6e9e36d1173
```

which is the SHA-256 that `release/harness-closures/opencode-linux-x64-1.19.6.json` pins. So "All three hold the same program" holds for a person who knew to pass `--version 1.19.6`, and for nobody else: 1 of the README's 3 ways gives another program as written. The third way has the same turn in it: the newest release on OpenCode's release page is `v2.7.0` (published 08:51 UTC today), and `v1.19.6` is the 31st entry of that list (`out/opencode-release-tags.txt`), below 30 entries (19 of the 2.x line, 10 previews of another client, 1 other).

**What the newcomer meets next.** On OpenCode 2.7.0 `eidnara setup --harness opencode` stops at "The OpenCode version could not be read, so setup cannot check it against OpenCode 1.19.6, the release the daemon's harness closure pins." with No preset, and "Setup cancelled: make `…/opencode --version` print its version on a line of its own, or put opencode-ai@1.19.6 first on PATH, and try again." (`out/setup-o-r270.txt`, from the person of `OUTSIDE-use-opencode-2-loads-no-eidnara`). So the newcomer is stopped with a word, one step later than the sentence that sent them there; a yes at that question goes on into a harness in which the plugin does not load.

**What I would change.** In that sentence, the script's own argument: "with OpenCode's own install script (`curl -fsSL https://opencode.ai/install | bash -s -- --version 1.19.6`)", and for the archive the tag `v1.19.6`. One sentence beside it that the script and the release page give OpenCode 2 by default, which Eidnara does not support.

**The smallest check.** The scheduled job named in `OUTSIDE-use-opencode-2-loads-no-eidnara` (ask the address the script asks, compare with the release the README names) covers this sentence as well.

**Limits.** The script as served at 12:31 and 12:37 UTC on 29 December; Linux x64; I did not download a release archive by hand.

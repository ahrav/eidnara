OUTSIDE use: `eidnara projects` reads `directory: here`, and its advice "An empty directory at that path … reaches these memories again" does not hold, where the project's folder lies below another repository

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h454 (use, usability; O2.1). Build: the default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`; `eidnara-host` in the release profile (program sha256 `4358caab7bf40282…`, a second build of that commit), its daemon started with `--payload-dir` under a data root of its own; host x86_64. The writer here is a real Pi process: Pi of `packages/pi-plugin/node_modules` with the extension built by `bun run build`, joined to that daemon by `host.connection_file`, with `"principal":"alice"` in its user tier and the scripted model of `packages/e2e-tests` (`PiTestHarness`, `runScriptedPiToolCall`) calling `eidnara_memory`. `eidnara projects` is the product's command line run from the checkout's source by bun (`packages/cli/src/dispatch.ts`). The host is a gateway with a mapped Bind. Whole lines: `~/research/outside/walk.log`, cases PI11, PI12 and PI14; `$S2` is the scratch root.

**The rule.** A project is the nearest folder at or above a session's directory that holds a `.git`, or the directory itself where none does (the contract's Bind; the README's "Moved and copied checkouts"). `eidnara projects` is the README's command for "what does this data root hold"; for a project whose folder is gone it prints the product's advice on how to reach its memories again.

**Case PI11: a folder above becomes a repository.** Pi, started in the plain folder `$S2/work/notes`, creates a memory for the project (`mem_ddc2154c…`, "The notes ferry leaves the east quay at nine."). Then `git init` in `$S2/work`. Then:

```
Pi in $S2/work/notes   eidnara_memory get  -> {"action":"get","knownAsOf":18,"memories":[],"missingObjectIds":["mem_ddc2154c9c8d59d30393573520b7dae1"]}
                       eidnara_search ferry -> No results found for "ferry" in the memories of $S2/work.
host, mapped to $S2/work/notes, same ids -> bound; Find "ferry": complete, no result; Read of the key: missing
eidnara projects ->
  $S2/work  directory: here  memories stored: 0  waiting: none
  $S2/work/notes  directory: here  memories stored: 1  waiting: none
```

The listing says of `$S2/work/notes` that its directory is here and holds one memory. No session started in that directory reaches it, neither Pi nor a host, and the listing has no word for that. (The search's own sentence names the root it read, `$S2/work`, which is the one sign a person gets.)

**Case PI12: a checkout inside another repository's tree is renamed, and the advice is followed.** `$S2/mono` holds a `.git`, and so does the checkout `$S2/mono/projA` inside it. Pi in `projA` creates `mem_3ba085d7…` ("The projA capstan is greased every friday."). Then `mv $S2/mono/projA $S2/mono/projA-old`.

```
eidnara projects ->
  $S2/mono/projA  directory: gone  memories stored: 1  waiting: none
  An empty directory at that path, with no link on the way to it, reaches these memories again. Making it can need rights that you do not have, as under another person's home.
mkdir $S2/mono/projA
Pi in $S2/mono/projA   eidnara_memory get  -> {"action":"get","knownAsOf":26,"memories":[],"missingObjectIds":["mem_3ba085d767926cfbd83d9b3594cecaf1"]}
                       eidnara_search capstan -> No results found for "capstan" in the memories of $S2/mono.
host, mapped to $S2/mono/projA -> bound; Find "capstan": complete, no result; Read of the key: missing
eidnara projects ->
  $S2/mono  directory: here  memories stored: 0  waiting: none
  $S2/mono/projA  directory: here  memories stored: 1  waiting: none
mkdir $S2/mono/projA/.git
Pi in $S2/mono/projA   eidnara_memory get  -> {"action":"get","knownAsOf":27,"memories":[{"objectId":"mem_3ba085d767926cfbd83d9b3594cecaf1", … "content":"The projA capstan is greased every friday." …}],"missingObjectIds":[]}
```

The sentence that the command prints is contradicted by the run: the empty directory at that path does not reach the memories, because a folder above it holds a `.git`. Once the directory is made, the listing turns to `directory: here` and says nothing more. What does reach them is the README's fuller rule, which stands under "Erasing one memory" alone: "an empty one is enough, and where a directory above it holds a `.git`, one that holds an empty `.git` of its own" (run PI12h, and PI11h and PI11i for the first case: with an empty `.git` in the folder, Pi's `get` and the host's Find and Read answer the record again).

**Case PI14: an inner checkout is taken into the outer repository.** `$S2/mono/projB` holds its own `.git` inside the tree of `$S2/mono`; Pi in `projB` creates `mem_4b994cda…`; then `rm -rf $S2/mono/projB/.git`. Pi in the same folder: `"memories":[],"missingObjectIds":["mem_4b994cdab3a0af6f71ac7f282ce151ff"]`; its `/eidnara-status` shows under "### Memory Project" `$S2/mono` and `Memories: 0`; `eidnara projects` shows `$S2/mono/projB  directory: here  memories stored: 1  waiting: none`. Pi's own status tells a person which root the session goes by; the listing does not.

Counts: 3 cases, in each 1 memory that the listing shows under `directory: here` and that no session started in that directory reaches (Pi in all three, a host's mapped Bind in the first two); 1 printed sentence followed to the letter with no effect.

**Where it stands.** `crates/daemon/src/projects.rs:50-54`: `directory` is `present` where the stored path resolves to itself and a directory stands there (the comment covers a link on the way, not a `.git` above). `docs/host-wire-protocol.md`, section 7.24, states the same rule for `present` and `absent`. `packages/cli/src/commands/projects.ts:31-32` holds the sentence `GONE`.

**For O2.1.** All three cases are ones in which "a project that exists keeps its identity and its memories" is not met as the documents define a project (the folder now belongs to another root), and the command by which a person would see it says the opposite of what a session meets.

**What I would change.** Smallest, no wire change: the sentence `GONE` gains the README's clause (where a folder above that path holds a `.git`, the empty directory needs an empty `.git` of its own). To close the first case as well, the daemon's look at the directory would ask what a bind asks, whether the root that a session started at `path` would select is `path` itself, and section 7.24 would name a third word beside `present` and `absent` for a path that lies below another root, with the root; that is a change of the wire and its document together.

**Limits.** One run a case. Pi wrote with its explicit tool under a scripted model; no typed rule was captured (the daemon here has no model work). OpenCode was not run. I did not read whether an earlier seat met the sentence in another setting.

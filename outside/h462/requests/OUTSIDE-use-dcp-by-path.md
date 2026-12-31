OUTSIDE use: beside a DCP that the check passes (named by a path, or by its name in a file above the session's directory) Eidnara's fold takes five messages out of the request and its summary never reaches the model (0 of 11 requests, every pass logged "applied":true)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6, `@tarquinen/opencode-dcp` 3.2.2 installed from npm into a directory of my own.

**What I saw, at the commands.** The product names one plugin as a second editor of the history, `@tarquinen/opencode-dcp` ("opencode-dcp plugin is installed — it conflicts with Eidnara's context management"), and finds it by its package name. The same package named in another way is passed by `eidnara doctor`, by `eidnara doctor --force`, and by the plugin at OpenCode's start:

| state | the user's `opencode.jsonc` lists | `eidnara doctor` | plugin at start | `opencode debug config` |
|---|---|---|---|---|
| b01, b02, b03 (controls) | `"@tarquinen/opencode-dcp"`, `...@latest`, `["@tarquinen/opencode-dcp", {}]` | FAIL Conflict: opencode-dcp plugin is installed | disabled due to conflicts | both loaded; behind `--force` Eidnara alone |
| b04 | `"file://<dir>/node_modules/@tarquinen/opencode-dcp"` (the real package, by its path) | PASS No conflicts detected (compaction, DCP, OMO hooks) | no conflicts detected, plugin enabled | both loaded |
| b05 | nothing; a pruning plugin stands as `~/.config/opencode/plugins/dcp.ts` | PASS No conflicts detected | no conflicts detected, plugin enabled | both loaded (`file://<W>/h/.config/opencode/plugins/dcp.ts`) |
| c04 | `"file://<dir>/oh-my-opencode"` (a directory of that name with nothing in it; the matcher returns before it looks at a path) | PASS No conflicts detected | not run | not run |

`~/research/outside/h462/m-run.sh b04` and the like; records `~/research/outside/h462/m/<state>/`. This is by design in the code (`matchesPackageName` in `packages/opencode-plugin/src/shared/conflict-detector.ts`: "The canonical matcher skips URL and path entries because only npm-style entries have canonical package names"), and no document says it: the README and `packages/cli/README.md` speak of "a `@tarquinen/opencode-dcp` plugin entry" and of "DCP" without a word that only the registry's spelling counts. A path is how a person runs a clone, a fork or a pinned copy, and `file://` is the very form in which Eidnara's own entry stands.

**What I saw, at the provider.** One real OpenCode 1.19.6 session over the repository's own runner (mock provider, fixture daemon, `fixture/deterministic` summarizer, `execute_threshold_percentage` 65 as the product's default, a model of 30,000 tokens), eleven typed turns (four of about 2,000 tokens, a rule, one of about 12,000, five short ones). The scripted provider counts a request at a quarter of the bytes of its messages plus 2,000. Two arms that differ in one line of the plugin list: Eidnara alone, and Eidnara followed by DCP 3.2.2 by its path (state b04).

```
cd packages/e2e-tests && H462_DCP=<dir>/node_modules/@tarquinen/opencode-dcp H462_LARGE=12000 H462_OUT=<out> TMPDIR=<scratch> bun outside-h462/two-editors.ts control dcp-path
```

| | Eidnara alone (`control`) | Eidnara and DCP by path (`dcp-path`) |
|---|---|---|
| plugin's log at start | no conflicts detected, plugin enabled | no conflicts detected, plugin enabled |
| main requests at the provider | 11 | 11 |
| requests that offer Eidnara's four tools and DCP's `compress` together | 0 | 11 |
| requests whose messages carry DCP's `<dcp-message-id>` tags beside Eidnara's `§n§` | 0 | 11 |
| requests that hold a `<session-history>` part at all | 11 | 0 |
| requests that hold the fold's summary (`## 1-5 ·`) | 6 of the 6 from the fold on | 0 of 6 |
| requests from the fold on whose first message is an assistant's | 0 of 6 | 6 of 6 |
| `fact pass` lines of the plugin's log with `"applied":true` | 11 of 11 | 11 of 11 |

The request of the sixth turn, as the provider received it, first messages (`dcp-path-b/control.json` and `dcp-path.json`, field `shape`):

```
control   user:      <session-history> ## 1-5 · messages 1 to 5 ... </session-history>
          assistant: §6§ ok
          user:      §7§ turn-4: ...
dcp-path  assistant: §6§ ok  <dcp-message-id>m0006</dcp-message-id>
          user:      §7§ turn-4: ...  
```

In both arms the daemon's pass was `HARD/coverage_fold`, messages 1 to 5 left the request, and the plugin logged `"applied":true`. In the control the summary stands where they stood. Beside DCP it does not: the model got neither the five messages nor the summary that the daemon holds as sent, in this and in each of the five requests behind it, and the request opens with an assistant's message, which a provider that wants a user's message first refuses (the scripted provider checks nothing). Two runs of the DCP arm gave the same counts (`r/dcp-path/`, `r/dcp-path-b/`).

Two further arms, two runs each with the same counts at the provider (`r/dcp-more/`, `r/dcp-more-b/`, `bun outside-h462/two-editors.ts above-dcp dcp-first`):

- `above-dcp` is state b14 of the matrix as a session: Eidnara in the user's own file, `<project>/.opencode/opencode.json` holding `{"plugin": ["@tarquinen/opencode-dcp@latest"]}` as OpenCode's own `opencode plugin` writes it from a subdirectory, the session started in `<project>/packages/app`. OpenCode fetched DCP from the registry by itself. The plugin's log: "no conflicts detected, plugin enabled". At the provider: 11 main requests, 11 with both editors' tools, 0 with a `<session-history>` part, 0 with the fold, 6 of 6 from the fold on opening with an assistant's message; 10 of 10 pass lines `"applied":true`. So the loss does not need the path spelling: the registry's name in a layer that the check does not read gives the same requests.
- `dcp-first` lists DCP ahead of Eidnara. There the block stays: 11 of 11 requests hold the `<session-history>` part and 6 of 6 hold the fold, with DCP's tags and tool beside them. So the loss goes with the order in which OpenCode runs the two plugins, and the order that loses is the one a person gets who installs Eidnara first: the user's file ahead of the project's, an added entry behind the one that stood.

**For the statement.** This is a case in which the first half of O5.3 is not met, and the operator has no word of it: an edit was applied in half (the removal reached the model, the replacement did not), the daemon's history advanced over it eleven times, and the one record that carries the word says `applied true` each time. Seat h416 saw the block go under a plugin of its own making; here it is the released plugin that the product itself names as the conflict, brought in by a spelling its check skips.

**Where it stands.** `conflict-detector.ts`: `matchesPackageName` (path and URL entries return `false`), `DCP_PACKAGE_NAMES`, `collectPluginEntries` (no look at OpenCode's `plugins/` directories). The plugin's `applied` is its own return of the transform, set before the plugins behind it run.

**What I would change.** (1) Resolve a path entry to its `package.json` and compare the `name` there with `DCP_PACKAGE_NAMES` and the oh-my-opencode names; that is one read of a file the entry points at, and it closes b04 and c04. (2) Say in `packages/cli/README.md` what the check cannot see: a copy under another name, a file in `plugins/`. (3) For those, the only check that holds is the one at the provider's side of the hooks: let the plugin compare, in the hook that runs last for a request (`chat.params` or the like), whether its history part is still in the messages, and log `applied false` and tell the person when it is not. That is the confirmation the statement asks for, and seat h406's prototype for Pi has the same shape.

**Limits.** One shape of session, a scripted provider and summarizer, a small window, two runs of the DCP arm and three of the control across the seat. What DCP 3.2.2 does to the part was read from its bundle and from a probe of what it is handed (below), not from a run of DCP with its own log on. b05's file is a stand-in of mine, not DCP.

**A failing test and a prototype on the branch** (`eid-outside/eid-1/outside-h462-ergonomics`, commit `778a688fde`, on top of the one for the layers above). One case added to `conflict-detector.test.ts`, "finds a copy of DCP that is named by its path" (a directory whose `package.json` names `@tarquinen/opencode-dcp`, listed as a `file:` URL, as a plain path, and by a file inside it): with the matcher as it stood it fails, "Expected: true / Received: false" (120 pass, 1 fail; `outside/h462/proto/conflict-detector.test.before-the-second-commit.log`). The change is in `matchesPackageName`: for a `file:` URL or an absolute path it reads the `name` of the `package.json` the path leads to. With it the case passes, a package of another name at a path called `opencode-dcp` is passed as before (the tip's own case of that kind stays green), and since the repair goes by the same matcher it now takes the entry out: state b04 reads "FAIL Conflict: opencode-dcp plugin is installed", the plugin is off at OpenCode's start, `doctor --force` says "Fixed: Removed opencode-dcp plugin" and the next doctor passes (`m/b04-proto2/`). At the provider the arm `dcp-path` has the plugin say "disabled due to conflicts: opencode-dcp plugin is installed" and 0 of 12 requests offer Eidnara's tools or open with an assistant's message (`r/proto2-dcp-path/`); the arm `above-dcp` reads the same under the first commit (`r/proto-dcp/`). Checks with both commits: the plugin's suite 7,827 pass, 2 skip, 0 fail in 238 files; the CLI's 1,082 pass, 3 skip, 0 fail in 49 files; typecheck and lint of the plugin, typecheck of the CLI, the comment check. Left unseen on purpose: a relative path (the matcher is not given the file that lists it) and a file in `plugins/`.

**The mechanism, read late in the seat.** DCP's hook opens with a shape check on every message it is handed (`dist/index.js` of 3.2.2, `isMessageWithInfo` and `filterMessagesInPlace`): a message passes with `info.id` a string, `info.sessionID` a string, the role `user` or `assistant`, `info.time.created` a number, and `parts` an array; every other message is taken out of the array, with the warning "Skipping messages with unexpected shape during chat transform" in DCP's own log. Eidnara's two injected messages do not pass it. A plugin of mine behind Eidnara's that changes nothing and writes down what it is handed (arm `probe-info`, `r/probe-info/probe-info.jsonl`, and again in `r/dcp-shim-b/`) saw them in 11 of 11 requests of each run with an `info` of two fields:

```
{"info": {"role": "user", "sessionID": "ses_..."}, "parts": ["text:<session-history> ## 1-5 · messages 1 to ..."]}
{"info": {"role": "user", "sessionID": "ses_..."}, "parts": ["text:(no new content since last materializati..."]}
```

no `id` and no `time`, and in each request these two are the only messages that fail DCP's rule. The daemon builds them so: `crates/daemon/src/codec/opencode.rs`, `synthetic_message_info` and the synthetic arm of `encode_new_message`, give a synthetic user message `role` with `sessionID`, or `role` with `id` where no session is named, never both and never a time. So the loss is not a quarrel between two editors over one text: Eidnara hands the next plugin a message that lacks what every stored message of OpenCode carries, and a plugin that checks what it is handed drops it. That reaches past DCP, to any plugin behind Eidnara's that validates messages, and it gives a second remedy beside the check: let the synthetic messages carry an `id` and a `time.created` of their own. `assertNativeBoundary` in `packages/opencode-plugin/src/hooks/context/opencode-transform-adapter.ts` asks for the role, the session and synthetic parts and would pass such a message; what else in the plugin or the daemon rests on the missing `id` I did not read, and I built no prototype of it.

**The cause confirmed by a run, and what a check of names cannot close** (`bun outside-h462/two-editors.ts dcp-renamed dcp-shim`, records `r/dcp-shim/` and `r/dcp-shim-b/`, two runs each with the same counts at the provider, on the prototype's build). `dcp-renamed` lists behind Eidnara a copy of DCP 3.2.2 whose `package.json` carries another name: no check of names can know it, the prototype's plugin says "no conflicts detected, plugin enabled", and the provider gets what it got in `dcp-path`: the `<session-history>` part in 0 of 11 requests, the fold in 0, an assistant's message first in 6 of 6. `dcp-shim` is the same list with a plugin of twelve lines between the two that gives a message an `id` and a `time.created` where it has none, and nothing else: the `<session-history>` part stands in 11 of 11 requests and the fold in 6 of 6, with DCP's tool and tags beside them, and no request opens with an assistant's message. So the two missing fields are the whole cause in this session, and the remedy that holds against a plugin of any name is on Eidnara's side of the hand-over.

**Beside the record.** D88 of `docs/DECISIONS.md` settles the other direction: what Eidnara does with the parts that another plugin puts into the first prompt, with "to put Eidnara first in the user's list of plugins" rejected because "the list is the user's". It has no word on what the plugin behind Eidnara is handed, and its known limits speak of a part without an id as something another plugin might write; here the messages without an id are Eidnara's own.

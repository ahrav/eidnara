### E003 D #1753 6d0acb7d48 | What to look at before the first session
  was: No summaries, also with the right release: the daemon takes only the program that npm installs.
  now: (nothing)
  0.19 docs/portable-contract.md | What a build of release 1 serves: A Bind sent right after another gateway's close is bound where the daemon releases the closed connection in time for an attempt that starts inside the window and no other client takes it first, as in that measurement; where the release comes later, the Bind answers `daemon_busy`.
  0.16 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The lookup reads the memory's own mark as the store holds it, whoever had the right to set it.

### E004 D #1753 6d0acb7d48 | What to look at before the first session
  was: Run `npm install -g opencode-ai@1.19.6`, put that one first on `PATH`, close every harness, and run `eidnara daemon stop`.
  now: (nothing)
  0.24 docs/host-wire-protocol.md | 7.24 `host.projects`: Each object carries `digest`, the 64 hexadecimal digits by which the Kernel's scope names the project; `path`, the project root's path where the store holds a session root of that digest, and no such member otherwise; `directory`, beside a `path` alone, `present` where `path` resolves to itself and a directory stands there, and 
  0.23 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A run's place is freed when the run ends, which says the daemon waits on the run no longer: the host may still hold an execution of the call.

### E005 C- #1753 6d0acb7d48 | What to look at before the first session
  was: This release of Eidnara takes 1.19.6 and no other, so do not update it.
  now: It takes none with `credential_process`.
  0.19 docs/portable-contract.md | Find's answer: Release 1 defines `stale` and no build of it reaches it.
  0.19 docs/portable-contract.md | Evolution: A version is fixed from the release of this contract that first publishes it; until then a build of the default branch or a release of the product may change its words, and release 1 fixed version 1.

### E006 D #1753 6d0acb7d48 | What to look at before the first session
  was: **Your harness has another release.**
  now: (nothing)
  0.38 docs/host-wire-protocol.md | 4.2 File and link safety: The handler is dropped before lock release.
  0.29 docs/portable-contract.md | End: The provider releases what the ended source held behind the answer, and the next line can wait for that release.

### E007 D #1753 6d0acb7d48 | What to look at before the first session
  was: No summaries but with OpenCode 1.19.6, and with Pi 1.10.0 or 1.11.0 on Node.js 24.24.0.
  now: (nothing)
  0.14 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Reasoning, tool output, and synthetic summaries are excluded, except the typed answers of OpenCode's `question` tool and the comment of an OpenCode line-comment part.
  0.10 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: | `candidates_truncated`, `summaries_loaded`, `summaries_cut_bytes`, `summaries_unscorable` | unsigned integer | candidate decisions dropped at the set bound, decision summaries loaded, summary bytes cut by the load budget, and summaries the analyzer refused or left without a term

### E008 D #1753 6d0acb7d48 | What to look at before the first session
  was: `eidnara doctor --harness opencode` fails on another release; for Pi it asks for 1.8.0 or later alone.
  now: (nothing)
  0.19 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The pinned build of the portable contract's release 1 follows `memory.enabled` alone.
  0.19 docs/portable-contract.md | Read-only: A request id is correlation alone.

### E009 D #1753 6d0acb7d48 | What to look at before the first session
  was: An update can take you past these.
  now: (nothing)
  0.33 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The bounds of that lookup are these.
  0.18 docs/portable-contract.md | The caller's action for each word: For a `write` of `memory`: this send changed nothing; read the current pair it names, decide again, and use a new `write_id` if you make a new write.

### E010 D #1753 6d0acb7d48 | What to look at before the first session
  was: **Your umask is 002.**
  now: (nothing)
  0.24 docs/portable-contract.md | What the default branch's build serves: A umask of 002 leaves an otherwise requested group write bit set.
  0.00 docs/portable-contract.md | Portable contract: This document states version 1 of the portable contract: Bind, Find and Read over the memory this repository's daemon keeps, and Find over the records that a host sends with it.

### E011 D #1753 6d0acb7d48 | What to look at before the first session
  was: The daemon does not start, and the notice's advice to install again does not help.
  now: (nothing)
  0.22 docs/host-wire-protocol.md | 13.7 Source binding: The copy of an install in which one file is not the pinned one, or cannot be read, fails.
  0.22 docs/host-wire-protocol.md | 13.7 Source binding: A harness descriptor whose `source_roots` is empty names the digest alone, for an install that does not hold the pinned files.

### E012 D #1753 6d0acb7d48 | What to look at before the first session
  was: Run `chmod -R g-w node_modules/@eidnara/host-linux-x64-gnu` in the install directory, or `umask 022` ahead of `npm install`.
  now: (nothing)
  0.19 docs/host-wire-protocol.md | 13.7 Source binding: The copy of an install in which one file is not the pinned one, or cannot be read, fails.
  0.18 docs/host-wire-protocol.md | 8.2 Route allocation and bind: on acceptance, install route then return tagged `route.open` response;

### E013 D #1753 6d0acb7d48 | What to look at before the first session
  was: If the group may write `~/.local` or `~/.local/share`, take that away as well, with `chmod g-w`.
  now: (nothing)
  0.22 docs/host-wire-protocol.md | 4.2 File and link safety: The group's write bit also passes on an ancestor whose group's id is the process's primary group and equals the id of the user, who is neither root nor the overflow id 65534.
  0.20 docs/portable-contract.md | What the default branch's build serves: The group's write bit alone is no reason to refuse a directory on the way to the data root, or the root itself, where its group is the user's private one.

### E015 C- #1753 6d0acb7d48 | Install
  was: For OpenCode, install the pinned release with npm (`npm install -g opencode-ai@1.19.6`): the daemon runs model calls with that package's `bin/opencode.exe`, whose SHA-256 the harness closure pins.
  now: The daemon makes its OpenCode model calls with a copy of it, whose SHA-256 the harness closure pins.
  0.22 docs/host-wire-protocol.md | 13.7 Source binding: A harness descriptor whose `source_roots` is empty names the digest alone, for an install that does not hold the pinned files.
  0.22 docs/host-wire-protocol.md | 13.7 Source binding: The copy of an install in which one file is not the pinned one, or cannot be read, fails.

### E019 D #1756 0382cd6eba | What to look at before the first session
  was: **You keep many terminals open.**
  now: (nothing)
  0.30 docs/portable-contract.md | Evolution: Requests are closed and answers are open.
  0.25 docs/portable-contract.md | Deployment: The daemon keeps two stores: it opens the one that Find and Read are served from only once the other is open.

### E020 D #1756 0382cd6eba | What to look at before the first session
  was: The daemon has five connections.
  now: (nothing)
  0.34 docs/host-wire-protocol.md | 8.1 Startup and readiness: `Hello` and `HelloAck` remain role-invalid on consumer connections.
  0.32 docs/host-wire-protocol.md | 5.1 Admission and framing: The host MUST bound unauthenticated handshake slots separately from authenticated connections.

### E021 D #1756 0382cd6eba | What to look at before the first session
  was: Each OpenCode or Pi process holds one, and a summary needs one.
  now: (nothing)
  0.30 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A failed extraction whose model OpenCode does not list is no part of that count: OpenCode names the model to its user at the first, once in a process for each such model, or at a later one where that was not shown.
  0.30 docs/portable-contract.md | Bind's answer: A gateway process holds one binding.

### E022 D #1756 0382cd6eba | What to look at before the first session
  was: With five processes open no session gets a new summary, and a sixth process runs without Eidnara, under a notice that names another cause (`authentication_failed`).
  now: (nothing)
  0.21 docs/host-wire-protocol.md | 7.10.3 The `transform` request: The daemon processes and serves it as any other, with these differences.
  0.18 docs/host-wire-protocol.md | 7.10.5 The response and recipe coordinates: The same diagnostics have the member `keeps_failing`, `true` where eight runs of the session in a row, or more, ended without a summary, whatever the cause was.

### E023 D #1756 0382cd6eba | What to look at before the first session
  was: Keep four open at most; several sessions in one OpenCode count as one.
  now: (nothing)
  0.24 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Several results carried in that request make one transient answer; where a harness records several model steps in one message, the rule follows the step that answers the result.
  0.21 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A project's `false`, in its own file or in the one at its checkout's root, is asked for ahead of each session review and ahead of each memory that is reviewed by itself, for open sessions as for new ones; a session review that is under way then still sends the rest of its requests, at most four in all, and writes what they find.

### E028 D #1785 8e7ec3f966 | What to look at before the first session
  was: **You open several projects in one OpenCode.**
  now: (nothing)
  0.23 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Several results carried in that request make one transient answer; where a harness records several model steps in one message, the rule follows the step that answers the result.
  0.18 docs/portable-contract.md | The caller's action for each word: For a `write` of `memory`: this send changed nothing; read the current pair it names, decide again, and use a new `write_id` if you make a new write.

### E029 D #1785 8e7ec3f966 | What to look at before the first session
  was: They share one table of context limits.
  now: (nothing)
  0.24 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A credential that a cut runs through leaves its placeholder in the part on each side of the cut and none of its bytes in either, with two limits.
  0.23 docs/portable-contract.md | Find's request: A body that holds one, or any other field the table does not list, is refused with `malformed_request`.

### E030 D #1785 8e7ec3f966 | What to look at before the first session
  was: If a project's own `opencode.json` sets a model or its limits, a session can be folded too late.
  now: (nothing)
  0.18 docs/portable-contract.md | Keys and revisions: An erase of this record alone leaves the text of the records directly merged or folded into it, and of the record it was directly merged or folded into.
  0.16 docs/host-wire-protocol.md | 2. Profile, actors, and trust boundary: M --> S[Project and session state]

### E031 D #1785 8e7ec3f966 | What to look at before the first session
  was: Put these into the global `opencode.json`, or open that project in an OpenCode of its own.
  now: (nothing)
  0.25 docs/host-wire-protocol.md | 7.10.1 Per-session admission and `session_busy`: Once a transform pass has passed the check of Section 7.2, the daemon admits it through its global admission; a pass the global bound refuses answers the `queue_full` error of Section 7.4, unchanged.
  0.23 docs/host-wire-protocol.md | 8.2 Route allocation and bind: H->>H: allocate global channel + next epoch

### E034 C- #1788 ab39af4d8b | What it does
  was: They can also carry what Eidnara's commands answered in it: after `/eidnara-memory-mark list` that is how each listed memory starts, even where the exported page does not show it.
  now: They can also carry what Eidnara's commands answered in it.
  0.21 docs/host-wire-protocol.md | 7.18 `kernel.read` with `block_room`: Both plugins send it for `/eidnara-memory-mark list` and for nothing else.
  0.18 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Beside it the answer can carry `rejected_repeat_starts`, an object that gives, for an id of that array, a string: how a sentence that was kept out as its repeat starts, at most 80 characters of that sentence as the Kernel stored it after redaction.

### E039 C- #1788 ab39af4d8b | Model calls Eidnara adds
  was: | History summarization | when a session's history is folded | `history_summarizer.module_model`
  now: | History summarization | when a session's history is folded | the same
  0.21 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A judgment reads the Kernel's history ahead of its other reads, and its commit requires that history under the Kernel's writer: a restore that installs another history between the reads and the commit leaves the judgment's fact unwritten and its call unlearned, and the daemon gives up its memo of judged calls.
  0.20 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A task judges under one history, the one its pass filtered the window under or the first one it reads, and ends when the Kernel holds another, so the session's next pass judges the window's results, in window order, against the history the Kernel holds.

### E040 D #1788 ab39af4d8b | Model calls Eidnara adds
  was: Both run after the agent's reply.
  now: (nothing)
  0.33 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: It asks for the consent once more before it records the judgements of a reply.
  0.30 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Only the offered ordinal strings name targets in a compact reply.

### E042 C- #1765 bf8b055e7c | The contract release's pinned build
  was: It waits for no reader, so read the log while the gateway runs: a line that finds 1,024 waiting is dropped and counted in a `log_lines_dropped` line, and what still waits 100 ms behind the end is lost.
  now: It waits for no reader while it serves, so read the log while the gateway runs: a line that finds 1,024 waiting is dropped and counted in a `log_lines_dropped` line.
  0.23 docs/portable-contract.md | Client rules: It reads the gateway's output a line at a time and keeps at most the line bound of one line: it discards an answer line over the bound up to its line feed, and a line that is not UTF-8 or that it cannot decode, and every pending request runs on.
  0.22 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A checkpoint, at the end of a turn or at a compaction, waits for the name as long, and then for the offers of its session that still run; no offer waits for a checkpoint.

### E045 D #1792 26625c1da1 | What to look at before the first session
  was: In the cases below this release does less than the rest of this page says, or nothing.
  now: (nothing)
  0.24 docs/portable-contract.md | Timing: The section on what a build of release 1 serves names the cases in which a key of another workspace may take longer than a key never written, or in which every request does the work that grows with the scopes.
  0.21 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A client writes no start to a log, also where it writes the rest of the answer to one (below).

### E046 D #1792 26625c1da1 | What to look at before the first session
  was: "No summaries" means that history is not folded and new statements are not sorted; stored memory and the tools still work.
  now: (nothing)
  0.19 docs/portable-contract.md | What the default branch's build serves: A session finds it by a search of the explicit memory tools, with its label.
  0.18 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The `<session-history>` of m0 holds the summaries that the history budget leaves room for.

### E047 D #1792 26625c1da1 | What to look at before the first session
  was: No notice comes then.
  now: (nothing)
  0.37 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The next source begins a count anew then.
  0.29 docs/host-wire-protocol.md | 7.10.4 Outcomes and errors: The messages stay in the window, and a later segment covers them with the content that they have then.

### E048 D #1792 26625c1da1 | What to look at before the first session
  was: Once a summary was tried and failed, `/eidnara-status` names the failure.
  now: (nothing)
  0.42 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: `/eidnara-status` of both names the count.
  0.28 docs/host-wire-protocol.md | 7.7 Mandatory payload-pool setup: Failed --> [*]

### E049 D #1792 26625c1da1 | What to look at before the first session
  was: **You use OpenCode and Pi.**
  now: (nothing)
  0.32 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The plugin keeps the time under the key `eidnara-typed-at` of the text part's `metadata` in OpenCode, and as `at` of the entry's `eidnara-typed` record in Pi.
  0.30 docs/portable-contract.md | The caller's action for each word: For a `write` of `memory`: this send changed nothing; read the current pair it names, decide again, and use a new `write_id` if you make a new write.

### E051 D #1792 26625c1da1 | What to look at before the first session
  was: Open the one with your long sessions first.
  now: (nothing)
  0.22 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The command line passes the redactor first.
  0.20 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: A part of a long message counts as one.

### E052 D #1792 26625c1da1 | What to look at before the first session
  was: To change over, close both, run `eidnara daemon stop`, and open the other one.
  now: (nothing)
  0.25 docs/host-wire-protocol.md | 14. Conformance scenario matrix: | AE8 | Close races route open | Close wins; late route not cached; best-effort Goodbye or connection close
  0.24 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Among the statements of one message, the holding rule passes over changes in both directions before the join: a change holds no read statement, and no longer statement or change holds a change, so a read statement inside a change's words joins by the rules above and a change's link is judged on its own words.

### E063 C- #1805 763569c599 | What it does
  was: Where eight tries that begin at the same message bring no usable summary, a note takes the place of the first messages there and says which ones were not summarized.
  now: Then a note takes the place of the first ones and says which were not summarized.
  0.16 docs/portable-contract.md | Deployment: It tries the second store only after the first has opened.
  0.16 docs/host-wire-protocol.md | 7.23 `kernel.project.export`: The `rationale` of a captured fact names the session and the message that it was taken from, and can hold the words that were typed there, the model that read them, another session and message of the project, the object ids of other memories, also of ones that are left out, and evidence ids and commit sequences of this store.

### E064 D #1812 1c2dcd76f2 | What it does
  was: No notice says so.
  now: (nothing)
  0.36 docs/host-wire-protocol.md | 7.4 Operation classification: It does not itself close a route or connection unless the error table below says so.
  0.30 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: If the observation or the head's caution cannot be checked, the line is `Contested by <fact id>` and a note says so.

### E065 C- #1833 2963442015 | What to look at before the first session
  was: Check these two conditions before you join it from another session:
  now: Check this condition before you join it from another session:
  0.28 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: It adds one for each reference memory offered to the message's request that meets each of these conditions:
  0.25 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The conditions of all three stand with the contest rule (below).

### E066 D #1833 2963442015 | What to look at before the first session
  was: **Your terminals have different keys.**
  now: (nothing)
  0.19 docs/portable-contract.md | Records the host owns: The contract defines one such source, `host_records`, one fixed name for every host: a host that keeps several kinds of records tells them apart in its keys.
  0.19 docs/host-wire-protocol.md | 8.3 Request identity and allocation: First terminal wins; duplicate or late terminals are dropped.

### E067 D #1833 2963442015 | What to look at before the first session
  was: Eidnara is off in a session whose `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, `OPENAI_API_KEY` or AWS profile is not the daemon's; one key more or one fewer counts too.
  now: (nothing)
  0.21 docs/portable-contract.md | What the default branch's build serves: Memory turned off turns capture off too.
  0.20 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: `aws_login`: the daemon's AWS profile needs a new login.

### E068 D #1833 2963442015 | What to look at before the first session
  was: Setup turns OpenCode's own compaction off, so a long OpenCode session without summaries can fill the model's window.
  now: (nothing)
  0.29 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A failed extraction whose model OpenCode does not list is no part of that count: OpenCode names the model to its user at the first, once in a process for each such model, or at a later one where that was not shown.
  0.26 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The OpenCode plugin takes the response as it is where the harness's own messages are too long for the model.

### E069 D #1833 2963442015 | What to look at before the first session
  was: Set the same keys for every terminal, in your shell's profile.
  now: (nothing)
  0.16 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: In Pi 1.8 and 1.10, the Pi plugin's floor and the release CI tests it on, the built-in shell tool marks a command whose process ends with a nonzero status, one it aborted, one it timed out, and one whose shell reports no exit code.
  0.14 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The harness reports one status for the whole command line, which for a pipeline or a list is the status the shell returns for it, by default the last command's.

### E070 D #1833 2963442015 | What to look at before the first session
  was: In place of AWS keys that expire set `AWS_PROFILE` to an SSO or a role profile, which the daemon renews, and leave `AWS_REGION` set.
  now: (nothing)
  0.34 docs/host-wire-protocol.md | 13.7 Source binding: A nonempty process-owned `AWS_PROFILE` selects profile mode and requires `AWS_REGION`; an absent or empty `AWS_PROFILE` selects the nonrefreshable environment mode, as in the AWS SDK.
  0.19 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: `aws_login`: the daemon's AWS profile needs a new login.

### E072 D #1833 2963442015 | Install
  was: A session with other API keys or another AWS profile is refused with `harness_unavailable`.
  now: (nothing)
  0.31 docs/host-wire-protocol.md | 13.7 Source binding: The result of such a join carries the check `artifact.harness_copy` with the status `warn` where the session can do something about it: `harness_copy_unwritable` where the store could not take the copy or the file that names it, `harness_credentials_differ` where the join does not show the API keys or the AWS profile of the sele
  0.30 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: `aws_credentials`: the AWS profile gave no credential for another reason.

### E087 C- #1825 02593dbeed | The contract release's pinned build
  was: A provider of your own implements `Provider`, and a client of yours runs through `ThroughClient` or `ThroughProgram`.
  now: A provider of your own implements `Provider`.
  0.10 docs/portable-contract.md | Client rules: A client keeps these rules whatever the provider does:
  0.10 docs/host-wire-protocol.md | 13.1 Startup, route, call, close: Client sends channel-0 `route.open` correlation 2 through the ring.

### E095 D #1895 e03533216e | What the measurements say
  was: In a small sample of real messages most pastes had no fence.
  now: (nothing)
  0.20 docs/host-wire-protocol.md | 4.3 Lifecycle record and native state probe: The runtime-directory instance lock remains as the descriptor-relative publication/cleanup fence.
  0.18 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: A block that is `unavailable` because the store's sample failed or went stale carries `true` where the open store's latch is proven, by a read of the store at the failed sample or by the stale sample's own value, and no member otherwise; a block of a store that is opening, closed or failed to open carries none.

### E099 D #1935 f487efc903 | Configuration
  was: A link whose target is missing, there or in a project, counts as no file: what it said does not hold, and memory is on unless another file turns it off.
  now: (nothing)
  0.41 docs/portable-contract.md | Bind's request: Where the user's file or the project's own is a symbolic link whose target is absent, that file counts as absent.
  0.35 docs/host-wire-protocol.md | 13.7 Source binding: Those of the reviewer's models are among them wherever the user's own file has the review on, also where a project's file turns it off.

### E101 C- #1869 09db2e7af0 | The contract release's pinned build
  was: Where you may not open such a directory, or something else about it cannot be read, a fresh install can answer the state `wedged`: check the directories above the root against the rule first.
  now: Where you may not open the root or a directory above it, a build of this checkout's source gives that same answer and names on standard error the directory that did not open; it changes the mode of none of them and writes nothing below that one.
  0.29 docs/portable-contract.md | Deployment: In a build of release 1, each directory is opened before its owner and mode are read, so where the running user may not open the root or a directory on the way to it, the same commands may answer the state `wedged`, the reason `internal_error` and the remediation `report_bug` instead of `data_dir_insecure`, naming the path and t
  0.22 docs/host-wire-protocol.md | 4.3 Lifecycle record and native state probe: A probe judges directories as a start does: it takes a coordination directory of the caller's own that others can read and nobody else can write, which a start tightens, and where no daemon runs it answers `wedged` also for `eidnara`, `eidnara/lifecycle` or `eidnara/run` that a start refuses.

### E102 C- #1869 09db2e7af0 | The contract release's pinned build
  was: A `start` that names no payload, under a data root that holds none, answers the remediation `install_native_payload`: give it the first block's `--payload-dir` with its digest.
  now: A `start` that names no payload answers the remediation `install_native_payload` under a data root that holds no payload.
  0.38 docs/portable-contract.md | What the default branch's build serves: Where they name no payload and, for `start`, no daemon runs, under a data root whose current payload is whole and was staged by a build whose `release/host-release.json` or locked inputs are not the launcher's own, they answer the reason `native_payload_missing` and the remediation `install_native_payload`, and name that cause o
  0.35 docs/portable-contract.md | What the default branch's build serves: The pinned build answers `native_payload_invalid` and `reinstall_eidnara` there, and names a cause only for a `--payload-dir` without its digest.

### E103 C- #1869 09db2e7af0 | The contract release's pinned build
  was: If it then answers `shutdown_timeout` with the state `stopping`, the stop is asked for and not confirmed: run `host status` until it reads `stopped`, and take a daemon that stays `stopping` or reads `wedged` for one that makes no progress.
  now: If it then answers `shutdown_timeout` with the state `stopping`, the stop is asked for and not confirmed: run `host status` until it reads `stopped`, and take a daemon that stays `stopping` for one that makes no progress.
  0.32 docs/host-wire-protocol.md | 4.3 Lifecycle record and native state probe: | held | held | fresh `stopping` record, with or without a predecessor's leftover publication | `stopping`
  0.23 docs/host-wire-protocol.md | 4.3 Lifecycle record and native state probe: A missing publication is `wedged` only under a `running` record (the row above); `starting` and `stopping` require no publication at all.

### E104 C- #1945 cb695dbdf8 | Install
  was: Until one is configured, captured turns wait in the queue, where a later turn can drop one that waited over seven days; the status names `eidnara setup`.
  now: Until one is configured, captured turns wait in the queue, where a later turn can drop one that waited over seven days.
  0.32 docs/portable-contract.md | What the default branch's build serves: A part that has waited more than seven days for extraction can expire unread.
  0.23 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Where the store refuses, or where a drop waits up to five seconds for the capture gate and does not take it, the answer is `store_failed`; a drop whose wait ends this way changes no queue row.

### E107 C- #1915 f1adad0bb1 | Removing what Eidnara stored
  was: Where `XDG_DATA_HOME` is set, the first two are in that directory and not in `~/.local/share`; where `TMPDIR` is set, the third are there and not in `/tmp`.
  now: Where `XDG_DATA_HOME` is set, the first three are in that directory and not in `~/.local/share`; where `TMPDIR` is set, the fourth are there and not in `/tmp`.
  0.20 docs/portable-contract.md | Bind's request: The home directory is the one `HOME` names where it is set and not empty, and else the one the user's account entry names, as the integrations find it; where that names no directory that resolves, no directory is refused as the home directory.
  0.18 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Each of the two is absent where there is none.

### E110 C- #1913 6ff8864a91 | Install
  was: The daemon reads `memory.enabled` when a gateway binds, from the user configuration of the environment the daemon was started with and from the project's own, so a gateway bound before the key was set to `false` serves the project's memory until it ends: when its host closes its input or, once the daemon is stopped, at its next 
  now: One bound before that serves it until it ends: when its host closes its input or, once the daemon is stopped, at its next Find or Read that calls the daemon.
  0.37 docs/portable-contract.md | Bind's request: Where the configuration that the daemon reads for that project, the user's or the project's own, sets `memory.enabled` to `false` when the binding is made, the binding reaches none of the project's memory: Bind binds the project as any other, a Find of `memory` reports `complete` with no result and a Read answers `missing`, the 
  0.37 docs/portable-contract.md | The caller's action for each word: Where one runs and the host command's `status`, run from the gateway's build, answers the reason `incompatible_daemon`, the daemon is of another build than the gateway: bind again only once that daemon is stopped and a daemon of the gateway's build is started, or bind through a gateway of the daemon's build.

### E116 C- #1966 f2270200c9 | Install
  was: To update Eidnara, Pi or OpenCode, with either harness: let the running turn end, close every OpenCode and Pi, also an OpenCode server that `opencode attach` clients use, and run `eidnara daemon stop` with the `HOME` and `XDG_DATA_HOME` that the harness has.
  now: To update Eidnara, Pi or OpenCode, with either harness: let the running turn end and close every OpenCode and Pi, also an OpenCode server that `opencode attach` clients use.
  0.20 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The OpenCode plugin takes the response as it is where the harness's own messages are too long for the model.
  0.19 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A failed extraction whose model OpenCode does not list is no part of that count: OpenCode names the model to its user at the first, once in a process for each such model, or at a later one where that was not shown.

### E118 C- #1966 f2270200c9 | Install
  was: `eidnara daemon restart` does not do it: the daemon goes on with the harness release it was started with, and where the new build does not know that release, the command answers `harness_unavailable` and the old daemon runs on.
  now: Where the new build does not know the kept release, the command answers `harness_unavailable` and the old daemon runs on; run `eidnara daemon stop` then, and open the harness.
  0.26 docs/portable-contract.md | Evolution: A version 1 binding on such a build answers release 1's fixtures as release 1 does, reports each alias `denied`, and answers a `reach` or an `end` `denied`, where a build that serves version 1 alone refuses the line with `malformed_request` and the request id the line yields.
  0.26 docs/portable-contract.md | Records the host owns: No build of release 1 lists that capability, so release 1 refuses every Find that carries the member, an empty list among them.

### E119 C- #1966 f2270200c9 | Install
  was: Behind an upgrade of Pi alone the daemon goes on with the release that it holds, also through `eidnara daemon restart`, until it is stopped and a Pi session starts it.
  now: Behind an upgrade of Pi alone the daemon goes on with the release that it holds, until it is stopped and a Pi session starts it.
  0.18 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Until then the daemon holds it in memory alone, under a bound in count and in bytes.
  0.18 docs/portable-contract.md | What a build of release 1 serves: Another client that is owed more answers than its own connection holds, and that stops reading them, as a stopped process does, or reads them slowly, holds that budget, and an answer to a gateway can wait behind it.

### E123 C- #1966 f2270200c9 | The contract release's pinned build
  was: `host` works from any directory of the shell that ran the block; a new shell sets `contract` to the directory's path and defines `host` again, and for a `host start` it sets `digest` again in that directory, as the block does.
  now: `host` works from any directory of the shell that ran the block; a new shell sets `contract` to the directory's path and defines `host` again.
  0.25 docs/portable-contract.md | Bind's request: A mapped Bind is also refused with `directory_unresolved` where the directory's real path is the real path of the home directory of the user the gateway runs as, or where the project root found from it is that home directory: a directory under the home directory with no `.git` nearer than one in the home directory itself.
  0.24 docs/portable-contract.md | The caller's action for each word: | `directory_unresolved` | Bind, `reach` | Fix the directory: bind one that resolves to a directory whose real path is UTF-8 and is not the home directory's real path, and whose project root is not the home directory; where the directory did not stand still while Bind resolved it, bind again once it stands still; or bind without

### E127 C- #1966 f2270200c9 | The contract release's pinned build
  was: Where it then answers the same reason, the restart has not helped: the daemon's log, `$contract/data/.eidnara-coordination/eidnara.log`, has the cause and the store's file in its `store open failed` line, unless the daemon lost that line, and for a foreign or damaged store the way on.
  now: Where it then answers the same reason, the restart has not helped.
  0.27 docs/portable-contract.md | Deployment: Where the first of them to be opened did not open, an operator sees it, once the daemon no longer tries, as the failing check `readiness.storage` of the host's `status` command, whose reason is `storage_unavailable`, and as a line of the daemon's log that holds the words `store open failed`; where that store is of another baseli
  0.21 docs/portable-contract.md | Client rules: It reads the gateway's output a line at a time and keeps at most the line bound of one line: it discards an answer line over the bound up to its line feed, and a line that is not UTF-8 or that it cannot decode, and every pending request runs on.

### E128 C- #1966 f2270200c9 | The contract release's pinned build
  was: Where your user configuration sets `memory.enabled` to `false`, the statement still writes the memory, but the client's Find answers no result: the client says `reference_client: the Find named no result` and exits 1 until it is run with the key set to `true` or left out.
  now: Where your user configuration turns memory off, by the member `enabled` of its object `memory` set to `false`, written `{ "memory": { "enabled": false } }`, the statement still writes the memory, but the client's Find answers no result: the client says `reference_client: the Find named no result` and exits 1.
  0.32 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A `true` sets nothing under any of them but `memory.enabled` itself, and undoes no `false`.
  0.27 docs/portable-contract.md | Deployment: A binding to a project or to an unmapped workspace for which the configuration sets `memory.enabled` to `false` reaches none of its memory, as the section on Bind states, with when the configuration is read and what a host does to follow a change of it.

### E129 C- #1966 f2270200c9 | The contract release's pinned build
  was: It says the same where the daemon cannot read that configuration file whole and holds no whole version of it: the `config warning` lines of the daemon's log, `$contract/data/.eidnara-coordination/eidnara.log`, say what is wrong with the file, and the client finds the memory when it is run again with the file repaired.
  now: For `reference_client: the Find named no result`, first read the `outcome` that the client printed: at `unavailable` or `partial` run it again; at `complete`, check for `false` in the `enabled` member of `memory` in the daemon's user file or, for a mapped Bind, the project's file; a build from this checkout's source also takes `
  0.35 docs/portable-contract.md | Deployment: A binding made while the daemon cannot read an existing configuration file whole and holds no whole version of it reaches none of its memory either, as the section on Bind states.
  0.35 docs/portable-contract.md | Reach: What the section on Bind says of memory that is turned off, and of a configuration file that cannot be read whole, holds for each alias alone.

### E137 C- #2003 7e14c8ef89 | Install
  was: For an update of Pi or OpenCode, run `eidnara daemon stop` with the `HOME` and `XDG_DATA_HOME` that the harness has, install the new release, do the steps of your harness below, and only then open it, which starts the new daemon.
  now: Do the steps of your harness below, with two harnesses those of both, and only then open it, which starts the new daemon.
  0.17 docs/host-wire-protocol.md | 13.7 Source binding: A fresh start, and a join that may add the harness, then selects the copy of the newest other digest that the store has, by the same rule, and none where the store and not the install is at fault.
  0.17 docs/portable-contract.md | Keys and revisions: A writer that retires a memory and writes a new one in its place starts a new key, since no link joins the two.

### E138 C- #2003 7e14c8ef89 | Install
  was: For a new build of Eidnara, pack the tarballs again, and remove `node_modules` and `package-lock.json` in the install directory before `npm install`.
  now: Behind an update from `eidnara-2026.12.27.2` or an older release, Eidnara also reads for memory what you typed in OpenCode as an answer to the agent's question and as a comment on a line, and of a session that goes on what you typed so in the last 48 hours.
  0.15 docs/host-wire-protocol.md | 13.7 Source binding: The copy of an install in which one file is not the pinned one, or cannot be read, fails.
  0.14 docs/host-wire-protocol.md | 8.2 Route allocation and bind: on acceptance, install route then return tagged `route.open` response;

### E139 C- #2003 7e14c8ef89 | Install
  was: Two builds can have the same version, and while either of the two is there npm can leave you the old packages with no error.
  now: If you do not want that, set `memory.auto_capture` to `false` in your own file before the first start behind the update.
  0.20 docs/portable-contract.md | Client rules: The old handle is gone with the old process.
  0.19 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Each of the two is absent where there is none.

### E143 C- #2007 2f007d096e | Install
  was: The daemon's own Pi model calls run from a verified copy of Pi 1.10.0 or 1.11.0, installed with `npm install -g @earendil-works/pi-coding-agent@1.11.0` and run by Node.js 24.24.0.
  now: The daemon's own Pi model calls run from a verified copy of Pi 1.10.0, 1.11.0 or 1.12.0, installed with Pi's own installer or with `npm install -g @earendil-works/pi-coding-agent@1.12.0`, and run by Node.js 24.24.0.
  0.25 docs/host-wire-protocol.md | 7.5.8 Traceability: | Rule | Verified by
  0.20 docs/host-wire-protocol.md | 7.6 `host.status` and `host.shutdown`: `harness_unavailable`: the run was refused for its harness, of which the daemon can lack a verified copy, or did not verify one in time; the reason itself is not reported.

### E145 C- #2038 ea77d0edd2 | Supported harnesses and platform
  was: To take the memory to another machine, run `eidnara daemon stop` on both, remove `$XDG_DATA_HOME/eidnara/context` there, and put a whole copy of the one here in its place, made with `cp -a` or the like.
  now: Then put a whole copy of the `context` from here in its place, made with `cp -a` or the like.
  0.16 docs/host-wire-protocol.md | 7.10.3 The `transform` request: A whole message that another Pi extension has put in is none of the session either ("Other Pi extensions" above).
  0.15 docs/portable-contract.md | Deployment: A start that is cut off inside the inspection, or that cannot remove the copy, leaves it beside the store or database; a later start that opens that store or database tries to remove it.

### E149 C- #2087 33c196b292 | Turning Eidnara off
  was: Set `"enabled": false` in the user config, which OpenCode and Pi share: `eidnara/eidnara.jsonc`, or `eidnara/eidnara.json` when no `.jsonc` exists, under `$XDG_CONFIG_HOME` when it is an absolute path and `$HOME/.config` otherwise.
  now: Set `"enabled": false` in [the user file](#configuration) of each harness, which is one for OpenCode and Pi as a rule, and in the daemon's where that is another one.
  0.34 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Each process finds the user tier by its own environment: `eidnara/eidnara.jsonc`, or `eidnara/eidnara.json` where no `.jsonc` is there, under an absolute `XDG_CONFIG_HOME`, else under `.config` of an absolute `HOME`, else there is none and the defaults hold.
  0.16 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: There is no such member otherwise.

### E150 C- #2087 33c196b292 | Removing what Eidnara stored
  was: The settings are apart, in `~/.config/eidnara`, or in `eidnara` under `$XDG_CONFIG_HOME`, and in the `.eidnara` directory of a project.
  now: The settings are apart, in the directory of [your user file](#configuration) and in the `.eidnara` directory of a project.
  0.26 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: It names no project.
  0.18 docs/portable-contract.md | What the default branch's build serves: The stricter rule still applies to the file system's root, to a directory that carries or may carry a POSIX access list, and to a directory named `eidnara` or `.eidnara-coordination` or below either name.

### E151 C- #2087 33c196b292 | Configuration
  was: The user configuration is `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`; its schema is [`assets/eidnara.schema.json`](assets/eidnara.schema.json).
  now: The schema of the file is [`assets/eidnara.schema.json`](assets/eidnara.schema.json).
  0.19 docs/host-wire-protocol.md | 13.7 Source binding: The launcher envelope (schema 2), the serve envelope (schema 3), and the active selection carry the selector as optional `aws_source`.
  0.16 docs/portable-contract.md | Deployment: On builds that support it, the user's own configuration file can name tools of a harness whose results the daemon does not keep, as the README's section [Configuration](../README.md#configuration) describes.

### E164 C- #2237 c19dc193cc | Install
  was: The daemon's own Pi model calls run from a verified copy of Pi 1.10.0, 1.11.0 or 1.12.0, installed with Pi's own installer or with `npm install -g @earendil-works/pi-coding-agent@1.12.0`, and run by Node.js 24.24.0.
  now: The daemon makes its own Pi model calls with a verified copy of Pi 1.10.0, 1.11.0 or 1.12.0 and of Node.js 24.24.0, and not with the Pi that you type into.
  0.22 docs/host-wire-protocol.md | 7.5.8 Traceability: | Rule | Verified by
  0.18 docs/portable-contract.md | Deployment: A pinned build runs under a data root of its own, never one whose integrations run the installed product.

### E181 C- #2374 2879a14464 | Supported harnesses and platform
  was: | Pi 1.8.0 or a later 1.x (`@earendil-works/pi-coding-agent`); CI tests 1.10.0 | `@eidnara/pi` | yes | yes: through the plugin's own tool; this build serves no write through the contract, and a later session is given such a memory by a search alone, never in the block | yes: once a summarizer model is named at `eidnara setup`; o
  now: History is folded and memories are sorted only where the daemon has its own copy of Pi 1.10.0, 1.11.0 or 1.12.0 and of Node.js 24.24.0: [Install](#install) says which sessions bring it and when setup offers to fetch it | `@eidnara/pi` | yes | yes: through the plugin's own tool; this build serves no write through the contract, an
  0.23 docs/portable-contract.md | Find's request: | `limit` | integer | 1 to 32 | yes
  0.22 docs/portable-contract.md | Bind's answer: | `request_id` | string | the request's id | yes

### E204 C- #2567 62b482c810 | Configuration
  was: | `memory.auto_inject.enabled` | `true` | the `<project-memory>` block at the start of a session; with `false` the stored memories still go to the models that summarize and that read your messages, to compare, and `memory.enabled` ends that too; a rule that you typed in a session which Eidnara folds is then gone from the session
  now: | `memory.auto_inject.enabled` | `true` | the `<project-memory>` block at the start of a session; with `false` the stored memories still go to the models that summarize and that read your messages, to compare, and `memory.enabled` ends that too.
  0.29 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Where a pass that Eidnara folds composes m0 behind a summary, the block can have a lasting fact of the session's own, unless its message stands in the window behind the message that the summary ends on.
  0.24 docs/host-wire-protocol.md | 7.18 `kernel.read` with `block_room`: `true` asks which memories of the project the `<project-memory>` block of a new session under the route's own principal has no room for.

### E223 C- #2666 b66f7e0dba | Install
  was: The daemon crate's test target [`portable_isolation`](crates/daemon/tests/portable_isolation.rs), whose head says how to set it up, runs six isolation cases against the gateway and a daemon (two users, two overlapping teams, two organizations, a shared project, a revoked membership and identical names), with each answer that is 
  now: The daemon crate's test target [`portable_isolation`](crates/daemon/tests/portable_isolation.rs), whose head says how to set it up, runs six isolation cases (two users, two overlapping teams, two organizations, a shared project, a revoked membership and identical names) against the gateway and a fixture daemon of the test's own;
  0.14 docs/portable-contract.md | What a build of release 1 serves: Two cases wait longer, up to 30 seconds: where the daemon is handing on a request it has read from that client, and where the budget is held by an answer that the daemon has not yet begun to send.
  0.13 docs/host-wire-protocol.md | 7.5.8 Traceability: | bundle identity, offline CPU inference, degraded isolation | `crates/host-runtime/tests/local_embeddings_bundle.rs`

### E232 C- #2696 70a197c891 | The contract release's pinned build
  was: The run passes 31 cases, and `report.not_served` holds the 6 that the manifest's `not_served` lists.
  now: The run passes 31 cases, and `report.not_served` holds the 6 that the tag's manifest lists.
  0.23 docs/portable-contract.md | Read's answer: A Read does not carry what the next table lists.
  0.23 docs/portable-contract.md | What the default branch's build serves: The pinned build of release 1 serves nothing that this section lists.

### E237 D #2497 5da5575cfe | What it does
  was: On Pi the tool searches the session's project, the one its block and capture use.
  now: (nothing)
  0.46 docs/portable-contract.md | Deployment: The workspace's id stays in use.
  0.41 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: The note's statement about `eidnara_search` holds where the tool of that name searches the project's memory, as the tool of the Pi and OpenCode plugins does; the daemon's facade of that name searches history segments and notes.

### E249 C- #2770 85fe7f3336 | What it does
  was: With the default settings a rule set out in another way reaches `eidnara_search` at most: for example a rule in a list, in a heading or in a quoted line, a rule that comes after a line of yours ending in a colon, a rule typed directly behind a file as in `pi @notes.txt "..."`, a sentence that touches a code fence with no empty l
  now: With the default settings a rule set out in another way reaches `eidnara_search` at most: for example a rule in a list, in a heading or in a quoted line, a rule that comes after a line of yours ending in a colon, a sentence that touches a code fence with no empty line between, a rule between a pair of tag lines such as `<rules>`
  0.28 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: A fence or a tag line with no closing line fills the rest of the message, and a line below a fence's or a tag pair's opening line whose text ahead of such a `<` is, after its edge white space, a run that would close the fence on a line of its own or a tag line closing the pair's tag ends the fence or the pair on that line, ahead
  0.25 docs/host-wire-protocol.md | 7.9 Native automatic memory capture: Plain prose leaves out code fences (closed by a run of the opener's character at least as long, and not by one that stands four columns or more further in than the opening run), each block a tag line opens through the last line closing that tag (such as `<context_researcher-augmentation>`), each ending first at a line that joins


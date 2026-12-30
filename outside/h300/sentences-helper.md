# Advice sentences of Eidnara: catalogue for the usability study

Checkout /data/tsw/checkout at a611e993f, non-test source, read only. OC = packages/opencode-plugin/src, PI = packages/pi-plugin/src, CLI = packages/cli/src.
"both plugins" = built under OC and printed by the Pi plugin too. Holes are ${name}; `\n` is a line break inside one text.
The head line uses "|" where the asked format has a dash: this host's write guard refuses that character.
Order: CLI, then terminal notices, then status lines, then marks, list and tools. OC/tools/eidnara-memory/ is left out by request.

1. cli | CLI/commands/daemon.ts:82
   TEXT: Usage: eidnara daemon <start|stop|restart|status|doctor> [--json]
   PRINTED WHEN: `eidnara daemon` with no action, an unknown action, a second word other than `--json`, or more than two words; stderr, exit 2.
   ADVICE: give one of the five actions.

2. cli | CLI/dispatch.ts:121
   TEXT: Unknown ${command} ${argument|arguments}: ${unknown.join(" ")}
   PRINTED WHEN: `eidnara setup` or `eidnara doctor` with a word outside `--dry-run` (setup), `--force`, `--issue` (doctor), `--help`, `-h`, one `--harness <value>`; e.g. `eidnara doctor repair-db`. The usage text follows; exit 1. Line 159 prints "Unknown command: ${command}" the same way.
   ADVICE: use the options the usage lists.

3. cli | CLI/commands/daemon.ts:355
   TEXT: Remediation: ${remediation}
   PRINTED WHEN: any `eidnara daemon <action>` whose result carries a remediation word from release/host-release.json; e.g. `eidnara daemon status` with no daemon running prints `Daemon status: stopped (not_running)` then `Remediation: run_daemon_start`. Other words: run_daemon_restart, align_versions, reinstall_eidnara, inspect_daemon_process, inspect_storage, close_a_terminal, wait_and_retry.
   ADVICE: do what the word names (it is a token, not a command line).

4. cli | CLI/commands/daemon.ts:451
   TEXT: The daemon was not restarted: a restart takes this terminal's environment, and the daemon's address for Bedrock could be lost. Run `eidnara daemon stop`, and start again where that address is set.
   PRINTED WHEN: `eidnara daemon restart` while the running daemon reports a Bedrock endpoint it does not show; with a shown endpoint that differs from this terminal's the end reads "Bedrock would be lost. Run it in a terminal that has that address." (line 454).
   ADVICE: stop the daemon and start it where the address is set.

5. cli | OC/shared/network-report.ts:204
   TEXT: The daemon had ${a proxy setting and certificates}; this terminal sets none. Stop it with `eidnara daemon stop`, and start it from a terminal or a harness that does.
   PRINTED WHEN: after a successful `eidnara daemon restart` where the replaced daemon had taken proxy or certificate variables and this terminal sets none of them.
   ADVICE: stop the daemon, start it from an environment with those variables.

6. cli | OC/shared/bedrock.ts:127
   TEXT: Bedrock calls that the daemon makes through Pi go to ${there}. The environment of this terminal names ${here}. The daemon keeps what it was started with. To give it this terminal's: close every harness, run `eidnara daemon stop`, and start again.
   PRINTED WHEN: `eidnara daemon doctor`, and the storage line of `eidnara doctor`, where the daemon's Bedrock address differs from this terminal's AWS_ENDPOINT_URL_BEDROCK_RUNTIME.
   ADVICE: close harnesses, stop the daemon, start again.

7. cli | CLI/commands/review.ts:302
   TEXT: Review ${command} failed: the daemon connection file is absent; start the daemon first.
   PRINTED WHEN: `eidnara review list|show|outcome|status` while no daemon has published its connection file (never started, or stopped).
   ADVICE: start the daemon.

8. cli | CLI/commands/review.ts:421
   TEXT: No completed outcomes on this page. A rule that a session review replaced is not listed here: `/eidnara-memory-mark list` shows it with what replaced it.
   PRINTED WHEN: `eidnara review list` for a project whose page holds no completed MemoryReviewer outcome.
   ADVICE: run /eidnara-memory-mark list in a session.

9. cli | CLI/lib/harness-select.ts:63
   TEXT: ${found}, and with no terminal nobody can say which one to ${verb}. Nothing was done. Name it with --harness opencode or --harness pi. A harness with tool access alone needs neither: `eidnara daemon status` says whether the daemon runs, and the README's section "The gateway's tool mode" gives the launch.
   PRINTED WHEN: `eidnara doctor` without `--harness`, stdin no terminal, and zero or two harnesses on PATH (the last sentence only for zero; ${found} is "No supported harness was detected on PATH (opencode, pi)" or "OpenCode and Pi are both installed").
   ADVICE: pass --harness opencode or --harness pi.

10. cli | CLI/commands/setup.ts:92
   TEXT: Setup did not run: it asks its questions in a terminal, and standard input is none. Nothing was asked, written or registered. Run it in a terminal. To set the summarizer model without one, write history_summarizer.model into ${path}. Where history_summarizer.module_model names a model there, that one goes ahead, with its own fallbacks: take it out. Where history_summarizer.disable is true in that file, no summarizer model in it is used until you take that key out or set it to false. With memory capture on, messages that waited for a model can go to it as well. Restart OpenCode or Pi after the change. OpenCode reads the same Eidnara config, and where its own compaction is on, Eidnara stays off in OpenCode with a summarizer in that config: for OpenCode, run `eidnara setup --harness opencode` in a terminal.
   PRINTED WHEN: `eidnara setup` with stdin not a terminal (with or without `--harness`), and a user config directory exists. Lines 92 to 94.
   ADVICE: run setup in a terminal, or write history_summarizer.model by hand and restart.

11. cli | CLI/commands/setup.ts:140
   TEXT: Restart OpenCode, including a server that `opencode attach` clients use, so the plugin loads.\nVerify with: eidnara doctor
   PRINTED WHEN: note "Next steps" at the end of a successful `eidnara setup` for OpenCode (not a dry run).
   ADVICE: restart OpenCode, run eidnara doctor.

12. cli | CLI/commands/setup.ts:150
   TEXT: Restart your Pi session so the extension registers.\nVerify with: eidnara doctor --harness pi
   PRINTED WHEN: note "Next steps" at the end of a successful `eidnara setup` for Pi (not a dry run).
   ADVICE: restart Pi, run eidnara doctor --harness pi.

13. cli | CLI/commands/doctor-pi.ts:311
   TEXT: packages[] names ${entry.where}, ${which is not there, and Pi passes over it without a word | but this release is not published to the npm registry, so Pi does not load it}. Run `eidnara doctor --harness pi --force` to register the installed package
   PRINTED WHEN: `eidnara doctor --harness pi`, FAIL line, where Pi's settings.json has an Eidnara entry in packages[] whose path is gone or that names the package by its npm name.
   ADVICE: run eidnara doctor --harness pi --force.

14. cli | CLI/commands/doctor-pi.ts:362
   TEXT: Pi ${version} is older than required ${PI_MINIMUM_VERSION}, the floor of the `@earendil-works/pi-coding-agent` range @eidnara/pi declares; older hosts may not load the extension. Run `pi update` (or `npm install -g @earendil-works/pi-coding-agent@latest`).
   PRINTED WHEN: `eidnara doctor --harness pi`, FAIL line, where `pi --version` is below the minimum. Setup says `pi update --self` for the same state (CLI/commands/setup-pi.ts:90).
   ADVICE: update Pi.

15. cli | CLI/commands/doctor-pi.ts:420
   TEXT: packages[] names ${entry.where}, which cannot be looked up (${entry.code}), so doctor cannot say whether Pi loads it. Make it readable, or take it out with `pi remove ${entry.where}`
   PRINTED WHEN: `eidnara doctor --harness pi`, where an Eidnara entry of packages[] points at a path that cannot be stat'ed (e.g. EACCES); WARN beside a loaded entry, FAIL without one.
   ADVICE: make the path readable, or run pi remove on it.

16. cli | CLI/commands/doctor-pi.ts:550
   TEXT: Multiple Eidnara entries in Pi packages[]: ${loading.join(", ")}. Pi runs the first of them; take out each one you do not want with `pi remove <path>`
   PRINTED WHEN: `eidnara doctor --harness pi`, FAIL line, where two or more entries of packages[] load Eidnara.
   ADVICE: run pi remove <path> for each unwanted entry.

17. cli | CLI/commands/doctor-pi.ts:245
   TEXT: The daemon's own Pi calls need Pi ${pinned releases} under Node.js ${PINNED_NODE} from nodejs.org, and this one does not bring them: ${why}. Without a Pi of its own the daemon does not ${fold history or sort memories} for Pi sessions. To fetch one, run `eidnara setup --harness pi`, which leaves your Pi and your Node.js as they are.
   PRINTED WHEN: `eidnara doctor --harness pi`, WARN line, where the installed Pi or its Node.js is not a pinned release, setup fetched none, the daemon holds no copy, and the platform can take a fetched one.
   ADVICE: run eidnara setup --harness pi.

18. cli | CLI/commands/doctor-opencode.ts:447
   TEXT:   Run 'setup' to register the installed @eidnara/opencode package
   PRINTED WHEN: `eidnara doctor --harness opencode`, under the FAIL line for an opencode.json or tui.json that lists the plugin by its package name. The same wording at 474 ("Run 'setup' to register the ${what}") for a missing entry, 595 ("Run 'setup' to create one with model recommendations") for no eidnara.jsonc, 802 for no tui.json.
   ADVICE: run setup (the command is `eidnara setup`).

# Part 2: CLI doctor lines, then terminal notices and toasts

19. cli | CLI/commands/doctor-opencode.ts:772
   TEXT:   Run 'doctor --force' to repair these conflicts
   PRINTED WHEN: `eidnara doctor --harness opencode` without `--force`, under the "Conflict: ..." lines, where OpenCode's compaction.auto or compaction.prune is on while Eidnara folds, opencode-dcp is loaded, an oh-my-opencode hook is active, or nothing compacts.
   ADVICE: run doctor --force (the command is `eidnara doctor --force`).

20. cli | CLI/commands/doctor-opencode.ts:874
   TEXT: Fixed ${fixed} issue(s). Restart OpenCode to apply.
   PRINTED WHEN: last line of `eidnara doctor --harness opencode --force` when every failure was repaired; line 752 adds the WARN "Restart OpenCode for conflict fixes to take effect".
   ADVICE: restart OpenCode.

21. cli | CLI/commands/setup-opencode.ts:88
   TEXT: OpenCode ${version} is not OpenCode ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins; the daemon runs OpenCode model calls only with that release's binary. Install opencode-ai@${QUALIFIED_OPENCODE_VERSION} with npm, and open OpenCode again.
   PRINTED WHEN: FAIL line of `eidnara doctor --harness opencode` (doctor-opencode.ts:534) and warning of `eidnara setup --harness opencode`, where the installed OpenCode is another release than the pinned one and the daemon holds no copy.
   ADVICE: install the pinned opencode-ai release with npm.

22. cli | CLI/lib/doctor-end.ts:5
   TEXT: Nothing failed, but ${n} warnings stand above. Look for WARN.
   PRINTED WHEN: last line of `eidnara doctor` (both harnesses) when no check failed and at least one warned.
   ADVICE: read the WARN lines above.

23. cli | CLI/commands/daemon.ts:230
   TEXT: The daemon's state could not be read (${reason}), as behind an upgrade. If Eidnara is off, close every harness. After an update of Eidnara alone with the daemon left running, run `eidnara daemon restart` with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. In every other case, or where the restart answers `harness_unavailable`, run `eidnara daemon stop`. Then open the harness again.
   PRINTED WHEN: WARN line of `eidnara doctor` where the daemon report has reason native_probe_unavailable and the policy knows no obstacle.
   ADVICE: close harnesses, run eidnara daemon restart or stop, reopen.

24. cli | OC/shared/open-files.ts:19
   TEXT: The daemon may open ${limit} files at once and needs ${needed} to serve every session that it admits, so it can refuse one before that. Raise the hard limit on open files (`ulimit -Hn`) for the shell that starts it, then run `eidnara daemon restart`.
   PRINTED WHEN: `eidnara daemon status|doctor` and WARN of `eidnara doctor`, where the running daemon reports an open-files limit below its need.
   ADVICE: raise ulimit -Hn, run eidnara daemon restart.

25. cli | CLI/lib/file-snapshot.ts:27
   TEXT: ${path} changed while ${writer} was running, so ${writer} wrote nothing there and that edit is kept. Run `${command}` again.
   PRINTED WHEN: setup or `eidnara doctor --harness pi --force` finds that a file it was to write changed since it read it; ${command} is `eidnara setup` or `eidnara doctor --harness pi --force`.
   ADVICE: run the command again.

26. both plugins | OC/shared/host-lifecycle/start-notice.ts:160
   TEXT: Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). Close another terminal, wait half a minute, and send your next message here.
   PRINTED WHEN: start notice in the seventeenth harness process that connects to one daemon (start refused with connections_full).
   ADVICE: close another terminal, wait 30 seconds, send the next message.

27. both plugins | OC/shared/host-lifecycle/start-notice.ts:148
   TEXT: Eidnara is off in this process: its daemon is running, but its memory store did not open (storage_unavailable). The `store open failed` line in ~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME) gives the kind of failure; once that is repaired, run `eidnara daemon restart`. The Memory Store reset in section 5 of https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md moves one of an earlier baseline aside: messages, summaries, prompts, notes; statements stay.
   PRINTED WHEN: start notice where the daemon runs and its Memory Store failed to open.
   ADVICE: read the daemon log, repair, run eidnara daemon restart.

28. both plugins | OC/shared/host-lifecycle/start-notice.ts:172
   TEXT: Eidnara's project memory is off: the Kernel store could not be opened or read (kernel_unavailable: store_unavailable). `eidnara daemon doctor` shows its state. Where the store did not open, the `kernel store open failed` line in ~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME) names the file and the kind of failure: check that file, its disk and what else holds the store, then run `eidnara daemon restart`. For a host.connection_file daemon, do this where it was started.
   PRINTED WHEN: notice, once per process, where the daemon composed no project memory because its Kernel store is unavailable.
   ADVICE: run eidnara daemon doctor, check the file, run eidnara daemon restart.

29. both plugins | OC/shared/host-lifecycle/start-notice.ts:188
   TEXT: Eidnara is off in this process: the file that host.connection_file names is not there, so messages go out without Eidnara. Start its daemon, wait half a minute, and send the next one. Or take that setting out and open the harness again.
   PRINTED WHEN: start notice where the user config sets host.connection_file to a path that does not exist ("The file: ${path}" follows).
   ADVICE: start that daemon, or remove host.connection_file and reopen the harness.

30. both plugins | OC/shared/host-lifecycle/start-notice.ts:23
   TEXT: Eidnara is off in this process (${reason}). The daemon that runs is not confirmed as this install's, as after an update. Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. If this comes back and you use two harnesses, install the same release for both. Eidnara's log has the rest.
   PRINTED WHEN: start notice where a daemon of another build runs (start refused with incompatible_daemon or native_payload_invalid while state is running), e.g. after an upgrade with the old daemon left running. Lead at line 217.
   ADVICE: close harnesses, run eidnara daemon stop, reopen.

31. both plugins | OC/shared/host-lifecycle/unconfirmed-daemon.ts:28
   TEXT: Eidnara was updated while this session was open. Close this harness and open it again to have it back: nothing else is needed, no reinstall and no restart of the daemon.
   PRINTED WHEN: start notice, status and memory-tool refusal in a harness process whose installed package was replaced after the process loaded it.
   ADVICE: close and reopen the harness.

32. both plugins | OC/shared/host-lifecycle/start-notice.ts:222
   TEXT: Eidnara is off in this process: its daemon did not start (${reason}). Suggested fix: ${remediation with spaces for underscores}. ${obstacle} Run `eidnara doctor --harness ${harness}` for details.
   PRINTED WHEN: start notice for any other persistent start refusal (e.g. no_data_dir gives "Suggested fix: set data directory.", native_payload_missing gives "install native payload"); after three timeouts the lead is the line 221 form.
   ADVICE: follow the suggested fix, run eidnara doctor --harness <harness>.

33. opencode | OC/index.ts:186
   TEXT: To use Eidnara here, set "allow_home_project": true in ${file} and restart OpenCode. This is your home directory, or its Git repository starts there, and the home directory is a project only when your user config allows it. Without a project Eidnara keeps no memory here and manages no context, and its tools refuse to run.
   PRINTED WHEN: toast "Eidnara is off in this directory" when OpenCode starts with the home directory as project root and the user config does not set allow_home_project.
   ADVICE: set allow_home_project true in the user eidnara.jsonc, restart OpenCode.

34. pi | PI/index.ts:306
   TEXT: Eidnara has no project for this session, since its project root is your home directory. To give it one, set "allow_home_project": true in ${file}, then ${run /reload | restart Pi}. To end this notice, set it to false. Until then Pi skips its own turn checkpoint and memory extraction here, and the eidnara_search, eidnara_memory and eidnara_note tools refuse to run. When Eidnara compaction is on, its passes still reach the daemon.
   PRINTED WHEN: notice once per Pi process at session start in the home directory with memory on and allow_home_project unset.
   ADVICE: set allow_home_project true (or false), then /reload or restart Pi.

35. pi | PI/index.ts:329
   TEXT: Another extension has a tool named todowrite, so Eidnara adds no to-do list of its own. To end this notice, set "todowrite": { "enabled": false } in ${file}.
   PRINTED WHEN: notice once per Pi process when another Pi extension registered a tool named todowrite.
   ADVICE: set todowrite.enabled false in the user eidnara.jsonc.

36. both plugins | OC/shared/config-refusal-notice.ts:4
   TEXT: Eidnara is off: ${error.message} Restart OpenCode after fixing the file.
   PRINTED WHEN: OpenCode start where eidnara.jsonc is refused (e.g. an unknown key). Pi prints "Eidnara is off: ${error.message} Run /reload after fixing the file." (PI/index.ts:252, 288; "Restart Pi after fixing the file to retry loading it." in RPC mode).
   ADVICE: fix the file, restart OpenCode or run /reload in Pi.

37. opencode | OC/tui/index.tsx:75
   TEXT: Eidnara config warning:\nRun `eidnara doctor --harness opencode` from this project to find its config files and the plugin log, then fix the settings and restart OpenCode.
   PRINTED WHEN: OpenCode TUI toast when the loaded Eidnara config carries warnings (e.g. a project file sets a user-only key); the warnings follow as a list.
   ADVICE: run eidnara doctor --harness opencode, fix, restart OpenCode.

38. opencode | OC/shared/conflict-detector.ts:638
   TEXT: Fix: run `eidnara doctor`
   PRINTED WHEN: last line of the conflict text ("Eidnara is disabled due to conflicting configuration:" or "Eidnara is running with a configuration warning:") in OpenCode when compaction.auto/prune, opencode-dcp or an oh-my-opencode hook conflicts, and no reason is set outside a config file. With such a source the line is "Fix: change the listed source; `opencode debug config` shows the resolved values" (637).
   ADVICE: run eidnara doctor.

# Part 3: more notices, then status lines

39. opencode | OC/shared/conflict-detector.ts:176
   TEXT: nothing compacts a session: ${cause}, and OpenCode's compaction.auto is false. Run `eidnara setup --harness opencode` and answer `Keep the existing summarizer`, or type /compact in a long session
   PRINTED WHEN: reason line of the OpenCode configuration warning and of `eidnara doctor --harness opencode` where Eidnara folds nothing (no summarizer model, history_summarizer.disable true, or compaction.enabled false) and OpenCode's compaction.auto is false.
   ADVICE: run eidnara setup --harness opencode and answer "Keep the existing summarizer", or type /compact.

40. both plugins | OC/shared/memory-capture.ts:261
   TEXT: Memory extraction waits for a summarizer model. Run `eidnara setup` and answer `Choose a summarizer model`. Restart for a new session. A message that waits can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case; memories already saved are unaffected.
   PRINTED WHEN: memory capture is on and no summarizer model is configured: in /eidnara-status ("**Memory:**"), in an empty `/eidnara-memory-mark list`, and as WARN of `eidnara doctor` behind "By the files that doctor reads: ". The Pi footer shows "Memory waits for a model: run eidnara setup" (line 233).
   ADVICE: run eidnara setup, answer "Choose a summarizer model", restart.

41. both plugins | OC/shared/memory-capture.ts:1397
   TEXT: You took this rule out of memory before, so it stays out: "${start}…". To bring it back, try this and then state it again:\n/eidnara-memory-mark mark_stale ${id}
   PRINTED WHEN: notice in the session where the user states again a rule that they marked explicit_reject or quarantine (the capture answer names it in rejected_repeats). OpenCode adds "\nYou find this again behind /eidnara-memory-mark" (OC/hooks/context/hook.ts:595). For several rules the text is the line 1401 form with `/eidnara-memory-mark mark_stale ID` and the ids below.
   ADVICE: run mark_stale on the id, then state the rule again.

42. both plugins | OC/hooks/context/transform-session-client.ts:1129
   TEXT: Eidnara's memory and project documents do not fit this model's context window beside this session: with them the request is about ${tokens} tokens, and the model can use ${usable}, so its requests go out without them. They come back with a later message that leaves room, or once a summary or a compaction has made room. A smaller memory.injection_budget_tokens, or fewer or shorter files in project_docs.files, makes them take less of it.
   PRINTED WHEN: notice once in a session whose pass the daemon declined as over the model's limit (the middle sentence reads "They cannot come back while they are this large." where they alone are over).
   ADVICE: set a smaller memory.injection_budget_tokens, or fewer project_docs.files.

43. opencode | OC/hooks/context/event-handler.ts:100
   TEXT: The model refused this request as too long. Your message is still in the session, so send a short one, such as "go on": Eidnara tries to make room ahead of it, and a long session can need a second try. If that does not help, /eidnara-status says whether summaries fail here, and why. Or start a new session.
   PRINTED WHEN: OpenCode toast once in a session that Eidnara folds, after the provider refused a request as too long.
   ADVICE: send a short message; else run /eidnara-status; or start a new session.

44. opencode | OC/hooks/context/event-handler.ts:112
   TEXT: The model refused this request as too long, and Eidnara can make no summary in this session. Type /compact, and OpenCode makes one, in place of any that Eidnara made. Your message is still in the session: send a short one behind that, such as "go on".
   PRINTED WHEN: the same refusal where the daemon can make no summary for the session (no runner copy, or the first model's credential or address is refused) or the provider refused the key at the last run. /eidnara-flush appends the same sentences (command-handler.ts:832).
   ADVICE: type /compact, then send a short message.

45. both plugins | OC/hooks/context/request-ahead.ts:37
   TEXT: Eidnara serves as many terminals as it can and has no place for this one, so the request goes out as it is. Close another terminal, wait half a minute, and send your next message here.
   PRINTED WHEN: notice on a request that waited for the daemon in a process the daemon has no connection for (the wait ended with "full").
   ADVICE: close another terminal, wait, send the next message.

46. both plugins | OC/shared/summarizer-off-notice.ts:54
   TEXT: To have the summarizer back, take `history_summarizer.disable` out of your eidnara.jsonc and restart ${Pi|OpenCode}.
   PRINTED WHEN: first sentence of a notice shown once per user and harness at start, where the user file holds history_summarizer.disable: true and that ends summaries, capture or review. In OpenCode it goes on: "Setup can have turned OpenCode's own compaction off: run `eidnara setup --harness opencode` and answer `Keep the existing summarizer`, or type /compact in a long session." (line 51).
   ADVICE: remove history_summarizer.disable, restart the harness.

47. both plugins | OC/shared/memory-capture.ts:1712
   TEXT: This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, ${start a new session | fork this session}.
   PRINTED WHEN: notice once in a session whose earlier sources the store keeps for another project (capture refused with project_mismatch), e.g. a session resumed from another directory. OpenCode says "start a new session", Pi "fork this session".
   ADVICE: start a new session (OpenCode) or fork the session (Pi).

48. both plugins | OC/shared/memory-capture.ts:351
   TEXT: Automatic capture is off: it takes nothing from what you say in this session now. ${count} earlier messages are still stored for it, the oldest since ${since}. A long one counts as several. This session gives them to no model for it while it is off. To drop them, run: /eidnara-memory-mark drop-waiting
   PRINTED WHEN: "**Memory:**" line of /eidnara-status where the daemon reports capture off (memory.auto_capture false) and messages still wait in the queue.
   ADVICE: run /eidnara-memory-mark drop-waiting.

49. both plugins | OC/config/fold-authority.ts:381
   TEXT: no summarizer model is configured; run `eidnara setup`, answer `Choose a summarizer model`, and restart
   PRINTED WHEN: the cause inside "Eidnara compaction is disabled (...)" of /eidnara-flush and /eidnara-wrapup, and of the "**Compaction:** disabled ..." line of /eidnara-status, where the config names no summarizer model. A refused config gives "the configuration is refused; see `eidnara doctor`" (line 378).
   ADVICE: run eidnara setup, choose a model, restart.

50. opencode | OC/tui/data/session-rpc.ts:130
   TEXT: The status could not be read. To check Eidnara's setup, run:\neidnara doctor
   PRINTED WHEN: OpenCode TUI status dialog where its read of the status from the plugin server fails.
   ADVICE: run eidnara doctor.

51. opencode | OC/shared/memory-project.ts:64
   TEXT: An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${checkout root} to list and change its memories.
   PRINTED WHEN: "### Memory Project" of /eidnara-status, and the lead of an eidnara_search answer, in an OpenCode session whose directory lies below the root of its checkout.
   ADVICE: start OpenCode at the checkout root.

52. both plugins | OC/shared/summarizer-failure.ts:203
   TEXT: Eidnara got no summary of this session in its last eight tries. It tries again by itself. Without a summary the conversation grows up to the model's limit. /eidnara-status says why the last try failed and what helps.
   PRINTED WHEN: notice once in a session of which eight summarizer runs in a row gave no summary.
   ADVICE: run /eidnara-status.

53. both plugins | OC/shared/kernel-client/state.ts:116
   TEXT: Memory is disabled by configuration (memory.enabled = false in ${your own file | the project's file} ${path}). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.
   PRINTED WHEN: `/eidnara-memory-mark list|show` ("## Eidnara Memory: Unavailable") and a mark ("Preview Refused", with " A mark needs memory on. (disabled)" behind it), and the memory tools, where the plugin loaded memory.enabled false. For an unreadable file the cause reads "Eidnara cannot read ${file}; `eidnara doctor` says why" (line 108).
   ADVICE: set memory.enabled true, then a new Pi session or a restarted OpenCode server.

54. both plugins | OC/config/agent-disable.ts:21
   TEXT: ContextResearcher is off, since ${`context_researcher.disable` is true | no `context_researcher.model` is set} in the settings it was started with. To use /eidnara-aug, change that in eidnara.jsonc and restart your harness.
   PRINTED WHEN: /eidnara-aug where context_researcher is disabled or names no model (OpenCode heading "## /eidnara-aug: Off"; Pi notice "/eidnara-aug: ...").
   ADVICE: set context_researcher in eidnara.jsonc, restart.

55. both plugins | OC/hooks/context/command-handler.ts:283
   TEXT: /eidnara-wrapup is already running for this session (${rounds} rounds complete). Wait for it to finish, then run /eidnara-wrapup again if more history remains.
   PRINTED WHEN: /eidnara-wrapup while a wrapup of the same session runs (Pi: PI/commands/daemon-session-routes.ts:82). A retryable stop prints "... Run /eidnara-wrapup again to continue." (288), a failure "Wrapup failed; try /eidnara-wrapup again." (290).
   ADVICE: wait, then run /eidnara-wrapup again.

56. pi | PI/config/index.ts:673
   TEXT: ${own file} is not read: a Pi session takes a project's settings from ${file at the checkout root}. Put the setting there.
   PRINTED WHEN: Pi started in a subdirectory that holds its own .eidnara project file: notice "Eidnara config warning: ...", last block of /eidnara-status, WARN of `eidnara doctor --harness pi`; the footer says "A settings file in this directory is not read: see /eidnara-status." (PI/index.ts:1096).
   ADVICE: move the setting to the file at the checkout root.

57. opencode | OC/hooks/context/command-handler.ts:231
   TEXT: /${command} was answered, but its text could not be shown in a terminal. The next terminal that opens its session shows it. To check Eidnara's plugin, run:\neidnara doctor
   PRINTED WHEN: OpenCode toast when no terminal took the answer of a slash command (the middle sentence only where the answer waits).
   ADVICE: open the session in a terminal; run eidnara doctor.

# Part 4: marks, list, show, drop-waiting, tools, daemon texts

58. both plugins | OC/shared/memory-mark-command.ts:67
   TEXT: Usage: /eidnara-memory-mark list [<page>|<words>], or /eidnara-memory-mark <mark_stale|mark_disputed|explicit_reject|contradict|quarantine> <object_id> [--evidence <id>] [--path <path>@<oid>] [--yes], or /eidnara-memory-mark show <object_id>\nshow: says where the memory came from and what replaced it. It changes nothing.
   PRINTED WHEN: `/eidnara-memory-mark help` ("## Eidnara Memory: Help"), or a line that names no mark: not two positional words, a flag without value or given twice, evidence on mark_stale/explicit_reject/quarantine, none on mark_disputed/contradict ("Invalid Arguments"). Line 71 of the block: "mark_disputed and contradict cite evidence with --evidence, --path, or both; the other events take neither."
   ADVICE: type one of the three forms.

59. opencode | OC/hooks/context/command-handler.ts:546
   TEXT: From a shell in the project's directory: opencode run --command eidnara-memory-mark -- <mark> <object_id> --yes
   PRINTED WHEN: OpenCode only, under the usage block of entry 58 (help and invalid arguments). Under a concrete `--yes` line the form is "Or, from a shell in this project's directory:\nopencode run --command eidnara-memory-mark -- ${words}" (line 512).
   ADVICE: run the mark from a shell with opencode run.

60. both plugins | OC/shared/memory-mark-command.ts:662
   TEXT: Nothing was written. To apply it, run:\n/eidnara-memory-mark ${event} ${id} --yes
   PRINTED WHEN: "## Eidnara Memory: Confirmation Needed": a mark whose preview changes a served surface (e.g. mark_stale on a "block" memory) typed without --yes, in OpenCode always and in Pi without a UI (Pi with a UI asks in a dialog).
   ADVICE: run the same line with --yes.

61. both plugins | OC/shared/memory-mark-command.ts:630
   TEXT: To take it back, run:\n/eidnara-memory-mark mark_stale ${id}\nOnce that is applied, state the rule again. A rule stored again has a new id.\nThe command is refused when this memory has no valid approval.
   PRINTED WHEN: answer "Applied" (or "Unchanged") of explicit_reject or quarantine where the daemon's preview of mark_stale behind it is not denied. After mark_stale the answer says "To have it back, state the rule again. A rule stored again has a new id." (line 624).
   ADVICE: run mark_stale on the id, then state the rule again.

62. both plugins | OC/shared/memory-list.ts:536
   TEXT: Find one by words of its text or by its id:\n/eidnara-memory-mark list WORDS\nTake one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID
   PRINTED WHEN: last four lines of the legend under every page of `/eidnara-memory-mark list` that shows at least one memory (lines 536 to 539). With more pages the legend has "Next page:\n/eidnara-memory-mark list ${page + 1}" (517).
   ADVICE: run list with words; run mark_stale with an id.

63. both plugins | OC/shared/memory-list.ts:432
   TEXT: "no room in block": it can enter the block and finds no room there, so your next session here starts without it and the agent has to search for it. Open work has a quarter of the block at most. To make room, mark one stale that you no longer need, or set a larger memory.injection_budget_tokens, 20000 at most, in your own configuration file. To shorten a long rule, mark it stale first and then state it in fewer words: what memory still holds is not stored a second time.
   PRINTED WHEN: legend line of the list where the daemon named a shown memory as left out of the block for room.
   ADVICE: mark one stale, or raise memory.injection_budget_tokens.

64. both plugins | OC/shared/memory-list.ts:533
   TEXT: "contested": another stored statement says otherwise. To settle it, mark this one stale and state again what is right.
   PRINTED WHEN: legend line of the list where a shown memory is contested by another stored statement that could be read. Also: '"stale": you marked it so. To have it back, state the rule again.' (523) and "A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on)." (528).
   ADVICE: mark it stale and state the right rule.

65. both plugins | OC/shared/memory-list.ts:465
   TEXT: To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
   PRINTED WHEN: `/eidnara-memory-mark list` in a project with no served memory, behind "${project} has no memory to list. ..."; where messages wait the first line ends "/eidnara-status says why." (459).
   ADVICE: state a rule as a plain sentence.

66. both plugins | OC/shared/memory-list.ts:350
   TEXT: Nothing was written. To mark the newest version, run:\n/eidnara-memory-mark ${event} ${newest id}
   PRINTED WHEN: "## Eidnara Memory: Not Applied": a mark refused with invalid:not_found whose id is an earlier version of a listed memory (e.g. one the agent revised).
   ADVICE: run the mark on the newest id.

67. both plugins | OC/shared/drop-waiting.ts:251
   TEXT: Nothing was dropped. To drop them, run:\n/eidnara-memory-mark drop-waiting ${all} up-to-${through} --yes
   PRINTED WHEN: "Confirmation Needed": `/eidnara-memory-mark drop-waiting` without --yes while messages wait, in OpenCode and in Pi without a UI. A stale bound answers "... Nothing was dropped. To be asked again, run:\n/eidnara-memory-mark drop-waiting" (172).
   ADVICE: run the printed line.

68. pi | PI/commands/eidnara-memory-mark.ts:45
   TEXT: What show answered is not kept in the session, whose exports and shares would carry what it quotes. The terminal, print mode and RPC mode show it when the command runs, and JSON mode does not. To see it, run /eidnara-memory-mark show with the memory's id.
   PRINTED WHEN: the stored entry for every `show` answer in Pi, and the answer itself in Pi's JSON mode. The list stores "... To see them again, run /eidnara-memory-mark list." (line 42).
   ADVICE: run show with the id.

69. pi | PI/commands/eidnara-memory-mark.ts:39
   TEXT: Eidnara has no project for this session: its project root is your home directory, which is a project only where your user config sets "allow_home_project": true.
   PRINTED WHEN: /eidnara-memory-mark list, show, a mark, or drop-waiting without `all`, in a Pi session whose project root is the home directory.
   ADVICE: set allow_home_project true in the user config.

70. opencode | OC/hooks/context/command-handler.ts:523
   TEXT: OpenCode did not say for certain which project this session belongs to. Nothing was read or written. Start OpenCode again, open this session and run the command again.
   PRINTED WHEN: "## Eidnara Memory: Unavailable" for list, show or a mark where OpenCode's session lookup named no directory.
   ADVICE: restart OpenCode, open the session, run the command again.

71. both plugins | OC/shared/kernel-client/state.ts:136
   TEXT: Memory is unavailable because this build cannot open the store; run the doctor check.
   PRINTED WHEN: list, show, a mark and "Error: ..." of eidnara_search where the daemon answers unavailable:store_unsupported.
   ADVICE: run the doctor.

72. both plugins | OC/shared/kernel-client/state.ts:160
   TEXT: Memory is busy with other calls. Nothing is wrong: send this call again by itself.
   PRINTED WHEN: a memory read or mark that found no place in the transport's lane (client state unavailable:lane_full), e.g. many memory calls at once.
   ADVICE: send the call again alone.

73. opencode | OC/tools/eidnara-note/tools.ts:40
   TEXT: Error: Rust notes authority is not ready. ${Write|Update|Dismiss} REFUSED and ${NOT saved|NOT applied}; RESEND the same eidnara_note call (${action=..., note_id=...}) after authority is ready.\nContent to resend:\n${content}
   PRINTED WHEN: eidnara_note write, update or dismiss while the daemon's notes authority is draining (Pi: PI/tools/eidnara-note.ts:94).
   ADVICE: resend the same call.

74. daemon | crates/daemon/src/lib.rs:15321
   TEXT: Error: Note #${note_id} changed concurrently; retry with a fresh read.
   PRINTED WHEN: eidnara_note update whose compare-and-swap met a concurrent change. Also "Error: Provide 'content' and/or 'surface_condition' to update." (15243) for an update with neither.
   ADVICE: read the notes, then update again.

75. both plugins | OC/tools/eidnara-search/execute.ts:414
   TEXT: Memory: searched ${n} of ${total} words; ask again with fewer words for the rest.
   PRINTED WHEN: note in an eidnara_search answer whose query had more words than the snapshot scan takes. Hidden summaries print '(... Ask again with sources: ["session"] alone, or with other words.)' (session-summaries.ts:102).
   ADVICE: search again with fewer words.

76. daemon | crates/daemon/assets/guidance_primary.txt:20
   TEXT: A line that states the user's own rule takes no `revise`, `archive` or `merge` from you: tell the user to state the new rule in a plain sentence or to run `/eidnara-memory-mark mark_stale` with that ID
   PRINTED WHEN: part of the system-prompt guidance the daemon gives the agent in every managed session (same sentence in the three other guidance_*.txt files).
   ADVICE: the agent tells the user to restate the rule or run mark_stale with the id.

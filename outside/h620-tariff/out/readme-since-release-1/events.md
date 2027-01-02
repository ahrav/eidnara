### E001 C2 #1753 6d0acb7d48 2026-12-26 00:05 | Supported harnesses and platform | entry 105 | pins moved 0
- lost: nobody | gained: only
- ... in a directory that [-nobody else-] {+only its owner+} can write.

### E002 C+ #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 123 | pins moved 0
- lost:  | gained: `AWS_PROFILE` `AWS_REGION`
- [-**OpenCode came from its install script,-] {+In place of AWS keys that expire set `AWS_PROFILE` to+} an [-archive-] {+SSO+} or a [-tap.**-] {+role profile, which the daemon renews, and leave `AWS_REGION` set.+}

### E003 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 124 | pins moved 0
- lost:  | gained: 
- [-No summaries, also with the right release: the daemon takes only the program that npm installs.-]

### E004 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 125 | pins moved 0
- lost:  | gained: 
- [-Run `npm install -g opencode-ai@1.19.6`, put that one first on `PATH`, close every harness, and run `eidnara daemon stop`.-]

### E005 C- #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 126 | pins moved 0
- lost: 1.19 6 no not | gained: `credential_process` none
- [-This release of Eidnara-] {+It+} takes [-1.19.6 and no other, so do not update it.-] {+none with `credential_process`.+}

### E006 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 127 | pins moved 0
- lost:  | gained: 
- [-**Your harness has another release.**-]

### E007 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 128 | pins moved 0
- lost:  | gained: 
- [-No summaries but with OpenCode 1.19.6, and with Pi 1.10.0 or 1.11.0 on Node.js 24.24.0.-]

### E008 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 129 | pins moved 0
- lost:  | gained: 
- [-`eidnara doctor --harness opencode` fails on another release; for Pi it asks for 1.8.0 or later alone.-]

### E009 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 130 | pins moved 0
- lost:  | gained: 
- [-An update can take you past these.-]

### E010 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 131 | pins moved 0
- lost:  | gained: 
- [-**Your umask is 002.**-]

### E011 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 132 | pins moved 0
- lost:  | gained: 
- [-The daemon does not start, and the notice's advice to install again does not help.-]

### E012 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 133 | pins moved 0
- lost:  | gained: 
- [-Run `chmod -R g-w node_modules/@eidnara/host-linux-x64-gnu` in the install directory, or `umask 022` ahead of `npm install`.-]

### E013 D #1753 6d0acb7d48 2026-12-26 00:05 | What to look at before the first session | entry 134 | pins moved 0
- lost:  | gained: 
- [-If the group may write `~/.local` or `~/.local/share`, take that away as well, with `chmod g-w`.-]

### E014 C2 #1753 6d0acb7d48 2026-12-26 00:05 | Install | entry 197 | pins moved 0
- lost: without | gained: 
- ... and run by Node.js [-24.24.0; a Pi session from another install reaches the daemon without that copy, and the plugin log names the reason.-] {+24.24.0.+}

### E015 C- #1753 6d0acb7d48 2026-12-26 00:05 | Install | entry 198 | pins moved 0
- lost: `bin/opencode.exe` `npm install -g opencode-ai@1.19.6` | gained: 
- [-For OpenCode, install the pinned release with npm (`npm install -g opencode-ai@1.19.6`): the-] {+The+} daemon [-runs-] {+makes its OpenCode+} model calls with [-that package's `bin/opencode.exe`,-] {+a copy of it,+} whose SHA-256 the harness closure pins.

### E016 C2 #1753 6d0acb7d48 2026-12-26 00:05 | Install | entry 207 | pins moved 0
- lost:  | gained: each
- ... a verified copy of [-the-] {+each release of a+} harness {+that+} it [-runs-] {+has run+} model calls [-with.-] {+with, until a release of Eidnara pins others.+}

### E017 C2 #1754 afcb3aa634 2026-12-26 00:29 | Install | entry 192 | pins moved 0
- lost:  | gained: not
- The file it writes names no [-setting.-] {+setting, and it does not ask for a summarizer.+}

### E018 T #1754 afcb3aa634 2026-12-26 00:29 | Install | entry 193 | pins moved 0
- lost:  | gained: 
- In an [-update-] {+update,+} do this [-after the install and-] {+again+} before you open Pi.

### E019 D #1756 0382cd6eba 2026-12-26 01:39 | What to look at before the first session | entry 135 | pins moved 0
- lost:  | gained: 
- [-**You keep many terminals open.**-]

### E020 D #1756 0382cd6eba 2026-12-26 01:39 | What to look at before the first session | entry 136 | pins moved 0
- lost:  | gained: 
- [-The daemon has five connections.-]

### E021 D #1756 0382cd6eba 2026-12-26 01:39 | What to look at before the first session | entry 137 | pins moved 0
- lost:  | gained: 
- [-Each OpenCode or Pi process holds one, and a summary needs one.-]

### E022 D #1756 0382cd6eba 2026-12-26 01:39 | What to look at before the first session | entry 138 | pins moved 0
- lost:  | gained: 
- [-With five processes open no session gets a new summary, and a sixth process runs without Eidnara, under a notice that names another cause (`authentication_failed`).-]

### E023 D #1756 0382cd6eba 2026-12-26 01:39 | What to look at before the first session | entry 139 | pins moved 0
- lost:  | gained: 
- [-Keep four open at most; several sessions in one OpenCode count as one.-]

### E024 C+ #1763 d3d265ab70 2026-12-26 04:00 | Install | entry 255 | pins moved 0
- lost:  | gained: `eidnara.log.1`
- ... in the daemon log, [-`$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`.-] {+`$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, or in `eidnara.log.1` beside it where a later start found that log full and set it aside.+}

### E025 C+ #1763 d3d265ab70 2026-12-26 04:00 | Removing what Eidnara stored | entry 396 | pins moved 0
- lost:  | gained: `eidnara.log.1` `eidnara.log` one
- `~/.local/share/.eidnara-coordination`: the daemon's [-log.-] {+log, `eidnara.log`, and the full one before it, `eidnara.log.1`.+}

### E026 C+ #1763 d3d265ab70 2026-12-26 04:00 | Removing what Eidnara stored | entry 397 | pins moved 0
- lost:  | gained: `eidnara.log.1` `eidnara.log` each most one
- ... logs of the plugins, {+for each harness an `eidnara.log` and at most one full `eidnara.log.1`,+} the reports of `eidnara ...

### E027 C+ #1763 d3d265ab70 2026-12-26 04:00 | Configuration | entry 446 | pins moved 0
- lost:  | gained: `eidnara.log.1`
- The daemon log, `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, {+or `eidnara.log.1` beside it where a later start found that log full,+} has the cause in ...

### E028 D #1785 8e7ec3f966 2026-12-26 07:26 | What to look at before the first session | entry 140 | pins moved 0
- lost:  | gained: 
- [-**You open several projects in one OpenCode.**-]

### E029 D #1785 8e7ec3f966 2026-12-26 07:26 | What to look at before the first session | entry 141 | pins moved 0
- lost:  | gained: 
- [-They share one table of context limits.-]

### E030 D #1785 8e7ec3f966 2026-12-26 07:26 | What to look at before the first session | entry 142 | pins moved 0
- lost:  | gained: 
- [-If a project's own `opencode.json` sets a model or its limits, a session can be folded too late.-]

### E031 D #1785 8e7ec3f966 2026-12-26 07:26 | What to look at before the first session | entry 143 | pins moved 0
- lost:  | gained: 
- [-Put these into the global `opencode.json`, or open that project in an OpenCode of its own.-]

### E032 T #1786 7b3c45af73 2026-12-26 07:26 | Configuration | entry 439 | pins moved 0
- lost:  | gained: 
- [-That-] {+The block's+} cap counts [-the-] {+its+} rendered [-block's-] bytes and not model ...

### E033 C2 #1788 ab39af4d8b 2026-12-26 10:36 | What it does | entry 6 | pins moved 0
- lost: each | gained: 
- After [-each turn-] {+turns+} the plugin [-has-] {+uses+} the summarizer [-model-] {+chain to+} extract what the user ...

### E034 C- #1788 ab39af4d8b 2026-12-26 10:36 | What it does | entry 84 | pins moved 0
- lost: `/eidnara-memory-mark list` each not | gained: 
- ... Eidnara's commands answered in [-it: after `/eidnara-memory-mark list` that is how each listed memory starts, even where the exported page does not show-] it.

### E035 T #1788 ab39af4d8b 2026-12-26 10:36 | Install | entry 220 | pins moved 0
- lost:  | gained: 
- [-Capture waits for-] {+With capture on and+} a summarizer [-model.-] {+configured, opening a Pi TUI or RPC session tries text already queued for the project and due to be read.+}

### E036 C+ #1788 ab39af4d8b 2026-12-26 10:36 | Configuration | entry 421 | pins moved 0
- lost:  | gained: `eidnara setup` `history_summarizer.model`
- | [-`history_summarizer.module_model`-] {+`history_summarizer.model`+} | unset | the model {+`eidnara setup` asks for;+} the [-daemon summarizes-] {+effective chain is used for+} history {+folding, extraction and sorting,+} with {+`history_summarizer.module_model` taking precedence when set+}

### E037 T #1788 ab39af4d8b 2026-12-26 10:36 | Model calls Eidnara adds | entry 463 | pins moved 0
- lost:  | gained: 
- | Memory extraction | [-after a turn,-] in the background {+after turns; Pi also tries queued, due text when a TUI or RPC session opens+} | the summarizer chain

### E038 T #1788 ab39af4d8b 2026-12-26 10:36 | Model calls Eidnara adds | entry 464 | pins moved 0
- lost:  | gained: 
- | Standing or remark sorting | when {+a poll finds+} the capture queue [-drains,-] {+drained,+} in the background; up ...

### E039 C- #1788 ab39af4d8b 2026-12-26 10:36 | Model calls Eidnara adds | entry 465 | pins moved 0
- lost: `history_summarizer.module_model` | gained: 
- ... history is folded | [-`history_summarizer.module_model`-] {+the same+}

### E040 D #1788 ab39af4d8b 2026-12-26 10:36 | Model calls Eidnara adds | entry 467 | pins moved 0
- lost:  | gained: 
- [-Both run after the agent's reply.-]

### E041 C+ #1765 bf8b055e7c 2026-12-26 13:53 | Install | entry 216 | pins moved 0
- lost:  | gained: `same` one
- ... answer that is not [-yet isolation's-] {+the one isolation requires, less those that the run's tables mark `same` by a sentence of the contract,+} held in a [registry](crates/daemon/tests/portable_isolation/findings.tsv): ...

### E042 C- #1765 bf8b055e7c 2026-12-26 13:53 | The contract release's pinned build | entry 297 | pins moved 0
- lost: 100 | gained: 
- It waits for no [-reader,-] {+reader while it serves,+} so read the log ... counted in a `log_lines_dropped` [-line, and what still waits 100 ms behind the end is lost.-] {+line.+}

### E043 C2 #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 109 | pins moved 0
- lost: all | gained: can
- One daemon [-serves all-] {+can serve+} your OpenCode and Pi sessions.

### E044 C2 #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 110 | pins moved 0
- lost: one | gained: 
- The session that starts it gives it [-one harness,-] its [-release and its-] keys, and it keeps ...

### E045 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 111 | pins moved 0
- lost:  | gained: 
- [-In the cases below this release does less than the rest of this page says, or nothing.-]

### E046 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 112 | pins moved 0
- lost:  | gained: 
- [-"No summaries" means that history is not folded and new statements are not sorted; stored memory and the tools still work.-]

### E047 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 113 | pins moved 0
- lost:  | gained: 
- [-No notice comes then.-]

### E048 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 114 | pins moved 0
- lost:  | gained: 
- [-Once a summary was tried and failed, `/eidnara-status` names the failure.-]

### E049 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 116 | pins moved 0
- lost:  | gained: 
- [-**You use OpenCode and Pi.**-]

### E050 C+ #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 117 | pins moved 0
- lost: none | gained: two
- [-The harness whose session started the daemon gets summaries, the other gets none.-] {+Check these two conditions before you join it from another session:+}

### E051 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 118 | pins moved 0
- lost:  | gained: 
- [-Open the one with your long sessions first.-]

### E052 D #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 119 | pins moved 0
- lost:  | gained: 
- [-To change over, close both, run `eidnara daemon stop`, and open the other one.-]

### E053 T #1792 26625c1da1 2026-12-26 14:34 | What to look at before the first session | entry 122 | pins moved 0
- lost:  | gained: 
- Set the same [-ones-] {+keys+} for every terminal, in your shell's profile.

### E054 C2 #1792 26625c1da1 2026-12-26 14:34 | Install | entry 210 | pins moved 0
- lost: none | gained: no no
- A [-running-] daemon [-keeps the harness closures it-] started [-with, and a daemon started-] by hand, as `eidnara ... start` starts one, holds [-none.-] {+no harness and makes no model calls.+}

### E055 T #1792 26625c1da1 2026-12-26 14:34 | Install | entry 211 | pins moved 0
- lost:  | gained: 
- A later session of a harness the {+running+} daemon does not hold, ... AWS profile, joins it [-with the product on,-] and [-that harness's daemon-side model calls stay off until-] {+brings+} the [-daemon is stopped-] {+harness if the start passes admission: it copies+} and {+verifies the runner, or takes+} a [-session of that harness starts it.-] {+copy from before.+}

### E056 T #1792 26625c1da1 2026-12-26 14:34 | Install | entry 212 | pins moved 0
- lost:  | gained: 
- ... profile is refused with [-`harness_unavailable` and runs with the product off until the daemon is stopped.-] {+`harness_unavailable`.+}

### E057 C2 #1792 26625c1da1 2026-12-26 14:34 | Install | entry 213 | pins moved 0
- lost:  | gained: alone
- Behind an upgrade of Pi {+alone+} the daemon goes on ... the release that it [-started with,-] {+holds,+} also through `eidnara daemon ...

### E058 C2 #1792 26625c1da1 2026-12-26 14:34 | Install | entry 241 | pins moved 0
- lost: not not | gained: need no no
- Until then the [-daemon's model-] {+daemon refuses the+} calls [-are refused:-] {+of the models that need the key: they fold no+} history [-is not folded-] and [-statements are not sorted.-] {+sort no statements.+}

### E059 C+ #1778 34770675e8 2026-12-26 15:55 | Configuration | entry 443 | pins moved 0
- lost:  | gained: `kernel.sqlite` may not not one
- ... a foreign or corrupt [-one);-] {+one), or that store could not be opened or read (as with a `kernel.sqlite` that the daemon may not read, or one that stays locked);+} context management keeps running.

### E060 C+ #1778 34770675e8 2026-12-26 15:55 | Configuration | entry 444 | pins moved 0
- lost:  | gained: `kernel_unavailable: store_unavailable` each first second
- ... a notice naming `kernel_unavailable: [-store_unsupported`:-] {+store_unsupported`+} in the {+first case and `kernel_unavailable: store_unavailable` in the second: in the+} OpenCode TUI at once, one for each {+reason and+} plugin instance, and in ... of the turn, one {+for each reason+} per [-process.-] {+load of the plugin.+}

### E061 C2 #1778 34770675e8 2026-12-26 15:55 | Configuration | entry 446 | pins moved 0
- lost:  | gained: not
- [-The-] {+Where the store did not open, the+} daemon log, `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, or ...

### E062 C+ #1778 34770675e8 2026-12-26 15:55 | Configuration | entry 447 | pins moved 0
- lost:  | gained: `store_unsupported`
- [-Section-] {+For `store_unsupported`, section+} 5 of [`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md) describes ...

### E063 C- #1805 763569c599 2026-12-26 16:36 | What it does | entry 64 | pins moved 0
- lost: eight no | gained: 
- [-Where eight tries that begin at the same message bring no usable summary,-] {+Then+} a note takes the place of the first [-messages there-] {+ones+} and says which [-ones-] were not summarized.

### E064 D #1812 1c2dcd76f2 2026-12-26 18:02 | What it does | entry 69 | pins moved 0
- lost:  | gained: 
- [-No notice says so.-]

### E065 C- #1833 2963442015 2026-12-26 18:58 | What to look at before the first session | entry 117 | pins moved 0
- lost: two | gained: 
- Check [-these two conditions-] {+this condition+} before you join it from another session:

### E066 D #1833 2963442015 2026-12-26 18:58 | What to look at before the first session | entry 120 | pins moved 0
- lost:  | gained: 
- [-**Your terminals have different keys.**-]

### E067 D #1833 2963442015 2026-12-26 18:58 | What to look at before the first session | entry 121 | pins moved 0
- lost:  | gained: 
- [-Eidnara is off in a session whose `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, `OPENAI_API_KEY` or AWS profile is not the daemon's; one key more or one fewer counts too.-]

### E068 D #1833 2963442015 2026-12-26 18:58 | What to look at before the first session | entry 115 | pins moved 0
- lost:  | gained: 
- [-Setup turns OpenCode's own compaction off, so a long OpenCode session without summaries can fill the model's window.-]

### E069 D #1833 2963442015 2026-12-26 18:58 | What to look at before the first session | entry 122 | pins moved 0
- lost:  | gained: 
- [-Set the same keys for every terminal, in your shell's profile.-]

### E070 D #1833 2963442015 2026-12-26 18:58 | What to look at before the first session | entry 123 | pins moved 0
- lost:  | gained: 
- [-In place of AWS keys that expire set `AWS_PROFILE` to an SSO or a role profile, which the daemon renews, and leave `AWS_REGION` set.-]

### E071 T #1833 2963442015 2026-12-26 18:58 | Install | entry 211 | pins moved 0
- lost:  | gained: 
- ... running daemon does not [-hold, with the same API keys and AWS profile,-] {+hold+} joins it [-and brings the harness-] if the start passes [-admission: it copies and verifies the runner, or takes a copy from before.-] {+admission.+}

### E072 D #1833 2963442015 2026-12-26 18:58 | Install | entry 212 | pins moved 0
- lost:  | gained: 
- [-A session with other API keys or another AWS profile is refused with `harness_unavailable`.-]

### E073 C2 #1833 2963442015 2026-12-26 18:58 | Install | entry 241 | pins moved 0
- lost: no | gained: 
- ... models that need the [-key: they fold no history-] {+key,+} and [-sort-] {+the session saves+} no [-statements.-] {+memories by itself.+}

### E074 C+ #1850 5a9e4c6b5e 2026-12-26 19:49 | Install | entry 250 | pins moved 0
- lost: no no | gained: `ALL_PROXY` `HTTP_PROXY` both
- The [-daemon's-] {+daemon passes the starter's network settings to the harnesses that make its+} model [-calls take no proxy-] {+calls: `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`+} and [-no company certificate from your environment (`HTTPS_PROXY`,-] `NO_PROXY`, [-`NODE_EXTRA_CA_CERTS`).-] {+in both cases, and a copy of the certificates from `NODE_EXTRA_CA_CERTS`.+}

### E075 C2 #1850 5a9e4c6b5e 2026-12-26 19:49 | Install | entry 251 | pins moved 0
- lost: only | gained: none once
- Where {+one side has a proxy or certificate setting and+} the [-provider can be reached only through one, they fail with-] {+other has none,+} the [-same effect, while-] {+OpenCode TUI or Pi says once what can follow for+} the [-harness itself goes on answering.-] {+calls.+}

### E076 C2 #1782 deaba95097 2026-12-26 22:40 | The contract release's pinned build | entry 334 | pins moved 0
- lost:  | gained: unless
- ... `store open failed` line, {+unless the daemon lost that line,+} and for a foreign ...

### E077 C2 #1782 deaba95097 2026-12-26 22:40 | Configuration | entry 446 | pins moved 0
- lost:  | gained: unless
- ... `kernel store open failed` {+line, unless the daemon lost that+} line.

### E078 T #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 297 | pins moved 0
- lost:  | gained: 
- [-It-] {+The gateway+} waits for no reader ...

### E079 T #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 331 | pins moved 0
- lost:  | gained: 
- It prints the memory's [-`object_id`-] {+`object_id`, which is its key in Find+} and {+Read, and its+} `revision`.

### E080 T #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 348 | pins moved 0
- lost:  | gained: 
- ... `object_id` and the `revision` [-of the memory's latest head, which is what-] {+that+} the `put` or `correct` ...

### E081 C+ #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 355 | pins moved 0
- lost:  | gained: 1.98
- A second [-repository-] {+repository, with Rust 1.98 or newer,+} takes both crates at ...

### E082 C2 #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 361 | pins moved 0
- lost: each | gained: 
- [-let data = std::env::temp_dir().join(format!("contract-{}", std::process::id())); // new for each run-] {+.map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))+}

### E083 T #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 362 | pins moved 0
- lost:  | gained: 
- [-std::fs::DirBuilder::new().mode(0o700).create(&data).unwrap();-] {+.find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())+}

### E084 T #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 364 | pins moved 0
- lost:  | gained: 
- let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout {+that+} cargo made {+for the git dependency+}

### E085 T #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 366 | pins moved 0
- lost:  | gained: 
- ... "the revision of your [-host").unwrap();-] {+host");+}

### E086 C2 #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 368 | pins moved 0
- lost:  | gained: not
- provider.stop().unwrap(); {+// a daemon that did not stop keeps its data root+}

### E087 C- #1825 02593dbeed 2026-12-27 00:56 | The contract release's pinned build | entry 372 | pins moved 0
- lost: `ThroughClient` `ThroughProgram` | gained: 
- A provider of your own implements [-`Provider`, and a client of yours runs through `ThroughClient` or `ThroughProgram`.-] {+`Provider`.+}

### E088 C+ #1894 fb01017546 2026-12-27 02:46 | What it does | entry 34 | pins moved 0
- lost:  | gained: `quarantine`
- After `explicit_reject` {+or `quarantine`+} no read shows the memory.

### E089 T #1894 fb01017546 2026-12-27 02:46 | What it does | entry 36 | pins moved 0
- lost:  | gained: 
- To take [-a rejection-] {+that+} back, run the command ...

### E090 C+ #1895 e03533216e 2026-12-27 02:46 | What it does | entry 21 | pins moved 0
- lost:  | gained: 0.80 2 2026 4
- ... the capture readings together, {+on a build of 4 December 2026 with Pi 0.80.2,+} the agent followed 66 ...

### E091 C+ #1895 e03533216e 2026-12-27 02:46 | Install | entry 255 | pins moved 0
- lost:  | gained: `~/.local/share` not
- ... the daemon log, `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, {+which is under `~/.local/share` where that variable is not set,+} or in `eidnara.log.1` beside ...

### E092 C2 #1895 e03533216e 2026-12-27 02:46 | Install | entry 256 | pins moved 0
- lost: every | gained: 
- ... created under an earlier [-baseline and discards the Memory Store's stored memories for every project.-] {+baseline.+}

### E093 T #1895 e03533216e 2026-12-27 02:46 | Configuration | entry 447 | pins moved 0
- lost:  | gained: 
- For `store_unsupported`, {+where that line ends with "the store then starts empty", the Kernel reset in+} section 5 of [`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md) [-describes backup, restore, and how to begin again with an empty store.-] {+has the steps for it.+}

### E094 C+ #1895 e03533216e 2026-12-27 02:46 | Model calls Eidnara adds | entry 466 | pins moved 0
- lost:  | gained: 2 2026 5.5
- On public evaluation [-data-] {+data, with a build of 2 December 2026 and Claude Opus 5.5 at its list price,+} the extraction [-costs-] {+cost+} about 0.05 USD per user turn [-with a large model,-] and the sorting about 0.002 USD per session.

### E095 D #1895 e03533216e 2026-12-27 02:46 | What the measurements say | entry 489 | pins moved 0
- lost:  | gained: 
- [-In a small sample of real messages most pastes had no fence.-]

### E096 T #1902 b960f4ba4e 2026-12-27 03:20 | What it does | entry 55 | pins moved 0
- lost:  | gained: 
- [-A-] {+In the memories a+} question of more than ...

### E097 C+ #1935 f487efc903 2026-12-27 08:49 | Install | entry 230 | pins moved 0
- lost:  | gained: `"allow_home_project": false` none
- ... about it once per [-process.-] {+process, and none where the user configuration sets `"allow_home_project": false`.+}

### E098 C+ #1935 f487efc903 2026-12-27 08:49 | Install | entry 233 | pins moved 0
- lost:  | gained: `false` none
- ... its file, once per [-process;-] {+process, and none where the user configuration sets it to `false`;+} a host with no ...

### E099 D #1935 f487efc903 2026-12-27 08:49 | Configuration | entry 405 | pins moved 0
- lost:  | gained: 
- [-A link whose target is missing, there or in a project, counts as no file: what it said does not hold, and memory is on unless another file turns it off.-]

### E100 T #1935 f487efc903 2026-12-27 08:49 | Configuration | entry 409 | pins moved 0
- lost:  | gained: 
- OpenCode's terminal [-says-] {+and Pi say+} so at the start, [-and so does Pi-] unless Eidnara is turned ...

### E101 C- #1869 09db2e7af0 2026-12-27 11:27 | The contract release's pinned build | entry 287 | pins moved 0
- lost: `wedged` can cannot first | gained: none not nothing one
- Where you may not open [-such a directory,-] {+the root+} or [-something else about it cannot be read,-] a [-fresh install can answer the state `wedged`: check the directories-] {+directory+} above {+it, a build of this checkout's source gives that same answer and names on standard error+} the [-root against-] {+directory that did not open; it changes+} the [-rule first.-] {+mode of none of them and writes nothing below that one.+}

### E102 C- #1869 09db2e7af0 2026-12-27 11:27 | The contract release's pinned build | entry 288 | pins moved 0
- lost: `--payload-dir` first none | gained: no
- A `start` that names no [-payload,-] {+payload answers the remediation `install_native_payload`+} under a data root that holds [-none, answers the remediation `install_native_payload`: give it the first block's `--payload-dir` with its digest.-] {+no payload.+}

### E103 C- #1869 09db2e7af0 2026-12-27 11:27 | The contract release's pinned build | entry 312 | pins moved 0
- lost: `wedged` | gained: 
- ... daemon that stays `stopping` [-or reads `wedged`-] for one that makes no progress.

### E104 C- #1945 cb695dbdf8 2026-12-27 11:28 | Install | entry 236 | pins moved 0
- lost: `eidnara setup` | gained: 
- ... that waited over seven [-days; the status names `eidnara setup`.-] {+days.+}

### E105 C2 #1949 07d1438e7f 2026-12-27 12:24 | What it does | entry 78 | pins moved 0
- lost:  | gained: every not one
- [-Eidnara's-] {+Every other+} model [-calls go through-] {+call of Eidnara's, as for a summary, is+} the [-harness's-] {+daemon's: it goes to the provider's+} own [-provider-] {+address, or for Bedrock to the one that your AWS variables name, with the credentials that the daemon was started with,+} and [-credentials.-] {+not for a session whose harness calls that provider elsewhere.+}

### E106 C2 #1915 f1adad0bb1 2026-12-27 15:27 | What it does | entry 79 | pins moved 0
- lost: no one one | gained: 
- [-No command erases one saved statement or the memory of one project: a-] {+A+} mark can take a ...

### E107 C- #1915 f1adad0bb1 2026-12-27 15:27 | Removing what Eidnara stored | entry 398 | pins moved 0
- lost: two third | gained: three
- Where `XDG_DATA_HOME` is set, the first [-two-] {+three+} are in that directory ... `TMPDIR` is set, the [-third-] {+fourth+} are there and not in `/tmp`.

### E108 C2 #1915 f1adad0bb1 2026-12-27 15:27 | What the measurements say | entry 487 | pins moved 0
- lost: no no one | gained: 
- [-It has no end date, it stays when its session is deleted, and no command erases a single one; setting-] {+Setting+} the key to false ...

### E109 C+ #1913 6ff8864a91 2026-12-27 16:42 | Supported harnesses and platform | entry 92 | pins moved 0
- lost:  | gained: `eidnara`
- {+The plugins and the `eidnara` command require+} Node.js 24.15 or [-newer is required.-] {+newer.+}

### E110 C- #1913 6ff8864a91 2026-12-27 16:42 | Install | entry 214 | pins moved 0
- lost: `false` `memory.enabled` | gained: one
- [-The daemon reads `memory.enabled` when a gateway binds, from the user configuration of the environment the daemon was started with and from the project's own, so a gateway-] {+One+} bound before [-the key was set to `false`-] {+that+} serves [-the project's memory-] {+it+} until it ends: when ...

### E111 C+ #1974 21acae13c2 2026-12-27 17:50 | Install | entry 236 | pins moved 0
- lost:  | gained: `history_summarizer.disable` `true`
- Until one is configured, {+and while `history_summarizer.disable` is `true`,+} captured turns wait in ...

### E112 C+ #1974 21acae13c2 2026-12-27 17:50 | Configuration | entry 420 | pins moved 0
- lost:  | gained: `false` no
- ... management of the context {+window; with `false` an open session gets no new summary from then on, and the+} window {+goes back when the harness starts anew+}

### E113 C2 #1976 e6695d3586 2026-12-27 17:50 | Install | entry 199 | pins moved 0
- lost:  | gained: alone none
- ... asks for the summarizer [-model.-] {+model, of which Enter alone names none.+}

### E114 C+ #1984 9c634881f0 2026-12-27 19:42 | Configuration | entry 415 | pins moved 0
- lost:  | gained: `false` either no
- ... cross-session memory as a [-whole-] {+whole; with `false` no stored memory goes to the memory reviewer either+}

### E115 T #1966 f2270200c9 2026-12-27 22:54 | What it does | entry 79 | pins moved 0
- lost:  | gained: 
- ... its text in the [-store, and deleting a session keeps the statements saved from it.-] {+store.+}

### E116 C- #1966 f2270200c9 2026-12-27 22:54 | Install | entry 184 | pins moved 0
- lost: `HOME` `XDG_DATA_HOME` `eidnara daemon stop` | gained: 
- ... let the running turn [-end,-] {+end and+} close every OpenCode and ... that `opencode attach` clients [-use, and run `eidnara daemon stop` with the `HOME` and `XDG_DATA_HOME` that the harness has.-] {+use.+}

### E117 C+ #1966 f2270200c9 2026-12-27 22:54 | Install | entry 185 | pins moved 0
- lost:  | gained: `HOME` `XDG_DATA_HOME` `eidnara daemon stop`
- [-Then-] {+For an update of Pi or OpenCode, run `eidnara daemon stop` with the `HOME` and `XDG_DATA_HOME` that the harness has,+} install the new release, ...

### E118 C- #1966 f2270200c9 2026-12-27 22:54 | Install | entry 188 | pins moved 0
- lost: `eidnara daemon restart` not | gained: `eidnara daemon stop`
- [-`eidnara daemon restart` does not do it: the daemon goes on with the harness release it was started with, and where-] {+Where+} the new build does not know [-that-] {+the kept+} release, the command answers ... the old daemon runs [-on.-] {+on; run `eidnara daemon stop` then, and open the harness.+}

### E119 C- #1966 f2270200c9 2026-12-27 22:54 | Install | entry 213 | pins moved 0
- lost: `eidnara daemon restart` | gained: 
- ... release that it holds, [-also through `eidnara daemon restart`,-] until it is stopped ...

### E120 T #1966 f2270200c9 2026-12-27 22:54 | Install | entry 255 | pins moved 0
- lost:  | gained: 
- [-For the cause,-] {+To learn what failed,+} run `eidnara daemon doctor` ...

### E121 C2 #1966 f2270200c9 2026-12-27 22:54 | Install | entry 256 | pins moved 0
- lost:  | gained: all
- [-The Memory Store reset in section-] {+Section+} 5 of [`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md) [-applies to-] {+resets+} a [-store created under-] {+Memory Store from+} an earlier [-baseline.-] {+baseline: all projects' stored messages, summaries, prompts, notes and queued capture move aside; Kernel statements stay.+}

### E122 C2 #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 276 | pins moved 0
- lost: one | gained: 
- To [-replace-] {+be rid of+} a build [-that ran,-] {+and its memories,+} run `host stop`, see ... holds the data root [-and its memories too, or name-] {+too; the block under+} another [-one.-] {+directory's name starts on an empty root.+}

### E123 C- #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 277 | pins moved 0
- lost: `digest` `host start` | gained: 
- ... path and defines `host` [-again, and for a `host start` it sets `digest` again in that directory, as the block does.-] {+again.+}

### E124 T #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 286 | pins moved 0
- lost:  | gained: 
- ... and run `host start` {+with its arguments+} again.

### E125 T #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 307 | pins moved 0
- lost:  | gained: 
- ... and run `host start` [-with its arguments-] again before you bind: ...

### E126 T #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 333 | pins moved 0
- lost:  | gained: 
- ... stop`, run `host start` [-with its arguments-] again, and send the statement as before.

### E127 C- #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 334 | pins moved 0
- lost: `$contract/data/.eidnara-coordination/eidnara.log` `store open failed` unless | gained: 
- ... the restart has not [-helped: the daemon's log, `$contract/data/.eidnara-coordination/eidnara.log`, has the cause and the store's file in its `store open failed` line, unless the daemon lost that line, and for a foreign or damaged store the way on.-] {+helped.+}

### E128 C- #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 337 | pins moved 0
- lost: `memory.enabled` `true` | gained: `enabled` `memory` `{ "memory": { "enabled": false } }`
- Where your user configuration [-sets `memory.enabled`-] {+turns memory off, by the member `enabled` of its object `memory` set+} to `false`, {+written `{ "memory": { "enabled": false } }`,+} the statement still writes ... no result` and exits [-1 until it is run with the key set to `true` or left out.-] {+1.+}

### E129 C- #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 338 | pins moved 0
- lost: `$contract/data/.eidnara-coordination/eidnara.log` cannot | gained: `complete` `enabled` `enabled` `false` `memory.enabled` `memory` `outcome` `partial` `reference_client: the Find named no result` `scope.workspace` `unavailable` any first not one
- [-It says the same where-] {+For `reference_client:+} the [-daemon cannot-] {+Find named no result`, first+} read {+the `outcome`+} that [-configuration-] {+the client printed: at `unavailable` or `partial` run it again; at `complete`, check for `false` in the `enabled` member of `memory` in the daemon's user+} file {+or, for a mapped Bind, the project's file; a build from this checkout's source also takes `enabled` at the top level of that file, and `memory.enabled` written as one key, in any letter case, for that switch; look for `config warning` if a file could not be read+} whole and [-holds-] {+the daemon held+} no whole version of [-it: the `config warning` lines of-] {+it; and check+} the [-daemon's log, `$contract/data/.eidnara-coordination/eidnara.log`, say what is wrong-] {+query+} with {+a word from+} the [-file,-] {+seeded summary+} and the [-client finds the memory when it is run again with-] {+workspace against `scope.workspace` in+} the [-file repaired.-] {+Bind reply.+}

### E130 C+ #1966 f2270200c9 2026-12-27 22:54 | The contract release's pinned build | entry 346 | pins moved 0
- lost:  | gained: `memory_classifier` `model` must
- The `category` and [-the-] `lineage` are not blank, and [-the-] `source_kind` [-is a word the daemon takes, such as `assistant`-] {+must be `assistant`, `model`, `memory_classifier`+} or `user`.

### E131 T #1966 f2270200c9 2026-12-27 22:54 | Configuration | entry 446 | pins moved 0
- lost:  | gained: 
- Where the store did not open, the {+`kernel store open failed` line of the+} daemon log, `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, or ... found that log full, [-has-] {+names+} the [-cause in its `kernel store open failed` line,-] {+store's file and the kind of failure,+} unless the daemon lost that line.

### E132 T #1966 f2270200c9 2026-12-27 22:54 | Configuration | entry 447 | pins moved 0
- lost:  | gained: 
- ... in section 5 of [-[`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md)-] {+[`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md), which describes backup and restore too,+} has the steps for it.

### E133 T #2003 7e14c8ef89 2026-12-27 23:27 | What it does | entry 9 | pins moved 0
- lost:  | gained: 
- [-An-] {+Where the harness manages the context window itself, an+} open session keeps its ...

### E134 C2 #2003 7e14c8ef89 2026-12-27 23:27 | What it does | entry 35 | pins moved 0
- lost:  | gained: once
- ... normally kept out as [-well;-] {+well, and that session says so once;+} a memory stored for ...

### E135 T #2003 7e14c8ef89 2026-12-27 23:27 | What it does | entry 36 | pins moved 0
- lost:  | gained: 
- ... the reply to it {+or that notice+} names, then state the ...

### E136 C2 #2003 7e14c8ef89 2026-12-27 23:27 | Install | entry 184 | pins moved 0
- lost: either | gained: 
- [-To update Eidnara, Pi or OpenCode, with either harness: let-] {+Let+} the running turn [-end-] {+end,+} and close every OpenCode ...

### E137 C- #2003 7e14c8ef89 2026-12-27 23:27 | Install | entry 185 | pins moved 0
- lost: `HOME` `XDG_DATA_HOME` `eidnara daemon stop` | gained: two both
- [-For an update of Pi or OpenCode, run `eidnara daemon stop` with the `HOME` and `XDG_DATA_HOME` that the harness has, install the new release, do-] {+Do+} the steps of your harness below, {+with two harnesses those of both,+} and only then open ...

### E138 C- #2003 7e14c8ef89 2026-12-27 23:27 | Install | entry 189 | pins moved 0
- lost: `node_modules` `npm install` `package-lock.json` | gained: `eidnara-2026.12.27.2` 48
- [-For a new build of Eidnara, pack-] {+Behind an update from `eidnara-2026.12.27.2` or an older release, Eidnara also reads for memory what you typed in OpenCode as an answer to+} the [-tarballs again,-] {+agent's question+} and [-remove `node_modules`-] {+as a comment on a line,+} and [-`package-lock.json`-] {+of a session that goes on what you typed so+} in the [-install directory before `npm install`.-] {+last 48 hours.+}

### E139 C- #2003 7e14c8ef89 2026-12-27 23:27 | Install | entry 190 | pins moved 0
- lost: two two can can either no | gained: `false` `memory.auto_capture` first not
- [-Two builds can have the same version, and while either of the two is there npm can leave-] {+If+} you {+do not want that, set `memory.auto_capture` to `false` in your own file before+} the [-old packages with no error.-] {+first start behind the update.+}

### E140 C+ #2003 7e14c8ef89 2026-12-27 23:27 | Install | entry 236 | pins moved 0
- lost:  | gained: 30
- ... that waited over seven [-days.-] {+days, and over 30 days where that turn is in another project or in the other harness.+}

### E141 C2 #2003 7e14c8ef89 2026-12-27 23:27 | Turning Eidnara off | entry 378 | pins moved 0
- lost:  | gained: can
- ... in with its own [-switches.-] {+switches, so a new session can still be given what is stored.+}

### E142 C+ #2003 7e14c8ef89 2026-12-27 23:27 | Configuration | entry 430 | pins moved 0
- lost:  | gained: `pi -p` can neither
- ... run` on its own [-cannot.-] {+cannot, and neither can `pi -p`, since a script gives its prompt as well as a person does.+}

### E143 C- #2007 2f007d096e 2026-12-27 23:49 | Install | entry 197 | pins moved 0
- lost: `npm install -g @earendil-works/pi-coding-agent@1.11.0` | gained: `npm install -g @earendil-works/pi-coding-agent@1.12.0` 0 1.12
- ... verified copy of Pi [-1.10.0-] {+1.10.0, 1.11.0+} or [-1.11.0,-] {+1.12.0,+} installed with {+Pi's own installer or with+} `npm install -g [-@earendil-works/pi-coding-agent@1.11.0`-] {+@earendil-works/pi-coding-agent@1.12.0`,+} and run by Node.js 24.24.0.

### E144 C+ #2038 ea77d0edd2 2026-12-28 06:12 | What it does | entry 45 | pins moved 0
- lost:  | gained: `--harness opencode` `--harness pi` two
- ... with 1 on a [-failure.-] {+failure, and where it would have to ask which of two harnesses you mean: add `--harness opencode` or `--harness pi`.+}

### E145 C- #2038 ea77d0edd2 2026-12-28 06:12 | Supported harnesses and platform | entry 101 | pins moved 0
- lost: `$XDG_DATA_HOME/eidnara/context` `eidnara daemon stop` both one | gained: `context`
- [-To take the memory to another machine, run `eidnara daemon stop` on both, remove `$XDG_DATA_HOME/eidnara/context` there, and-] {+Then+} put a whole copy of the [-one-] {+`context` from+} here in its place, ...

### E146 C+ #2038 ea77d0edd2 2026-12-28 06:12 | Configuration | entry 417 | pins moved 0
- lost:  | gained: `false` `memory.enabled`
- ... the start of a [-session-] {+session; with `false` the stored memories still go to the models that summarize and that read your messages, to compare, and `memory.enabled` ends that too+}

### E147 C+ #2038 ea77d0edd2 2026-12-28 06:12 | Model calls Eidnara adds | entry 464 | pins moved 0
- lost:  | gained: three
- ... finds the capture queue [-drained,-] {+drained and the project's lasting statements take more than three quarters of the smallest memory block of its open sessions,+} in the background; up ...

### E148 C+ #2011 2fe2744861 2026-12-28 07:24 | Install | entry 214 | pins moved 0
- lost:  | gained: `end`
- One bound before that serves it until [-it-] {+its host ends the binding with an `end` or the gateway+} ends: when its host ...

### E149 C- #2087 33c196b292 2026-12-28 09:09 | Turning Eidnara off | entry 377 | pins moved 0
- lost: `$HOME/.config` `$XDG_CONFIG_HOME` `.jsonc` `eidnara/eidnara.json` `eidnara/eidnara.jsonc` no | gained: each one one
- Set `"enabled": false` in [-the-] {+[the+} user [-config,-] {+file](#configuration) of each harness,+} which {+is one for+} OpenCode and Pi [-share: `eidnara/eidnara.jsonc`, or `eidnara/eidnara.json` when no `.jsonc` exists, under `$XDG_CONFIG_HOME` when it is an absolute path-] {+as a rule,+} and [-`$HOME/.config` otherwise.-] {+in the daemon's where that is another one.+}

### E150 C- #2087 33c196b292 2026-12-28 09:09 | Removing what Eidnara stored | entry 399 | pins moved 0
- lost: `$XDG_CONFIG_HOME` `eidnara` `~/.config/eidnara` | gained: 
- The settings are apart, in [-`~/.config/eidnara`, or in `eidnara` under `$XDG_CONFIG_HOME`,-] {+the directory of [your user file](#configuration)+} and in the `.eidnara` directory of a project.

### E151 C- #2087 33c196b292 2026-12-28 09:09 | Configuration | entry 403 | pins moved 0
- lost: `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc` | gained: 
- The [-user configuration is `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`; its-] schema {+of the file+} is [`assets/eidnara.schema.json`](assets/eidnara.schema.json).

### E152 T #2087 33c196b292 2026-12-28 09:09 | What the measurements say | entry 480 | pins moved 0
- lost:  | gained: 
- ... answer is written into [-your-] {+the+} user [-file.-] {+file that setup finds.+}

### E153 C2 #2004 edfd2077ce 2026-12-28 10:36 | Turning Eidnara off | entry 378 | pins moved 0
- lost: can no | gained: 
- ... memory is off for [-new sessions where the running daemon accepted no earlier version-] {+a session+} of [-the file, but where it did,-] {+a harness+} that [-version stands in with its own switches, so-] {+starts beside it, and for+} a new session [-can still be given what is stored.-] {+in Pi, which reads the file anew.+}

### E154 T #2004 edfd2077ce 2026-12-28 10:36 | Configuration | entry 425 | pins moved 0
- lost:  | gained: 
- ... file, with its own [-switches.-] {+switches, for a gateway and for a directory that an OpenCode server had open before the file broke.+}

### E155 C2 #2014 7a7600ad12 2026-12-28 16:49 | Removing what Eidnara stored | entry 394 | pins moved 0
- lost: none one | gained: 
- There is no way [-back, and none to do it for one project.-] {+back.+}

### E156 C+ #1958 62bd8d0f9b 2026-12-28 19:48 | Install | entry 220 | pins moved 0
- lost:  | gained: `principal` any
- ... queued for the project {+under the same `principal`, if any,+} and due to be read.

### E157 C+ #1958 62bd8d0f9b 2026-12-28 19:48 | Install | entry 236 | pins moved 0
- lost:  | gained: `principal` none
- ... turn is in another [-project-] {+project, under another `principal`+} or {+none, or+} in the other harness.

### E158 C2 #2102 7f9c098156 2026-12-28 23:13 | Install | entry 236 | pins moved 0
- lost:  | gained: nobody
- ... in the queue, where [-a later turn can drop-] one that waited over seven [-days,-] {+days can be dropped,+} and over 30 days where [-that turn is-] {+nobody works+} in [-another project,-] {+its project and harness+} under [-another `principal` or none, or in-] the [-other harness.-] {+same `principal`, or none.+}

### E159 C+ #2216 827c7d050f 2026-12-29 01:55 | The contract release's pinned build | entry 344 | pins moved 0
- lost:  | gained: `workspace`
- The `name` identifies the memory in its [-workspace:-] {+workspace, or in the existing project that the statement names:+} another `put` under a ... name is refused with [-`operation_key_reused`.-] {+`operation_key_reused`, also where another `workspace` names the same project.+}

### E160 C+ #2138 e8a13cfd60 2026-12-29 01:55 | Removing what Eidnara stored | entry 401 | pins moved 0
- lost:  | gained: `~/.npm/_cacache` 550 five no
- ... begins to store again. {+npm's cache, `~/.npm/_cacache` where you set no other, keeps the five tarballs of the install too, about 550 MB, until you clear it.+}

### E161 C2 #2202 eba055fbc8 2026-12-29 01:56 | Removing what Eidnara stored | entry 400 | pins moved 0
- lost:  | gained: any
- What stays are the harness's own [-transcripts, which-] {+transcripts (which+} on Pi hold the folds [-too,-] {+too), any copy that a host made through the gateway's Find+} and {+Read and kept outside what you deleted, and+} your backups.

### E162 C+ #2202 eba055fbc8 2026-12-29 01:56 | Configuration | entry 430 | pins moved 0
- lost:  | gained: `--` `opencode run --attach` alone can
- ... can state a rule; {+with+} `opencode {+run --attach` give the sentence as separate words behind a bare `--` that follows the options, since OpenCode takes an option's name in it for an option, and an argument that holds a space arrives in quotation marks, so that capture can take it for a quotation and keep it for search alone; `opencode+} run` on its own [-cannot,-] {+cannot state a rule,+} and neither can `pi ...

### E163 C2 #2119 8c898affca 2026-12-29 02:08 | The contract release's pinned build | entry 349 | pins moved 0
- lost:  | gained: unless
- ... what its first send [-printed-] {+printed, unless the memory it wrote was erased since,+} and names no newer ...

### E164 C- #2237 c19dc193cc 2026-12-29 04:36 | Install | entry 197 | pins moved 0
- lost: `npm install -g @earendil-works/pi-coding-agent@1.12.0` | gained: not
- The [-daemon's-] {+daemon makes its+} own Pi model calls [-run from-] {+with+} a verified copy of Pi 1.10.0, 1.11.0 or [-1.12.0, installed with Pi's own installer or with `npm install -g @earendil-works/pi-coding-agent@1.12.0`,-] {+1.12.0+} and [-run by-] {+of+} Node.js [-24.24.0.-] {+24.24.0, and not with the Pi that you type into.+}

### E165 T #2175 41b0d4e7b5 2026-12-29 10:03 | Install | entry 189 | pins moved 0
- lost:  | gained: 
- ... in the last 48 [-hours.-] {+hours and since the last change of your own file.+}

### E166 C2 #2267 6b2eedd55f 2026-12-29 11:15 | What it does | entry 27 | pins moved 0
- lost:  | gained: can no
- ... can enter the block, {+whether it finds no room there where that can be told,+} and how its text starts.

### E167 C+ #2241 5da9ad248d 2026-12-29 12:03 | The contract release's pinned build | entry 349 | pins moved 0
- lost:  | gained: `admission_policy` `author`
- ... refused, with `not_found` or [-`operation_key_reused`.-] {+`operation_key_reused`, or with `admission_policy` where an `author` is refused as above.+}

### E168 C2 #2259 b4b24a32a6 2026-12-29 12:04 | What it does | entry 51 | pins moved 0
- lost: not | gained: 
- [-A rule marked stale-] {+Where ranked search is available it+} leaves the [-block and the tool's-] ranked [-results; for-] {+results, and+} a question of more than 16 [-words, and while ranked search is not available, the tool reads the stored rows and-] {+words+} can still return it.

### E169 T #2224 4434f3149b 2026-12-29 12:29 | What it does | entry 36 | pins moved 0
- lost:  | gained: 
- [-To-] {+Otherwise, to+} take [-that-] {+it+} back, run the command ...

### E170 C2 #2224 4434f3149b 2026-12-29 12:29 | What it does | entry 37 | pins moved 0
- lost:  | gained: can not
- [-That command is refused if-] {+Where+} the [-memory has-] {+daemon could not check this, the question carries+} no [-valid approval.-] {+such line, and the command can still be refused.+}

### E171 C2 #2272 86f0f2dbae 2026-12-29 15:51 | What it does | entry 73 | pins moved 0
- lost:  | gained: both
- [-A warning then says so-] {+Both come+} where Pi has an ...

### E172 T #2307 573a59484e 2026-12-29 16:09 | Install | entry 247 | pins moved 0
- lost:  | gained: 
- After you configure another model [-it-] {+the line+} goes at the next ...

### E173 C+ #2283 eea4d6fb04 2026-12-29 18:18 | Install | entry 220 | pins moved 0
- lost:  | gained: `opencode run` one
- ... Pi TUI or RPC {+session, a new+} session {+in OpenCode or one that you open again in its terminal, or an `opencode run` of its own that goes on with a session,+} tries text already queued ...

### E174 C+ #2283 eea4d6fb04 2026-12-29 18:18 | Model calls Eidnara adds | entry 463 | pins moved 0
- lost:  | gained: `opencode run` one
- ... the background after turns; [-Pi also tries-] queued, due text {+is also tried+} when a {+Pi+} TUI or RPC {+session, a new+} session {+in OpenCode, one that you open again in its terminal, or an `opencode run` of its own that goes on with a session+} opens | the summarizer chain

### E175 C+ #2339 4d5ba397cd 2026-12-29 21:59 | Configuration | entry 448 | pins moved 0
- lost:  | gained: 3.5 first first no
- [-In a long session a-] {+A+} whole request can be [-estimated-] {+counted+} over the model's usable [-input.-] {+input, in a long session or at a first message beside a large document; Eidnara counts by the provider's own count of the latest answered request and the text added since, and by 3.5 bytes a token and a quarter more where it has no such count, as before a first answer.+}

### E176 T #2358 4613cb4be1 2026-12-30 01:06 | Supported harnesses and platform | entry 88 | pins moved 0
- lost:  | gained: 
- | Harness | Package | [-State-] {+Tool access (Eidnara's tools in the harness) | Memory writes (the agent stores or corrects a memory) | Automatic capture | History editing+}

### E177 C+ #2358 4613cb4be1 2026-12-30 01:06 | Supported harnesses and platform | entry 89 | pins moved 0
- lost:  | gained: `compaction.enabled` `eidnara setup` `eidnara setup` `memory.auto_capture` alone never no once once
- ... 1.10.0 | `@eidnara/pi` | [-supported-] {+yes | yes: through the plugin's own tool; this build serves no write through the contract, and a later session is given such a memory by a search alone, never in the block | yes: once a summarizer model is named at `eidnara setup`; on by default (`memory.auto_capture`) | yes: once a summarizer model is named at `eidnara setup`; on by default (`compaction.enabled`)+}

### E178 C+ #2358 4613cb4be1 2026-12-30 01:06 | Supported harnesses and platform | entry 90 | pins moved 0
- lost:  | gained: `compaction.enabled` `eidnara setup` `eidnara setup` `memory.auto_capture` alone never no once once
- | OpenCode 1.19.6 | `@eidnara/opencode` | [-supported-] {+yes | yes: through the plugin's own tool; this build serves no write through the contract, and a later session is given such a memory by a search alone, never in the block | yes: once a summarizer model is named at `eidnara setup`; on by default (`memory.auto_capture`) | yes: once a summarizer model is named at `eidnara setup`; on by default (`compaction.enabled`)+}

### E179 T #2358 4613cb4be1 2026-12-30 01:06 | Repository layout | entry 500 | pins moved 0
- lost:  | gained: 
- | `packages/e2e-tests` | end-to-end suites against real harness [-processes-] {+processes, and the comparison of memory means+}

### E180 C+ #2398 4b1fc29ab2 2026-12-30 02:24 | Eidnara | entry 3 | pins moved 0
- lost:  | gained: 16000 least
- ... working inside its context [-window.-] {+window where the harness states a window of at least 16,000 tokens for the model.+}

### E181 C- #2374 2879a14464 2026-12-30 02:44 | Supported harnesses and platform | entry 89 | pins moved 0
- lost: `@earendil-works/pi-coding-agent` 1 1.8 | gained: 0 0 1.11 1.12 24.24 only
- [-|-] {+History is folded and memories are sorted only where the daemon has its own copy of+} Pi [-1.8.0-] {+1.10.0, 1.11.0+} or [-a later 1.x (`@earendil-works/pi-coding-agent`); CI tests 1.10.0-] {+1.12.0 and of Node.js 24.24.0: [Install](#install) says which sessions bring it and when setup offers to fetch it+} | `@eidnara/pi` | yes ...

### E182 C2 #2374 2879a14464 2026-12-30 02:44 | Install | entry 218 | pins moved 0
- lost:  | gained: once
- Memory {+of what you type+} is [-on.-] {+on once a summarizer model is named.+}

### E183 C+ #2374 2879a14464 2026-12-30 02:44 | Install | entry 223 | pins moved 0
- lost:  | gained: `</rules>` `<rules>`
- A list item, a quoted line, {+a rule between a pair of tag lines such as `<rules>`+} and {+`</rules>`, and+} a sentence that touches ...

### E184 C+ #2374 2879a14464 2026-12-30 02:44 | Configuration | entry 410 | pins moved 0
- lost:  | gained: `<project-memory>` `docs/DECISIONS.md` 0.80 18 19 2
- [-The-] {+[`docs/DECISIONS.md`](docs/DECISIONS.md) records what was measured: the+} defaults [-are-] {+of memory capture and of+} the [-measured configuration.-] {+`<project-memory>` block, on Pi 0.80.2 (D18, D19).+}

### E185 C+ #2374 2879a14464 2026-12-30 02:44 | Configuration | entry 416 | pins moved 0
- lost:  | gained: `eidnara_memory` `false` alone nothing one
- ... statements, with the summarizer [-chain-] {+chain; with `false` in your own file, and in [the daemon's](#configuration) where that is another one, nothing that you type from then on becomes a rule of a later session's block, since what the agent writes with `eidnara_memory` is kept for search alone.+}

### E186 C+ #2374 2879a14464 2026-12-30 02:44 | Configuration | entry 417 | pins moved 0
- lost:  | gained: `eidnara_search` unless
- ... and `memory.enabled` ends that [-too-] {+too; a rule that you typed in a session which Eidnara folds is then gone from the session behind the fold, unless the summary repeats it, and `eidnara_search` finds it+}

### E187 C+ #2374 2879a14464 2026-12-30 02:44 | Configuration | entry 420 | pins moved 0
- lost:  | gained: `eidnara_reduce` `false`
- ... when the harness starts [-anew-] {+anew; `false` then takes `eidnara_reduce` from the agent's tools too.+}

### E188 C2 #2374 2879a14464 2026-12-30 02:44 | Configuration | entry 421 | pins moved 0
- lost:  | gained: no no no one
- ... `history_summarizer.module_model` taking precedence when [-set-] {+set; while no model is named, no history is folded and no memory is taken from what you type, and the messages wait for one+}

### E189 T #2377 80032733f5 2026-12-30 06:14 | What it does | entry 84 | pins moved 0
- lost:  | gained: 
- ... Eidnara's commands answered in [-it.-] {+it, and with an answer that says it, the name that the session reads as.+}

### E190 T #2347 5a867a6f50 2026-12-30 08:43 | What it does | entry 35 | pins moved 0
- lost:  | gained: 
- ... search alone is only [-hidden.-] {+hidden, and the same words are normally kept out when the agent reports them again; to have them as a rule, state them yourself.+}

### E191 T #2350 34debc1d50 2026-12-30 14:39 | Removing what Eidnara stored | entry 398 | pins moved 0
- lost:  | gained: 
- Where {+the harness had+} `XDG_DATA_HOME` [-is set,-] {+set to an absolute path,+} the first three are ...

### E192 T #2453 b2a206dc1c 2026-12-30 16:25 | Install | entry 214 | pins moved 0
- lost:  | gained: 
- ... the gateway ends: when {+it has answered the lines+} its host [-closes-] {+wrote ahead of closing+} its input or, once the daemon is stopped, [-at its next Find or Read that calls-] {+when it finds+} the [-daemon.-] {+loss.+}

### E193 C+ #2442 473f3996b9 2026-12-30 20:46 | Configuration | entry 415 | pins moved 0
- lost:  | gained: `/eidnara-memory-mark list` `explicit_reject` `mark_stale` `quarantine` except
- ... to the memory reviewer [-either-] {+either; `/eidnara-memory-mark list` still shows you what is stored for the project where the harness has read this switch as off, and `mark_stale`, `explicit_reject` and `quarantine` still apply, except while the workspace is archived+}

### E194 C+ #2533 304486d845 2026-12-30 21:12 | What it does | entry 15 | pins moved 0
- lost:  | gained: `</rules>` `<rules>`
- ... no empty line between, {+a rule between a pair of tag lines such as `<rules>` and `</rules>`,+} or a rule put ...

### E195 C2 #2533 304486d845 2026-12-30 21:12 | Removing what Eidnara stored | entry 397 | pins moved 0
- lost:  | gained: all one
- ... most one full `eidnara.log.1`, {+one for all your data roots,+} the reports of `eidnara ...

### E196 C2 #2484 5fb8a6860f 2026-12-30 21:54 | What it does | entry 77 | pins moved 0
- lost:  | gained: not
- Text is redacted for {+the+} secrets {+that the scan knows by their shape+} before it is [-stored.-] {+stored; a key of a shape that it does not know is stored as it stands.+}

### E197 C+ #2526 ab3785125e 2026-12-31 00:34 | What it does | entry 9 | pins moved 0
- lost:  | gained: `compaction.edits` not
- Where the harness manages the context window [-itself,-] {+itself and `compaction.edits` is not set,+} an open session keeps ...

### E198 C+ #2526 ab3785125e 2026-12-31 00:34 | Supported harnesses and platform | entry 89 | pins moved 0
- lost:  | gained: `compaction.edits`
- ... is named at `eidnara [-setup`;-] {+setup`, or with `compaction.edits`;+} on by default (`compaction.enabled`)

### E199 C+ #2526 ab3785125e 2026-12-31 00:34 | Supported harnesses and platform | entry 90 | pins moved 0
- lost:  | gained: `compaction.edits`
- ... is named at `eidnara [-setup`;-] {+setup`, or with `compaction.edits`;+} on by default (`compaction.enabled`)

### E200 C+ #2526 ab3785125e 2026-12-31 00:34 | Install | entry 229 | pins moved 0
- lost:  | gained: `compaction.edits`
- When Eidnara compaction is on, {+or `compaction.edits` is set,+} its passes still reach the daemon.

### E201 C+ #2526 ab3785125e 2026-12-31 00:34 | Install | entry 237 | pins moved 0
- lost:  | gained: `compaction.edits` one without
- ... which `eidnara setup` asks [-for).-] {+for); `compaction.edits` gives you the agent's drops without one.+}

### E202 C+ #2526 ab3785125e 2026-12-31 00:34 | Configuration | entry 420 | pins moved 0
- lost:  | gained: `compaction.edits` `compaction.edits` `true` unless
- ... when the harness starts [-anew;-] {+anew (with `compaction.edits` set, a session that was folded earlier keeps its stored summaries while the messages they cover are in the window);+} `false` then takes `eidnara_reduce` from the agent's tools [-too.-] {+too, unless `compaction.edits` is `true`.+}

### E203 C2 #2540 3036ccf9f3 2026-12-31 01:00 | What it does | entry 10 | pins moved 0
- lost:  | gained: not
- ... file and document lines [-first,-] {+first (the lines that name files and changed documents, not your rules),+} then the lasting statements, ...

### E204 C- #2567 62b482c810 2026-12-31 03:17 | Configuration | entry 417 | pins moved 0
- lost: `eidnara_search` unless | gained: 
- ... and `memory.enabled` ends that [-too; a rule that you typed in a session which Eidnara folds is then gone from the session behind the fold, unless the summary repeats it, and `eidnara_search` finds it-] {+too.+}

### E205 T #2586 abd710e55c 2026-12-31 04:39 | The contract release's pinned build | entry 349 | pins moved 0
- lost:  | gained: 
- ... first send printed, unless {+an erase has replaced+} the [-memory-] {+text+} it wrote [-was erased-] since, and names no ...

### E206 T #2586 abd710e55c 2026-12-31 04:39 | Deleting what is stored of one Pi session | entry 394 | pins moved 0
- lost:  | gained: 
- [-There is no way-] {+No command brings it back; an older copy of the store does, if you put it+} back.

### E207 C2 #2554 3e3647d13c 2026-12-31 05:06 | What it does | entry 54 | pins moved 0
- lost:  | gained: not
- ... its block and capture [-use.-] {+use; while the deletion of a session is not confirmed, its search and its read answer from the project that the deletion's note names.+}

### E208 C+ #2591 0193cd9012 2026-12-31 08:35 | Supported harnesses and platform | entry 89 | pins moved 0
- lost:  | gained: `eidnara_search` `false` `memory.enabled` alone no not
- ... it | `@eidnara/pi` | [-yes-] {+yes: with memory off, `eidnara_search` answers the session's summaries alone+} | yes: through the ... alone, never in the [-block-] {+block; it has no key of its own: the harness's own tool switch takes the tool away, and with `memory.enabled` at `false` in your own file the tool is not offered+} | yes: once a ...

### E209 C+ #2591 0193cd9012 2026-12-31 08:35 | Supported harnesses and platform | entry 90 | pins moved 0
- lost:  | gained: `eidnara_search` `false` `memory.enabled` alone no not
- | OpenCode 1.19.6 | `@eidnara/opencode` | [-yes-] {+yes: with memory off, `eidnara_search` answers the session's summaries alone+} | yes: through the ... alone, never in the [-block-] {+block; it has no key of its own: the harness's own tool switch takes the tool away, and with `memory.enabled` at `false` in your own file the tool is not offered+} | yes: once a ...

### E210 C+ #2591 0193cd9012 2026-12-31 08:35 | Configuration | entry 415 | pins moved 0
- lost:  | gained: `eidnara_memory` `memory.auto_capture`
- ... to the memory reviewer [-either;-] {+either, and in your own file it takes `eidnara_memory` from the agent's tools; a long session is still summarized by the summarizer model and kept with its history, as under `memory.auto_capture`;+} `/eidnara-memory-mark list` still shows ...

### E211 T #2576 0826bd0a30 2026-12-31 09:02 | Install | entry 220 | pins moved 0
- lost:  | gained: 
- ... queued for the project {+in the same harness and+} under the same `principal`, ...

### E212 T #2576 0826bd0a30 2026-12-31 09:02 | Model calls Eidnara adds | entry 463 | pins moved 0
- lost:  | gained: 
- ... turns; queued, due text {+of the same harness+} is also tried when ...

### E213 C2 #2608 e8621cede6 2026-12-31 11:13 | What it does | entry 29 | pins moved 0
- lost: both | gained: each
- [-Both cover-] {+Each covers+} one read of the ...

### E214 C+ #2604 a90cd67be2 2026-12-31 13:02 | What it does | entry 8 | pins moved 0
- lost:  | gained: 8 most
- ... most 4,000 tokens by [-default.-] {+default, and at most 8 short lines more where rules that the session itself stated have changed.+}

### E215 T #2604 a90cd67be2 2026-12-31 13:02 | What it does | entry 11 | pins moved 0
- lost:  | gained: 
- ... for a notice, it [-ends with-] {+holds+} a notice that `eidnara_search` ...

### E216 C2 #2604 a90cd67be2 2026-12-31 13:02 | What it does | entry 12 | pins moved 0
- lost:  | gained: neither no
- ... raise no notice, and {+neither do rules that you stated in this session and that find no room in its share, and+} a budget too small ...

### E217 T #2621 4aef2c431f 2026-12-31 13:29 | What it does | entry 60 | pins moved 0
- lost:  | gained: 
- ... history, and the agent [-drops-] {+marks+} spent tool output with `eidnara_reduce`.

### E218 C2 #2496 4f9459afa6 2026-12-31 18:22 | Supported harnesses and platform | entry 89 | pins moved 0
- lost: no | gained: 
- ... the plugin's own tool; [-this build serves no write through the contract, and-] a later session is ...

### E219 C2 #2496 4f9459afa6 2026-12-31 18:22 | Supported harnesses and platform | entry 90 | pins moved 0
- lost: no | gained: 
- ... the plugin's own tool; [-this build serves no write through the contract, and-] a later session is ...

### E220 C+ #2646 0bf1f8daa4 2026-12-31 20:35 | Supported harnesses and platform | entry 100 | pins moved 0
- lost:  | gained: `.git` `.git` `<project-memory>` not one one one one
- ... stay in the store, {+within one data root+} no command moves [-them,-] {+them; to another data root [an export+} and {+an import](#handing-one-workspaces-memory-to-another-data-root) do, for+} a {+search and not for the `<project-memory>` block (the export needs a directory at the old path: an empty one is enough, or, where a directory above it holds a `.git`, one that holds an empty `.git` of its own), and a+} link at the old ...

### E221 T #2466 fc15120e6d 2027-01-01 01:32 | Configuration | entry 421 | pins moved 0
- lost:  | gained: 
- ... taken from what you [-type,-] {+type in OpenCode or Pi,+} and the messages wait for [-one-] {+one; a host on the portable contract takes memory with a model of its own+}

### E222 T #2666 b66f7e0dba 2027-01-01 01:33 | Supported harnesses and platform | entry 104 | pins moved 0
- lost:  | gained: 
- To take [-them-] {+the memory and what is OpenCode's+} along, close every harness, ...

### E223 C- #2666 b66f7e0dba 2027-01-01 01:33 | Install | entry 216 | pins moved 0
- lost: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final` `same` each one | gained: `PORTABLE_ISOLATION_DAEMON=build` 1
- ... runs six isolation cases [-against the gateway and a daemon-] (two users, two overlapping ... revoked membership and identical [-names), with each answer that is not the one isolation requires, less those that-] {+names) against+} the [-run's tables mark `same` by-] {+gateway and+} a [-sentence-] {+fixture daemon+} of the [-contract, held-] {+test's own; with `PORTABLE_ISOLATION_DAEMON=build`+} in [-a [registry](crates/daemon/tests/portable_isolation/findings.tsv): `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final`.-] {+the environment, against the checkout's own debug build, where some probes of case 1 do not run.+}

### E224 C2 #2674 99528c8245 2027-01-01 02:58 | Configuration | entry 417 | pins moved 0
- lost:  | gained: none
- ... a session; with `false` {+a session has none from+} the {+next pass that builds the session's opening anew, and the+} stored memories still go ...

### E225 R #2686 078214acb3 2027-01-01 04:37 | What it does | entry 54 | pins moved 0
- lost:  | gained: 
- ... its block and capture [-use; while the deletion of a session is not confirmed, its search and its read answer from the project that the deletion's note names.-] {+use.+}

### E226 C+ #2686 078214acb3 2027-01-01 04:37 | Configuration | entry 411 | pins moved 0
- lost:  | gained: `false` three alone one one
- ... of them in one [-direction.-] {+direction, as the three memory switches to `false` alone ([Turning memory off for one project](#turning-memory-off-for-one-project)).+}

### E227 C2 #2686 078214acb3 2027-01-01 04:37 | Configuration | entry 415 | pins moved 0
- lost:  | gained: may one one
- ... memory as a whole; {+a project's file may turn it off ([Turning memory off for one project](#turning-memory-off-for-one-project));+} with `false` no stored ...

### E228 C2 #2686 078214acb3 2027-01-01 04:37 | Configuration | entry 416 | pins moved 0
- lost:  | gained: may
- ... with the summarizer chain; {+a project's file may turn it off;+} with `false` in your ...

### E229 C+ #2673 1483604872 2027-01-01 05:05 | The contract release's pinned build | entry 373 | pins moved 0
- lost:  | gained: `memory`
- ... with a scan bound {+on `memory`+} hold a provider to ...

### E230 C+ #2696 70a197c891 2027-01-01 06:22 | Install | entry 147 | pins moved 0
- lost:  | gained: `cc` `gcc`
- ... [Bun](https://bun.sh) 1.3.14, Node.js 24.24, {+`npm`,+} and [-`npm`.-] {+a C compiler that answers to the name `cc`, with its linker, as `gcc` with binutils, which Rust needs to link.+}

### E231 T #2696 70a197c891 2027-01-01 06:22 | Install | entry 165 | pins moved 0
- lost:  | gained: 
- ... the absolute path of [-`dist-tarballs`.-] {+`dist-tarballs`, or of the directory into which you loaded the packages.+}

### E232 C- #2696 70a197c891 2027-01-01 06:22 | The contract release's pinned build | entry 370 | pins moved 0
- lost: `not_served` | gained: 
- ... the 6 that the [-manifest's `not_served`-] {+tag's manifest+} lists.

### E233 C2 #2696 70a197c891 2027-01-01 06:22 | Removing what Eidnara stored | entry 401 | pins moved 0
- lost:  | gained: once
- [-While the plugin is on,-] {+Delete+} the [-next session begins to store again.-] {+copy once your sessions open: it holds what you cleared.+} npm's cache, `~/.npm/_cacache` where ...

### E234 C2 #2699 572a356b7b 2027-01-01 07:44 | Install | entry 216 | pins moved 0
- lost: not | gained: every
- ... checkout's own debug build, [-where some probes-] {+which runs every probe+} of case [-1 do not run.-] {+1.+}

### E235 C2 #2707 c3d6bb2bfd 2027-01-01 08:17 | The contract release's pinned build | entry 275 | pins moved 0
- lost:  | gained: one
- A [-failed unpack-] {+block that stops ahead of its last step+} can leave that directory [-with-] {+behind: where it holds+} no [-`data` in it:-] {+`data`, or an empty one,+} remove it and run the block [-again.-] {+again from the checkout's root.+}

### E236 T #2497 5da5575cfe 2027-01-01 11:41 | What it does | entry 24 | pins moved 0
- lost:  | gained: 
- A [-Pi-] session's project is the ... directory outside a repository, {+in Pi+} and [-an OpenCode session's project is the directory OpenCode reports for it.-] {+in OpenCode.+}

### E237 D #2497 5da5575cfe 2027-01-01 11:41 | What it does | entry 53 | pins moved 0
- lost:  | gained: 
- [-On Pi the tool searches the session's project, the one its block and capture use.-]

### E238 T #2497 5da5575cfe 2027-01-01 11:41 | What it does | entry 54 | pins moved 0
- lost:  | gained: 
- On {+Pi and on+} OpenCode [-it-] {+the tool+} searches the project of ... that directory outside a [-repository, while the block and capture use the directory itself, so a session started below a checkout's root searches another project than its block and capture use.-] {+repository.+}

### E239 C2 #2723 ff93607a8e 2027-01-01 12:21 | Supported harnesses and platform | entry 100 | pins moved 0
- lost: no one | gained: 
- ... stay in the store, [-within one data root no command moves them; to another data root-] {+and+} [an export and an import](#handing-one-workspaces-memory-to-another-data-root) [-do,-] {+bring them to the new folder,+} for a search and ...

### E240 C2 #2723 ff93607a8e 2027-01-01 12:21 | Erasing one memory | entry 394 | pins moved 0
- lost:  | gained: one
- No command brings it [-back;-] {+back but+} an {+import of a file that holds it, as [the hand-over](#handing-one-workspaces-memory-to-another-data-root) says; an+} older copy of the store [-does,-] {+does too,+} if you put it back.

### E241 C+ #2720 9f49dcd79f 2027-01-01 13:39 | What it does | entry 35 | pins moved 0
- lost:  | gained: `eidnara_memory` can
- ... search alone is only [-hidden, and-] {+hidden:+} the same words are ... out when the agent [-reports-] {+says+} them [-again;-] {+again in an answer that memory reads, and a later call of `eidnara_memory` can store them again as a new memory;+} to have them as ...

### E242 C2 #2736 6925c2742b 2027-01-01 15:16 | What it does | entry 44 | pins moved 0
- lost:  | gained: second
- ... succeeds: it sends your [-prompt,-] {+prompt with what a second model found in the project's memory behind it,+} and the agent's turn follows.

### E243 C+ #2779 13c2dbbd03 2027-01-01 20:37 | Supported harnesses and platform | entry 100 | pins moved 0
- lost:  | gained: `workspace archive` first may not
- ... empty `.git` of its [-own),-] {+own;+} and {+it needs that path archived first, by `workspace archive`; where you may not make it, as under another person's home, write the file on the old machine), and+} a link at the ...

### E244 C+ #2789 9a579082b3 2027-01-01 22:34 | Supported harnesses and platform | entry 89 | pins moved 0
- lost: never | gained: `compaction.edits` `compaction.enabled` `eidnara_memory` `eidnara_note` `eidnara_reduce` `eidnara_search` `todowrite` can either first no no no not not
- ... | `@eidnara/pi` | yes: {+`eidnara_search`, `eidnara_memory`, `eidnara_note`, `todowrite` where no other extension has a tool of that name, and `eidnara_reduce` where `compaction.enabled` is on and a summarizer model is named and not turned off, or+} with {+`compaction.edits`; with+} memory off, `eidnara_search` answers ... tool; a later session [-is given-] {+gets+} such a memory by a search [-alone, never-] {+or by its id; it has no line of its own+} in the [-block;-] {+block, and the line of a rule that+} it {+contests can quote a part of it; the tool changes no rule of yours that memory capture had approved for the block, and a memory that capture recorded and keeps for search alone it does not rewrite either; it+} has no key of ... not offered | yes: {+what you and the agent say waits in Eidnara's store from the first message, up to the bound of its queue, and is read into memory+} once a summarizer model ...

### E245 C+ #2789 9a579082b3 2027-01-01 22:34 | Supported harnesses and platform | entry 90 | pins moved 0
- lost: never | gained: `compaction.edits` `compaction.enabled` `eidnara_memory` `eidnara_note` `eidnara_reduce` `eidnara_search` can either first no no not not
- | OpenCode 1.19.6 | `@eidnara/opencode` | yes: {+`eidnara_search`, `eidnara_memory`, `eidnara_note`, and `eidnara_reduce` where `compaction.enabled` is on and a summarizer model is named and not turned off, or+} with {+`compaction.edits`; with+} memory off, `eidnara_search` answers ... tool; a later session [-is given-] {+gets+} such a memory by a search [-alone, never-] {+or by its id; it has no line of its own+} in the [-block;-] {+block, and the line of a rule that+} it {+contests can quote a part of it; the tool changes no rule of yours that memory capture had approved for the block, and a memory that capture recorded and keeps for search alone it does not rewrite either; it+} has no key of ... not offered | yes: {+what you and the agent say waits in Eidnara's store from the first message, up to the bound of its queue, and is read into memory+} once a summarizer model ...

### E246 T #2789 9a579082b3 2027-01-01 22:34 | Install | entry 218 | pins moved 0
- lost:  | gained: 
- ... a summarizer model is [-named.-] {+named; until then what is said waits in Eidnara's store.+}

### E247 C+ #2782 5f3d5bc5f2 2027-01-01 22:36 | Removing what Eidnara stored | entry 397 | pins moved 0
- lost: all one | gained: `.local/share` `data-home-` 16 two each none
- ... at most one full [-`eidnara.log.1`, one-] {+`eidnara.log.1` of the launches whose data home is the `.local/share` of the login's own home, or that have none, and beside them a directory `data-home-` and 16 hexadecimal digits with the same two files+} for [-all your-] {+each other+} data [-roots,-] {+home of a launch,+} the reports of `eidnara ...

### E248 C+ #2782 5f3d5bc5f2 2027-01-01 22:36 | Removing what Eidnara stored | entry 398 | pins moved 0
- lost:  | gained: `EIDNARA_LOG_PATH` `eidnara-` 16 only
- ... there and not in [-`/tmp`.-] {+`/tmp`; where `EIDNARA_LOG_PATH` is set, the plugins' log is the file that it names, a relative path from the directory in which the harness ran, and it is set aside at 16 MiB only where it stands below your `eidnara-` directory of the temporary directory.+}

### E249 C- #2770 85fe7f3336 2027-01-02 00:26 | What it does | entry 15 | pins moved 0
- lost: `pi @notes.txt "..."` | gained: 
- ... in a colon, a [-rule typed directly behind a file as in `pi @notes.txt "..."`, a-] sentence that touches a ...

### E250 T #2770 85fe7f3336 2027-01-02 00:26 | Install | entry 223 | pins moved 0
- lost:  | gained: 
- ... touches a code fence [-or a file that Pi puts into the prompt from its command line-] are kept for search ...

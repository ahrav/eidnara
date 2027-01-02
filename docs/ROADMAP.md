# Roadmap

## The MVP

Eidnara is ready for the long-horizon comparison (Pi alone against Pi with Eidnara, and other harnesses) when all of
these hold on `main`:

1. Memory delivery and capture are in the state the public evaluators support, with no open pull-request stack whose
   outcome would change the default configuration.
2. Every guard a kept change was measured against holds, or its accepted breach is stated in the pull request that
   landed the change and cited in `docs/DECISIONS.md`.
3. CI is green on `main` and the jobs a pull request runs pass without reruns. The weekly job that builds with the
   latest dependency versions is outside this condition (Maintenance debts).
4. A user on Linux x64 can install from release tarballs, run setup and doctor, and complete a Pi session with
   Eidnara active. The README states how.
5. An evaluation pin (a branch and a handoff note for the campaign) names the build, its configuration keys, its
   model calls, and its known limits.

## Done

- 2026-12-04: the left-out element and the standing marks are on `main` (D1).
- 2026-12-04: the incident wrappers' npm cache is on `main`; the `native addon package` job passed on its first
  attempt in both CI runs of #1259 (D4).
- 2026-12-04: the install path was run from release tarballs on a clean HOME with Pi 0.80.2, and a second session
  applied a rule the first had stated.
- The project records and their gate rule (D6).
- The capture readings are measured on the combined build and stay off (D11).
- 2026-12-04: a refused judging request is asked again in halves (D3).
- 2026-12-04: the ONNX Runtime archive comes from the project's mirror, and the payload carries its license texts
  (D8).
- 2026-12-04: the README states the install path from tarballs (D10).
- 2026-12-04: the evaluation pins `eval/w15` and `eval/w15r` and their handoff note exist (D13).
- 2026-12-12: Pi composes the system prompt, and the sections other extensions add stay in it (#1285).
- 2026-12-12: the project-documents listing stays on after its held-out grade (D19).
- 2026-12-13: the plugin runs on OpenCode 1.19.6, and `eidnara setup --harness opencode` writes a `file://` entry
  to the installed bundle (#1290).
- 2026-12-23: a fold on Pi writes no project memory into Pi's own session file (#1551). The user is told when a session
  in the home directory or a refused Kernel store runs without memory (#1545).
- 2026-12-24: the user can list the stored memories in both harnesses, and in OpenCode the answer to a memory command
  writes no row in the session (#1561, D41).
- 2026-12-24: Eidnara removes a deleted OpenCode session's Memory Store rows where its plugin is on, but not a deleted
  Pi session's rows
  (#1562), and it does not capture an OpenCode session before OpenCode has named it (#1570).
  OpenCode's memory extraction runs without sharing and without the user's MCP servers (#1566).
- 2026-12-24: a session that Eidnara does not fold keeps its first block when project memory grows, and a correction
  rebuilds that block (#1565). A long session keeps its memory block, since Eidnara's own addition is judged by
  itself (#1571).
- 2026-12-24: the daemon's model calls run on Pi 1.10.0 (#1567). Either harness may start the daemon first; model calls
  for one that joins it later can wait for the next daemon start. Setup registers the installed Pi package by its
  path, since the `@eidnara` packages are not published (#1559).
- 2026-12-24: the error of a failed Pi child run is redacted where it is shown (#1578).
- 2026-12-24: Gemini models run through the daemon on Pi 1.10.0 (#1582). In OpenCode the sidebar, the status dialog and
  the toasts work with `HTTP_PROXY` set (#1569).
- 2026-12-24: one harness process keeps one connection to the daemon (#1613), and five OpenCode and Pi processes share
  one daemon with their memory tools working (#1625). A connection file that the user names is read again when its
  daemon was replaced (#1649).
- 2026-12-24: a start checks the installed payload by its file sizes and stages nothing twice (#1623, #1615), and the
  first pass of a process has three seconds (#1623). OpenCode's plugin starts two seconds sooner (#1676).
- 2026-12-24: a session's first block survives a restart of the daemon while its memory is unchanged (#1653). Pi's
  eviction stays with the pass that was published last (#1624).
- 2026-12-24: the answers of Eidnara's commands in OpenCode are no messages of the session (#1647).
- 2026-12-24: a memory search of more than sixteen words is answered by its first sixteen (#1650).
- 2026-12-24: a model call on Pi that is refused for its temperature is asked again without it (#1635).
- 2026-12-24: setup for Pi keeps the user's choices, and setup offers a summarizer of the daemon's own providers alone
  (#1662). Doctor says whether pasted blocks can be kept (#1668), and a start names the daemon of another install
  (#1634).
- 2026-12-24: Oh My Pi is no harness of Eidnara (#1633).
- 2026-12-25: a request that runs out of its time ends alone, and the connection that it shares with others stays
  (#1706). One rule says who may use that connection, close it and wait for it (#1707).
- 2026-12-25: memory on Pi works with an OpenAI API key where there is no ChatGPT login (#1712), and `/eidnara-aug`
  stays with the provider that the configuration names (#1709).
- 2026-12-25: doctor says which Node.js runs Pi and which one the daemon needs (#1710). A citation in the records can
  name a definition in place of a line, and fails once the definition is gone (#1708).
- 2026-12-25: a rule counts from any plain paragraph of a user's message, not only from a message of one block (#1725).
- 2026-12-25: a long session keeps its beginning. What has no summary yet stays in the request, and a session that is
  long already when Eidnara meets it is summarized from its first message on (#1740, #1743, D78, D79). `/eidnara-recomp`
  is off until it can write the summaries anew without a loss.
- 2026-12-25: the status and doctor say why a session has no summary (#1741) and which directory keeps the daemon from
  starting (#1715). Behind a refusal for length in OpenCode a notice says what helps, and the next request makes room
  (#1743).
- 2026-12-25: a vendor's token, a passphrase and a database's password are masked before a message is stored (#1728,
  #1744), and an issue report goes out only after a yes that the user chooses (#1733).
- 2026-12-25: the user's configuration file may be a link (#1716), and memory is off while a configuration file gives no
  object (#1744). The daemon's own calls run on Pi 1.11.0 as well (#1720).
- 2026-12-25: a long stretch of work is summarized in parts, each ending where the text that the summarizer was shown
  ends, and the model is told when the user ran a command (#1744).
- 2026-12-25: a ranked page of `kernel.read` matches and ranks by the text that it shows, so whether a guess at a masked
  secret is right does not show in the answer (#1749).
- 2026-12-25: contract release 1 of the portable memory interface, tag `contract-release-1`, pins the build of 9e3cff10a
  (#1598).
- 2026-12-26: a user with umask 002 has a daemon, OpenCode may come from its own install script, and an upgrade of a
  harness does not stop the folding by itself (#1753, D47).
- 2026-12-26: a summary that was paid for is kept where a request commits at the same moment, no chunk ends between a
  tool call and its result, and a refused summary leaves a rest (#1755).
- 2026-12-26: the daemon serves sixteen terminals at once in place of five, and tells the next one so (#1756, D52).
- 2026-12-26: each directory of one OpenCode has its own model limits and settings (#1757).
- 2026-12-26: a text that an older build stored is masked on each road out of the daemon, and `eidnara_search` chooses,
  orders and cuts by the masked text (#1758, D77).
- 2026-12-26: a piece of a long message is scanned with the text beside it, so a secret that a cut runs through leaves
  its mark on both sides (#1762, D45).
- 2026-12-26: a full log is set aside, so each harness keeps two at most, and a line names the cause of an error (#1763).
- 2026-12-26: a note with a condition still shows it once it is ready (#1770). Eight small faults of the wrapup, the
  memory tool and the text compression are cured (#1780), and a refused data directory is named with what helps (#1781).
- 2026-12-26: a summary has a place of its own at the daemon beside sixteen terminals (#1785), and a project document that
  cannot be checked for secrets no longer takes the history and the memories out of the request (#1786).
- 2026-12-26: a return to an earlier branch of a session loses no prompt, and a summarizer run that meets its time limit
  always counts (#1787, D78).
- 2026-12-26: Pi reads at its opening what the last session left, and a shown list of memories stays out of the session
  file (#1788, D70).
- 2026-12-26: the text that Pi keeps in the place of old turns holds every summary that stands for them, and neither the
  profile nor the notes (#1790). A public issue report is made of facts, and the log masks each record at one place
  (#1791).
- 2026-12-26: Pi and OpenCode have summaries from one daemon, whichever of the two started it (#1792).
- 2026-12-26: a summary that is saved while a request is prepared no longer takes history and memory out of it, and
  long sessions of both harnesses are walked in tests (#1799).
- 2026-12-26: memory stays on in five cases in which it ended or was missing (#1805), and the prompts behind a turn that
  you stopped have it (#1806).
- 2026-12-26: a request that is too long without the daemon waits for it, 90 seconds at most (#1811), and a notice says
  when two requests in a row went out without the summaries (#1812).
- 2026-12-26: a session with other keys than the daemon has the project's memory and its tools (#1833). Where the
  history cannot be checked for secrets, the whole conversation goes out while it fits (#1834).
- 2026-12-26: the daemon's model calls take your proxy, your certificates and your Bedrock gateway (#1850).
- 2026-12-26: #1776, the cure of ticket #1678, is taken back by #1849 for what the standing check read with it. The
  numbers stand below, under "After the MVP".
- 2026-12-26: a new rule that looks like an old one is kept beside it, rules in Japanese and Chinese reach later sessions,
  and a rejected rule stays rejected in a large project (#1864). Eidnara asks the model that you named, or none (#1865).
- 2026-12-27: one message that a model does not answer no longer keeps the others from being read (#1839).
- 2026-12-27: an edited message counts, a request waits for a summary by what goes out, and one very long message is
  summarized by itself (#1885). A summary goes in the request that sees its messages moved, and OpenCode's own summary
  call takes none away (#1886).
- 2026-12-27: a rule that was quarantined stays out when it is stated again (#1894), and README names each reset (#1895).
  In OpenCode, a request that found no room no longer leaves the next one without an edited message (#1896).
- 2026-12-27: the agent searches the summaries of its session, and the history names the messages that have none (#1902).
  README says how to turn capture off and from when on it counts (#1900).
- 2026-12-27: no review and no correction undoes a mark that the user set (#1916), a setting that stands twice is told
  (#1917), and the daemon starts at the first message on a busy disk too (#1918). A summary knows which commands ran
  (#1919).
- 2026-12-27: what another plugin writes into the first prompt of an OpenCode session stays when a summary stands for that
  prompt (#1924, #1925).
- 2026-12-27: release `eidnara-2026.12.27` is cut from 9bf1e8da9. It cures the messages that a long session of
  `contract-release-1` could lose without a word.
- 2026-12-27: a subagent of OpenCode has the project's rules (#1933), and the daemon keeps no second copy of what was said
  (#1934).
- 2026-12-27: capture that you turn off ends in open sessions too (#1935). The status counts what waits to be read, and
  `/eidnara-memory-mark drop-waiting` drops it (#1945).
- 2026-12-27: a session that calls its provider through a gateway has nothing sent past it (#1949), and a session that
  you delete in OpenCode while the daemon is off is deleted once it runs again (#1950).
- 2026-12-27: release `eidnara-2026.12.27.2` is cut from 56769b1cb. A session that calls its provider through a gateway
  has nothing sent past it (#1949, #1959).
- 2026-12-27: `history_summarizer.disable` ends each model call of the daemon (#1974, #1978), the prompt behind
  `/eidnara-aug` stands on no command line (#1975), setup names no summarizer by Enter alone (#1976), and a no at the root
  of a checkout holds below it (#1982).
- 2026-12-27: each review rests while memory is off (#1984). A session without a daemon or without summaries says why and
  what helps (#1972, #1983), and a start reads its large files once (#1979).
- 2026-12-27: what a user types as an answer or as a comment on a line is read for memory, and what a plugin or a program
  wrote is not (#1995). An undone plan leaves with its turn, and a rejected rule stays away behind a reset (#1996, #1998).
- 2026-12-27: the first start on a slow disk goes on behind its minute (#1997), an old daemon that still runs is named
  (#1999), a daemon at rest no longer reads 575 MB every thirty seconds (#2001), and a project's file can only tighten how
  older text is shortened (#2002). One test holds every switch that keeps text back against each caller of a model (#2003).
- 2026-12-27: a Pi from its own installer has summaries (#2007).
- 2026-12-28: a message that a harness hands in as it ends is stored also where the store is busy (#2015). Release
  `eidnara-2026.12.28` is cut from 6b9105fe6. In the replay of the captured conventions it brings some 5 of 100 fewer
  rules into a later session than the release before, and the cause is not found. Its page has the readings.
- 2026-12-28: what a user typed last is kept in a kill of Pi and a quit of OpenCode, a notice that comes once waits for its
  turn, memories are sorted only where they can outgrow a block, and setup and the statuses say what is so (#2038).
- 2026-12-28: release `eidnara-2026.12.28.2` is cut from 873e59cb3, and `eidnara-2026.12.28.3` from 0e915779a. A session
  that could be given no more summaries and memory says so and says why, and in most cases goes on by itself.
- 2026-12-28: the seventh release is cut from a932e6fb7. A section sign and its number stay in the agent's answers in
  OpenCode (#2180). Words of the user stay in older messages beside another plugin's marker (#2141, #2171). The memory
  list, the mark and the status say when a rule is stale (#2124). A command deletes all memory of one project and refuses
  a folder below its root (#2194). The page of each release has its readings and its known limits.

## Next, in order

1. Take the pieces that the campaign rsw-mem1 left behind (D131), the cures of faults that users have first.
2. Take the first item of the list below.
3. The next change that is worth an evaluator's run: a statement keeps the sentence ahead of it that says what it is
   about. Today "Merge nothing into it after that." reaches a later session without the name of the branch. It changes
   the extractor's prompt and the words that are stored. It is written on `draft/statement-lead` and lands only where a
   run beside `main` meets the gate of its entry D28, which stands on that branch.

## Ahead of each release

- No release is tagged unless `packages/e2e-tests/tests/installed-start.test.ts` is green with the built payload. In
  that test a harness starts the daemon from an install, as it does for a user.
- The replay of the captured conventions shows no step back (first item of the three below).

## After the MVP

### Ahead of the rest: the loss that the outside run of 2026-12-24 found

The outside run of 11 December was repeated on `main` a17fa66db with 7,167 sessions. Rules of the project that later
sessions followed, Pi alone against Pi with Eidnara: 37 and 45 of 100, where build `4c1ab0a65` had read 33 and 71. On
GPT-6.2 Sol: 36 and 43, where it had read 35 and 68. Claude Code, Codex and Pi alone read within 4 points of their first
readings. The run is exploratory: one check of its scorer missed its bound by one count, and the build and the program
that drives the runs changed at once.

The cause is one merge, #1531 of 2026-12-22, which brought the rule of #1526: a rule counted only where the whole
message was one block of text. #1725 takes it back. Three measurements
agree.

- A replay of that run's messages through 13 builds between the two, with scripted answers and a live extractor: of
  2,788 conventions, 1,585 reached a session's first request on `4c1ab0a65`, 1,515 to 1,677 on the later builds it tried up to
  #1552, 719 on #1531 and 720 to 835 on the builds it tried behind it. The extractor proposed 939 of the 1,083 lost ones; the
  store did not admit them. With #1725 two replays read 1,625 and 1,534.
- The installed product on 37 messages of real users with 54 statements that the set's labels call lasting rules, and an
  extractor that names each one word for word: 27 stand in the next session on `4c1ab0a65`, 21 on a17fa66db, and with
  #1725 the same 27 as on `4c1ab0a65`. A second reader calls 15 of the 54 lasting rules, and 9 of these arrive on each of
  the three builds.
- The stores and requests of both runs: the rule explains 643 of the net loss of 743 followed rules with Opus 5.5, and
  all 703 with GPT-6.2 Sol. Where the block held a rule, the agent followed it in 93 to 97 of 100 cases.

Behind the cure, five of the run's long chains ran again with a live agent on the build of #1725: the agent followed the
rule in 458 of 700 cases, 65.4 percent. On a17fa66db it was 38.8 percent, and on `4c1ab0a65` 72.2, the mean of four
repeats that read between 456 and 533. So the cured build reads at the lower end of that range. On 9e3cff10a, the commit
of contract release 1, the same five chains ran three times: 469 of 704, 469 of 702 and 540 of 703 cases, 70.1 percent
together. No arm without memory ran beside them, and no chain reached a summary.

No build of `main` was read by an evaluator between the two runs, so no check could show the loss. Three things follow.

1. The replay runs on each day on which the memory path changed, each week, and ahead of each release. It costs about
   5 USD. It holds a build against the mean of two replays on the build of #1725, 1,579.5 conventions, and takes a fall of
   244 for a step back. Its readings so far, all without a step back: 1,485 on be305f87a, 1,651 on a1d471f5c, 1,649 on
   2c9e4a7f7, 1,572 on 34f2169d2, 1,593 on 1dce6a2cc, and 1,669 on 9e3cff10a, the commit of contract release 1. The changes of #1787 and #1788 read 1,582. With
   #1776 in the tree the replay read 1,461, 1,688 and 1,461 on that change's own branch and 1,483, 1,427 and 1,606 on
   `main` at 34770675e, a mean of 1,521. By a rule that was written ahead of the readings of `main` it was reverted. Behind
   the revert, 4ecec05ee read 1,685 and 1,518, and 9bf1e8da9, the commit of `eidnara-2026.12.27`, 1,572 and 1,665.
   It reads the first request of a session in Pi. A loss that begins behind that request, or in OpenCode alone, does not
   show in it, and tests of their own have to hold these.
2. A change to capture, approval or the memory block states the count over the 37 messages before and after.
   `packages/e2e-tests/release-checks/rules-that-arrive.ts` makes it. The messages and their labels stay outside the
   repository. On 29 December it read 26 of the 54 on `eidnara-2026.12.27` and the same on dceebcec97de; the readings of 27
   above come from another program.
3. A change that admits more is checked with a store that fills the block, at 4,000 and at 1,350 tokens, for the rows that
   it pushes out. Which rows those are is a rule of the daemon's: work in progress first, then the last statement of the
   order (`a_statement_that_comes_into_a_full_block_costs_work_and_then_the_last_statement` in
   `crates/daemon/src/m0_compose.rs`). `/eidnara-memory-mark list` names those of a project's memories that find no
   room.

### First: findings of the outside run of 2026-12-12

An outside run on `4c1ab0a65` held 21,174 Pi, Claude Code and Codex sessions over multi-day projects, with Opus 5.5
and GPT-6.2 Sol. Its findings come first, in the order the maintainer would take them.

1. Standing statements after a long pasted block: a first message of 1,700 to 2,600 characters whose two rules
   follow a pasted issue had them followed later in 0 to 12 of 44 cells, against 33 to 44 of 44 when the message is
   shorter or the rules come first. Claude Code followed them in 37 to 44 of 44. The rules are captured and then
   refused at approval: in `crates/daemon/src/memory_capture.rs`, `prose_paragraphs` refuses every block of a message
   after a line that ends in a colon, and `bounds_sentences` refuses a quote that starts after the first colon of
   its own paragraph. The same reads gate the replacement of an older statement. The outside run's candidate for this
   item and for item 4 stays off `main` until its held-out guard loss has a named cause (D20).
2. Remarks about one piece of work stored as standing rules: over 48 sessions the block grew from about 5,400 to
   12,300 characters, and a blind judge rated 869 of 1,008 sampled entries as finished, other or obsolete work.
3. Time to first request: its median was 1.60 s with Eidnara against 0.27 s for Pi alone, and time to first token
   4.09 s against 2.63 s on Opus. Some first passes on a cold daemon decline with a module-transport deadline and
   carry no block. Each turn's first `memory.capture.next` held the session's serial lane in the module transport
   while the daemon published frozen capture plans, and the pass's discovery read waited behind it inside its
   1,000 ms budget. Capture calls have a lane of their own now (D70), which removes the wait but can deliver a
   statement published on that call one turn later; publishing frozen plans at the end of a turn would keep delivered
   content as it was. The medians are from before that. A sum of the warm path's per-operation costs, an estimate and
   not a measurement, is about 0.1 ms, so nearly all of the 1.33 s difference is waiting. #1298 waits for a narrowed
   design (D21).
4. A store shared by several people: one person's hand-off rule reached another person's work in 537 of 1,830
   cells, against 53 for Claude Code. A statement carries no speaker scope unless its
   session names a principal.
5. Recall of the agent's own earlier answers: 3 of 24 judge points with Eidnara against 14 of 24 for Pi alone.
6. A speed reading of the Pi plugin's prompt observation when its cached record is invalidated by a compaction, a
   context edit or a branch change (#1285, limits).

### Then: the long-project evaluator's failing probes

In the order the maintainer would take them. Counts are failing probes on the held-out side of the long-project
evaluator, of 1,268 failing among 3,709 at the default budget with the build of D1 as measured before its review (the
long-project evaluation of 2026-12-04; `docs/DECISIONS.md` says where the reports are); items without a count are
unsized.

1. Capture of a pasted log with its lead-in sentence: 536 probes have no stored row. Taken by #1266 (D16).
2. Tokens per block row: the `mem_<32 hex>` handle costs 23 tokens a row, a third of the block (the long-project
   evaluation of 2026-12-04); 99 probes fail with their row out at the budget.
3. Changed statements: 104 failing probes of that type, of which 33 are applied wrongly (30 before the element and
   the marks). A mark that follows a replacement and the session review (#1251) both act here.
4. Statements stored in a search-only kind: 173 failing probes across the probe types, 78 of them natural standing
   statements. Capture of standing statements in lists and structured messages is one lead for that subset: the
   capture readings raise standing statements delivered by 26 points on their loop set (D5) and, on another build,
   lose 7.6 points of typed rules followed in long histories (D11). The next loop starts from their review
   findings.
5. The daemon's guidance text on Pi (D9): unsized; its probes can run on stores that are already fed.
6. The history fold: 12 failing probes; it needs harder evaluation items before a loop can size it.

### Not built until somebody can say how often it happens: summaries set aside in place of deleted

Where a user takes back OpenCode's or Pi's own compaction, the agent can go on with the harness's summary in place of
the messages ahead of it. In Pi a return to a branch can make the summarizer read its turns again. A cure of the first
removed the summaries on the word of the plugin and did not land, since it could remove good ones. The loss is mild, and
`/fork` is a way out. Nothing counts how often either happens. The next form sets summaries aside where they are deleted
today, and brings them back without a model call. It adds no table and no column, since the store opens no file of
another schema (`crates/storage/AGENTS.md`). Any form has to pass these:

1. A relative `OPENCODE_DB`, or the database of another OpenCode channel, changes nothing.
2. An id that the decoder made up is not taken for one of the harness.
3. Nothing is moved ahead of the checks of the request's window.
4. An emergency refold does not act a second time on what the request said once.
5. No answer behind a full recut names an origin that is gone.
6. A history that a state sync brought counts as one of unknown origin.
7. OpenCode's own summary call shows a part of the session. It neither chooses nor removes a set by what it leaves out.
8. A set comes back only over the same messages in the same order, each unchanged and none between them that is new. Its
   two ends do not show that.
9. A late summary, or a late request of another terminal, does not act on the set that took the place.

### To be measured first: the user's last words, before a model has read them

A rule in the last message of a session waits in the daemon's queue, word for word, until a model has read it. The
next session's block says nothing of it until then. It could hold the sentences themselves, at most some 400 tokens,
under a heading that says that no model has sorted them yet and that they can hold a task which is done.

- Whom it serves: users whose key the daemon does not have, as behind a sign-in of Pi; `pi -p`, scripts and containers
  that end with the harness; users whose summarizer fails for days; and users who have named no summarizer, for whom
  Eidnara keeps no statement today.
- What it may show: sentences that pass the block's own test of place and form, which needs no model. Nothing of a
  session that is open, of the same session when it is resumed, of a deleted one, of one with capture off, or of one
  with other keys than the daemon's (D51).
- The measure comes ahead of the form: some forty short sessions with a live agent, in which the unread message is a
  task that is done and the next prompt is about something else. One agent that begins that task again is too many.
  Beside it stands how many rules of last messages reach the next session's first request, with it and without.

## Maintenance debts

- No CI job runs clippy for aarch64, so a lint error on that target reached `main` and was fixed by #1299. A
  cross-target job needs a change to `.github/workflows/ci.yml`.
- The docs of the copy-in prefetch in `crates/shm-transport/src/lease.rs` leave out that it runs on x86_64 outside
  Miri alone.
- One OpenCode 1.18.22 turn with Opus 5.5 thinking failed with "Invalid `signature` in `thinking` block" after the
  plugin rewrote earlier message content. A rewrite ahead of a signed thinking block fails the turn on both harnesses.
  The first fix grew to 62 files over seven rounds and stopped; the next starts from a written design of one guard
  at each host's publication point, read by a reader of another model family before code (revision 3, in code).
- Three changes wait on design notes after a first form was declined: a host identity fixed at install and a session
  visit token, so Pi's terminal asks and OMP dispatches; a capture pause the daemon keeps per session and firing,
  ordered by append sequence; and the daemon decides a checkout root's memory opt-out once per route and reports it,
  and the plugin reads that verdict.
- The native addon job's `OpenCode source capture reconciles against the SQL reader > accounts every expected unit of
  the R1 mix` failed once on #1400 with two units unclassified and passed on a rerun.
- Test files hold 54 literals in the shapes secret scanners match (AWS key IDs, an age key, Slack tokens) as
  redaction fixtures; building them by concatenation keeps scanners quiet.
- Two OpenCode plugin tests fail under load and pass on a rerun: `promptSyncWithModelSuggestionRetry > timeout path
  leaves no live timers behind`, and `EidnaraRpcClient > stops sending RPC calls to a cached port once the server's
  process exits` (#1285's native addon job).
- Two daemon tests failed once on 2026-12-14 and passed on a rerun or in the other toolchain's job, each in a file
  the pull request left alone: `query_route_handler`'s
  `an_artifact_fault_during_inference_is_embedding_failed_and_the_lane_is_disabled_after` read the lane not ready
  where it expects a fused failure (#1293), and `source_recovery_tests`'s
  `a_normal_path_source_outage_below_the_window_cap_advances_nothing_then_folds` found the summarizer idle with no
  recorded failure (#1291).
- The history summarizer folded a session at 1,000 tokens of use on a 1,000,000-token context window after a
  790-message pass, a model call and a history rewrite that no budget asked for. The witness test is on the branch
  `draft/fold-witness` (#1292), and its twin at the block cap passes.
- The named-files git reader is one shared thread with an unbounded repository open: a read that blocks through a
  gitfile pointer, `commondir`, or `objects/info/alternates` reaching a pipe holds it for every project root until
  the daemon restarts (`crates/daemon/src/named_files/changes.rs`, test
  `a_repository_that_blocks_the_reader_costs_a_pass_its_wait`).
- `confined_path::open_beneath` calls `openat2` with no fallback, so features that sample files through it are
  absent on a kernel or seccomp profile that refuses that call.

- Line citations in `docs/properties/` conflict on every merge of two branches that touch the same source file. A
  citation by symbol name would remove that cost.
- OpenCode's plugin package declares an open-ended peer range for `@opentui`, so every fresh OpenCode start in a test
  installs whatever the registry serves that day.
- The packages are not on the npm registry (D10).
- The scheduled CI job that builds with the latest dependency versions has failed on its weekly runs since
  2026-09-28. On 2026-11-30 the cause was `napi-derive`, which did not compile against the latest `syn`:
  `napi-derive-backend` had moved to `syn` 3 within 6.1. `packages/shm-native/Cargo.toml` now holds that crate at
  6.1.3. The entry goes when the job has passed.
- The payload package ships no third-party notices for the Rust crates linked into `eidnara-host` and the addon.
  Generating them is a blocker for publishing the packages (D10).
- The daemon bounds its log at a start alone: what one daemon writes until its end has no bound.
- `eidnara daemon start` reports `harness_unavailable` without the reason when the credential source does not
  resolve.
- One case of the delivery campaign in the `native addon package` job (C1.S5) failed once on #1260 with
  `connection file snapshot deadline expired`. The job passed on the branch's later heads.
- The test `a_cancelled_submission_keeps_its_reservation_until_its_work_finishes` keeps two short fixed waits
  before its commit gate opens (30 ms and 100 ms against a 400 ms hold); no CI run has failed on them.
- A review flagged the HTTP client of the pinned Bun 1.3.14, which `scripts/host-inputs.ts` downloads with; the
  claim is unverified, and every download is checked against the locked SHA-256.

## What is asked for, and what stands

The request behind the portable memory interface asks for results in six groups. For each group this says what a user
has on `main` at 41390cbc6, read on 2027-01-02, and what is still missing. A pull request or an issue that is named
behind a gap was open then. The README has the limits in full.

- **Product and contract.**
  - Today: contract release 1 can be installed and built against. It has a document, shared case files, a reference
    client, a conformance suite, and a pinned build for Linux on x86-64 that finds and reads memory with no coding agent
    and no model. A build of `main` also serves version 2, with which a program writes, corrects and retires memories,
    reaches several workspaces, and hands in what its session said.
  - Missing: no contract release publishes version 2. What the product's release `eidnara-2026.12.29` stated of it is to
    hold (D147), and three case files of that release on `write` still fail on this build (#2842). Of `select`,
    `summarize` and `edit` the contract defines no request yet (#2126). There is no installation on Linux ARM64 (#2832):
    there `eidnara daemon start` and the doctor answer `unsupported_platform`, as on every other platform but x86-64
    Linux.
- **Capture and context.**
  - Today, in Pi and OpenCode: once a summarizer model is named, what you type is read into memory and a later session
    opens with your rules. A long session is summarized and goes on, where the harness states a window of at least
    16,000 tokens and, for Pi, the daemon has its own copy of Pi. Memory, capture, the block and the summaries each have
    a switch. In one setting you list the tools whose results Eidnara is not to keep.
  - Missing: some of a listed tool's results is kept all the same. A line of one that comes back word for word is
    (#2784), and so is what a later fork still shows once the tool is off the list (#2800). The model can store a memory
    of a result that Eidnara has not seen yet (#2795). Of a file that you give in Pi while `read` is listed, what stands
    behind a line `</file>` in it is kept, and the whole of one beside piped input. In OpenCode a resource of an MCP
    server, what an editor attaches to a message that opens with a slash, and the digest of a pasted picture are kept.
  - Missing too: with summaries on, nothing turns off the cuts of old tool output that Eidnara makes by itself (#2801).
    The model that writes a summary can take for your words what another extension of Pi sent.
- **Identity and isolation.**
  - Today: a host names the workspace, the person and the session. Two workspaces find and read nothing of each other's
    unless both map one project, and what was captured under a person's name is given to that name alone. A host adds a
    workspace to a binding and ends it again. Six test cases on people, teams and organizations run against a build of
    the checkout.
  - Missing: the requests of a session id can count as one person's or project's and what was typed in it as another's
    (#2749). A project's settings file that another account can write can still do more than turn something off (#2820).
    An OpenCode whose memory is off can send an earlier request's memory again where a request fails at the daemon
    (#2774).
  - Not promised: a name is no password. Two people under one login can read each other's files, and two organizations
    need a login and a data root each.
- **Host integration.**
  - Today: Pi 1.8.0 or a later 1.x and OpenCode 1.19.6 have memory, capture and summaries. Claude Code searches, reads
    and writes memory through the gateway's tools, and nothing of its sessions is captured. A host of your own can hand
    in what its session said and run the model that reads it, on its own account.
  - Missing: such a host has run here as a script of the tests alone, and a run with somebody else's host waits (#2126).
    The plugin does not load in OpenCode 2, and neither setup nor the doctor says so (#2380). A time limit that you set
    for a provider in OpenCode does not hold for Eidnara's summaries (#2792).
- **Lifecycle.**
  - Today: the release page has packages for Linux on x86-64, and setup, the doctor and the notices at a start say what
    is wrong and what helps. A memory can be erased, and a workspace's archived, restored, deleted, or written to a file
    and read elsewhere. The README says how to turn Eidnara off, take it out, update it and go back.
  - Missing: the packages are not on the npm registry. A store that another build made may not open, and nothing
    converts it. Behind a daemon that runs and does not answer, a request can wait about two seconds again and again
    (#2818).
- **Evaluation.**
  - Today: one command asks the same questions of a harness alone, with a plain keyed search and with Eidnara. The
    report of two runs of 42 questions is published. Eidnara gave 39 and then 38 right answers, the harness alone 27 and
    then 24, and the keyed search all 42.
  - Missing: a run in which Eidnara does better than the plain search, and one of daily use. A script wrote the history,
    one model answered, and the questions suit a search by whole words. Eidnara also had ranked search there, which a
    standard installation does not set up. With its own calls it took 81 to 173 percent more input tokens than Pi alone,
    and in OpenCode 29 percent more on one project and 4 percent fewer on the other. Beside memory as a whole, the
    history fold is the one feature that a run of such questions has switched by itself (D138).

## The portable memory interface

A harness that can start a program and speak its lines, or that calls tools over the Model Context Protocol in the
revision that the gateway serves (`2025-11-25`, on standard input and output), can reach Eidnara's memory through a
versioned public contract, `docs/portable-contract.md`. This section was brought up to date on 2027-01-02 with
`main` at 41390cbc6 (D24, D135, D136, D138, D140, D141, D143, D145, D147). The newest cycle of the campaign whose every
ticket has landed was then 112.

What stands:

- Contract release 1, tag `contract-release-1`: Bind, Find and Read behind a trusted gateway, with shared case files, a
  reference client, a conformance suite and a pinned build that installs.
- The gateway's tool mode on `main`, which release 1 does not have: a harness that can only call tools reaches Find and
  Read through it and, since #2080, `write` where its launch's binding takes one.
- Version 2 beside version 1 on `main`: a host adds the memory of further workspaces to a binding (`reach`) and ends a
  binding or a part of it (`end`); an answer says who can read a memory, and whom it applies to where the store
  names one; a record that is one person's own is served to a binding of that person's name alone, and the name is no
  password.
- On `main`, through a gateway outside the tool mode: one Find ranks memory together with the records that a host
  sends with it, and reports on each source apart. The pinned build of release 1 and the tool mode take no such records.
  The example `live_question` asks one question over the memory and a service that changes meanwhile, and reads each
  result again before it prints it.
- On `main`, on a version 2 binding that lists `write` and `memory`: a caller records a memory, corrects one or retires
  one. A memory recorded so is an assistant's statement: a search finds it, and Pi and OpenCode give it no line of its
  own in the block that opens a session.
- On `main`, on a version 2 binding that lists `capture`, `infer` and `memory`, through a gateway outside the tool mode:
  a host hands in what its session said, runs the model that reads it and hands the output back. What is kept is kept
  for the binding's principal alone. Where its model refused, was cancelled or failed, the host hands back the member
  `outcome` with that word in the output's place, and the build stores no record from that piece of work (#2195).
- On `main`, on a version 2 binding that lists `write`, `find` and `host_references`, through a gateway outside the tool
  mode: a host hands in a key, a revision and a few fields of a record of its own once, and a later Find under the same
  principal can name the record. The store is handed no more of the record than these.
- On `main`: a user lists tools whose results are not to be kept. In Pi, a command that the user runs with `!` counts as
  `bash` there.
- On `main`: one memory can be erased, a project's memory deleted, and a workspace's memory written to a file and read
  from it into another data root.
- On `main`: `eidnara projects` shows, from a shell, up to 256 projects of a data root with the count of memories stored
  and of captured texts that wait to be read in each. It prints no text of a memory.
- On `main`: where the memory block of a session had taken back a rule stated in it, the block can say what became of
  that rule once it has changed, also from another session.
- A test target of six cases sets two people, two overlapping teams, two organizations, a shared project, a membership
  that is revoked, and identical names against each other. The fifth case also revokes while a Find is at work, and the
  sixth also gives the same bytes two classes. It runs also on the daemon of a real build, and every probe runs there,
  5.17 only where a second system user is named for it. Two probes of a model's run show nothing there (#2819).
- A program that compares a harness alone, a lookup by key or by word, and Eidnara over the same tasks.

What `main` serves beyond that since f140f2182, at which cycle 93 closed, each with the pull request that brought it:

- The public contract and its gateway:
  - A `retire` of a host's reference names `order`, the host's count of its hand-ins up to which it retires. Without
    it the `retire` is refused with `malformed_request`, and one that is sent again or lands late takes out no newer
    hand-in (#2721).
  - A part of an `offer` may name its `source`. Where that source has another class than `durable`, the `offer` is
    refused with the new word `unsupported_use`, and no part of it is taken in (#2706).
  - The contract's document says what this build does with a host's `capture`, that a store restored from a backup is
    outside both versions, and that no answer names the store (#2711, #2734).
  - Where the daemon under a data root is of another build, the gateway's line says to close every harness of that
    build first (#2696).
- Memory in Pi and OpenCode:
  - An OpenCode session in a folder below a checkout's root has the checkout's memory, as a Pi session there has. A
    folder for which Eidnara already holds something goes on by its own key (#2497).
  - A session that is deleted in OpenCode while the plugin is loaded and switched off is deleted from the store once
    OpenCode runs with Eidnara on again over the same data (#2727).
  - With a screen and no named daemon, the first Pi that opens behind a session's deletion says so and reads nothing
    that waits until a message comes behind the notice (#2715). `/eidnara-forget` shows a person with a name no
    deleted session that another name alone noted (#2741).
  - Where a `principal` that a person wrote is not in force, or stands as a token that nothing replaced, Pi says so at
    a session's start, and the plugins' lists of warnings and `eidnara doctor` say so for both harnesses (#2676). They
    also name an `eidnara.json` that stands unread beside an `eidnara.jsonc` (#2708).
  - A memory that the agent stores again in the same category and the same words is not stored twice: the answer is
    `already stored` and names the one that stands. A memory whose words hold a value that Eidnara masks is stored at
    each call (#2720).
  - The files that a named person's message named are listed in her later sessions alone (#2732).
  - In OpenCode, an extraction that met no provider, or that OpenCode records as aborted, counts as none of the nine
    failures that give a message up (#2726, #2731).
  - The block that `/eidnara-aug` adds says in its first line that the user did not type it, nothing inside it can end
    it early, and its researcher is offered `eidnara_search` alone (#2736).
  - A run of Pi's model child is one request at the provider (#2549). The daemon's two memory reviews wait five and
    then ten seconds behind a send that the host classed as transient, and send again (#2661). An embedding job whose
    worker ended while it was queued fails with the retryable code (#2698).
  - The README's steps for turning Eidnara off, taking it out, updating it and going back, and its words on what a
    start of the daemon needs of the machine, are set to what the build does (#2696, #2707, #2692).
- Retention:
  - In Pi, the output of a script that called a listed tool is kept as little as that tool's own result. On a route
    that lists any tool, so is the output of a script whose record of calls is not complete (#2714).
  - One command, `bun packages/e2e-tests/scripts/run-retention-scan.ts`, runs sessions of Pi and of OpenCode and ends
    with 0 only where a listed tool's result stands in no file, file name or SQLite cell that Eidnara wrote below a
    session's directory, in the forms that the run lists (#2709).
- Workspaces:
  - `eidnara-host workspace import` under another workspace or project gives each memory a key of the workspace that
    receives it, the same at every import of that file there. The file's first line names its workspace, and a key
    that a host kept from before does not name the record there (#2723).
- Tests:
  - The comparison's report says which isolation probes looked for what an erase or a delete leaves, and in which
    places, and gives two numbers of disclosures. A failed isolation target leaves no gate object (#2722).
  - Two new probes of the first isolation case hold what the contract says an erase does not reach (#2699). Eleven
    probes are asked again in the deployment that the contract asks of a host. One of these askings, 5.17, runs only
    where a second system user is named, and a run of record needs one (#2729).
  - Two stores that differ in hidden records alone have to give the same answers (#2694). The test runs in shard 2 of
    the Rust tests: a pull request that changes none of those tests' inputs skips the shard, and for the campaign's
    branches the landing gate runs it on the tree that lands. One command shows a decision recorded in one harness,
    found and corrected in another behind a restart (#2704).
  - Tests, their fixtures and the shards of CI alone: #2695, #2697, #2700, #2701, #2703, #2705, #2710, #2712, #2716,
    #2717, #2718, #2719, #2724, #2725, #2730, #2733 and #2738. #2713 also names the licence of `@eidnara/shm-native`.

What `main` serves beyond that since 6925c2742, at which cycle 116 closed, each with the pull request that brought it:

- The public contract and its gateway:
  - Once a `reach` has mapped a binding, also behind the `end` of its last alias, a host states the `source` of each
    part of `assistant` that it hands in. Without it the `offer` is refused with `unsupported_use`, or answers
    `denied` where another part names an alias or a source that the binding does not list, and no part of it is taken in
    (#2742).
  - Find and Read label `outdated` work of the user's own that a later statement ended, and a statement of the user's
    that a later one replaced or made moot, where memory capture recorded the change (#2759). They read `inferred`
    before.
  - The tool mode's `memory_write` says behind `written` for whom the write is (#2745).
  - A source of a Find whose time ends behind the second read of its heads reports `partial` and no longer `complete`
    (#2756), and the time of a Find tells less of a hidden record's words (#2769).
  - The contract's document says what a host does whose budget is spent or whose model takes less than a piece, and how
    large a piece of this build can be (#2779).
  - For a client's author: the suite holds a leased piece that a client's program hands on to the one that its gateway
    sent (#2743), the README says what a pass through a program does not show (#2772), and two more shared cases stand
    as case files. Three of those files pause the store, and a provider that cannot do so fails them (#2754). The
    example `live_question` asks again where a record is gone from a full list (#2762).
- Memory in Pi and OpenCode:
  - A rejected approach that the agent stores again is stored once (#2780).
  - `/eidnara-memory-mark drop-waiting` also takes a message whose memory is written and not saved yet, so its count can
    be higher than the one in `/eidnara-status` (#2755).
  - A session that names a person lists the files that sessions under that name noted, and no others. The plugins keep a
    log for each data home that a launch names, and `eidnara doctor` prints its path (#2782).
  - With ranked search, an expired rejected approach takes no place in an answer (#2766).
  - Where two checkouts' first notes name one project at one time, one of the two is bound to it (#2751). A call on a
    session that became another person's while it ran answers with nothing that it read before (#2740).
  - In a new summary, a lift of a constraint that the daemon refused reads as unconfirmed (#2735). The summarizer is
    told which words in a user's message nobody typed, where a record shows it (#2737).
  - An agent's drop of the user's answer to the `question` tool is refused, and a drop of one result takes no other
    exchange under the same call id (#2739).
  - Where OpenCode's own configuration turns `eidnara_reduce` off for every agent, its tags leave the requests too
    (#2746).
  - Each message that the daemon writes for OpenCode has an id and a creation time, so a plugin behind Eidnara that asks
    for the two keeps the summary (#2776).
  - A summary's run ends two minutes behind the close of its session's last route, where the session has not asked
    again, and no call to sort memories begins for a project that nobody has open (#2786).
  - Pi's footer and `/session` hold what Eidnara's readings and summaries took, with the exceptions that the README
    names (#2794).
  - The memory block lists no unread document where the path of the project's root now resolves to another
    path (#2787).
  - The README's table names each tool and what waits in the store, setup's last line says what waits where no
    summarizer model is named, and the comparison's figures stand in the README (#2789).
- Retention:
  - What was withheld in a session stays withheld once no tool is listed, but for the output of a `!` line in Pi, a file
    given with a message and an answer typed into OpenCode's `question`. What only an unreadable list withheld is taken
    up again behind the repair, where the repaired list does not name its tool (#2664).
  - With `read` listed, of a file that a person gives with her message its name and its size are kept, with the limits
    that the README names (#2770). With any tool listed, a summary that Pi or OpenCode made itself is kept by its size
    alone (#2781).
  - While a tool is listed or the list cannot be read, a person is told, as a rule once in a session each, of three
    things that the list does not reach: in OpenCode the output of a shell line in a command's text and a resource of an
    MCP server named with `@`, and in Pi a file beside piped input (#2793).
  - In Pi, no script can call `eidnara_memory` or `eidnara_note` any more (#2763).
  - A captured message that no memory cites and no memory review holds ends at its 30 days, also on a home with the
    search index (#2758).
  - A text that an operator's erase or delete, or a host's `refer` or `retire`, overwrote while a reader held the Kernel
    store's log leaves that log at a later maintenance pass, with no command (#2768, #2796).
- Workspaces:
  - `eidnara-host workspace import` writes nothing where it would store a memory of the workspace without an author that
    the file gives and the daemon would store, unless `--drop-unnamed-authors` stands in the command (#2790).
  - The `workspace` commands refuse a name `project:` and a digest, as `eidnara projects` prints one for a project with
    no kept path, where no `--directory` stands beside it, and beside one each but `show` refuses another project's.
    `show --directory` prints the folder's own (#2791).
- Tests and tools:
  - `eval:compare --plan` refuses a harness, a means or a list of tools that the run of the same arguments refuses
    (#2798). The retention scan holds all its sessions to one build of its fixture (#2771).
  - Inside the Kernel's store, a stored length below zero is an error and no longer reads as 0 (#2775).
  - Tests, their fixtures and the limits of CI alone: #2747, #2748, #2750, #2752, #2753, #2757, #2764, #2765, #2767,
    #2773, #2777, #2778, #2785, #2788 and #2797.

What `main` serves beyond that since a5dcd7c42, where the list above ends, each with the pull request that brought it:

- The public contract and its gateway:
  - A Find of a principal with records of its own as a rule no longer passes over the records of others, which could use
    up a short deadline. The contract's document names the cases in which it still does. Opening a store takes longer by
    one pass over its commits (#2799).
  - A Read of a key that is hidden from the binding asks the daemon once as a rule, as that of a key never written does
    (#2823).
  - The example `resumed_task` sends again what met no ready daemon or store, and ends with the cause where its state
    file shows that the first start named another directory or data root (#2805). `reference_writer` says behind a
    `denied` that the write of an earlier start may stand (#2808).
  - Version 2 keeps again what the release `eidnara-2026.12.29` stated of its sources: a Find of `host_records` with no
    `candidates` reports `complete`, and an alias other than `host_references` can begin with `host_` (#2842).
  - The example `live_question` asks the service anew ahead of each Find that it sends again (#2831).
  - A `correct` of a record that has had 65,000 corrections is refused with `record_protected` and writes nothing. Past
    65,536 it had been answered `written`, and no caller could then read the record (#2835).
  - A result of the gateway's tool mode holds the sentences on what to do next in each of its two forms, and the
    handshake says when to search (#2803).
  - The contract's document says how long an `end` can wait on the deadlines of the lines ahead of it in this build, and
    what has no bound (#2829).
  - Where 437 to 512 people have records of their own in a project, the daemon no longer keeps a list of their scopes,
    as the wire document says, and a request that needs them looks them up anew (#2828).
  - The check of the contract's release reads the checkout that it is run in, and names it (#2822).
- Memory in Pi and OpenCode:
  - A rule typed right behind a file in Pi, as in `pi @notes.txt "..."`, reaches `eidnara_search` at most, as the README
    of the release `eidnara-2026.12.29` says (#2821).
  - The model that writes a summary is told that nobody typed what was read of a file given in Pi (#2812). A file beside
    piped input, and what stands behind a line `</file>` within one, still read as typed.
  - Behind a dropped call each other output of the same message keeps its own tag, so a drop takes the output whose
    number the agent saw. A constraint that you lifted no longer comes back by a claim on another one's lift (#2813).
  - The writer of a summary is shown the text of an OpenCode command that ran a shell line as not typed, and the line
    that you typed beside it as yours (#2814). A correction in a summary as a rule replaces the value alone (#2831).
  - Where Eidnara folds, a session that goes on at another project root is sent no rules or documents of the first
    (#2839).
  - A `/eidnara-memory-mark drop-waiting` that fails leaves each message the time at which it was typed, and a damaged
    row of another person no longer stops one (#2816).
  - Where the daemon runs and gives no answer, each harness says so, and says when it serves again. The next outage is
    told anew. OpenCode says it a second time where the requests then lose the project's memory too (#2810).
- Starting and looking after the daemon:
  - A start that finds no store says that it begins a new, empty one, with its path and what to do where a disk is not
    mounted. With `--json` it says nothing of it (#2809).
  - A data root on which no program may run is named as the cause, with what to set, and no longer "report bug" (#2807).
  - `eidnara doctor` and `eidnara setup` say where a harness loads Eidnara from another install (#2811).
  - `eidnara daemon restart` says where the terminal lacks the AWS keys that the old daemon had from its environment.
    The README says how to turn Eidnara on again (#2806).
  - The README's install line puts Eidnara's directory last on the `PATH`, so the commands of other packages in it no
    longer stand in the place of your own (#2830).
  - Where the store cannot be written, Pi and OpenCode say so at the third failed request in a row, and that the disk
    may be full or read-only (#2783). In Pi each failed request goes out without the project's memory, but for what a
    fold of an earlier version holds. In OpenCode it goes out in the form sent last, so with the memory that the session
    had: a rule that you marked or erased since still goes out, as the notice says. Where that form holds no memory or
    cannot be sent again, OpenCode's request has none either.
  - A store grows more slowly: the Kernel's change log keeps no second copy of an ordinary change (#2824).
- Retention:
  - Words that an erase or a delete took, or that a session let go with its next turn, leave the log of the store of the
    sessions at a later maintenance pass too, but for some writes that the pull request lists (#2804). A copy can still
    stand in a gap of the store's file, as `docs/portable-contract.md` says under "Deployment".
  - The words that an edit of a note replaced leave the store's record of the note at a later maintenance pass (#2838).
  - `docs/promises.md` holds one promise of the README on a page of its own: which secrets are taken out of a text
    before it is stored, and what the scan can miss (#2827). One known gap is open: a session id of a secret's shape
    (#2826).
- Tests and tools:
  - In `@eidnara/fs-observer`, a commit is told once its history has been fetched, and a poll of tags ends with an error
    where Git's list is not whole (#2802). No error repeats Git's words, which can quote a file (#2840).
  - Inside the daemon a model run belongs to the person whose route began it. No plugin and no gateway opens such a
    route today (#2819). Tests alone: #2815 and #2833.

What is in work: Eidnara on Linux ARM64 with glibc, as it runs on x86-64 (#2832); and the last roads by which two
projects or two people of one data root can meet, #2582 among them. The support matrix stands in the README since #2358,
under "Supported harnesses and platform". The comparison of record ran on 2026-12-31 in Pi 1.10.0 and on 2027-01-01 in
Pi 1.10.0 and OpenCode 1.19.6, and its report is published:
[`evaluation-2027.01.02`](https://github.com/ahrav/eidnara/releases/tag/evaluation-2027.01.02).

What waits: the contract's `select`, `summarize` and `edit`, which it names and of which it defines no request (#2126).

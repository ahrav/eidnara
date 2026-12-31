This page says what changed since `eidnara-2026.12.28.4`. If yours works for you, there is no hurry. The release is `eidnara-2026.12.29`. The steps of the update are on the page of `eidnara-2026.12.28.3`, under "How to update". Where its first step says "this release's tag", check out `eidnara-2026.12.29`. Do the steps for Pi and for OpenCode before you open either one. If you come from a release older than `eidnara-2026.12.28.4`, read the pages of the releases between first.

## The built packages

**From this release on you can install without building.** The five packages stand at the foot of this page, with `SHA256SUMS`. You need no clone, no compiler, no Rust and no Bun. You need Linux on x64 with glibc 2.28 or newer (Debian 10 and RHEL 8 have it) and kernel 4.18 or newer, `npm`, and Node.js 24.15 or newer. Alpine is not supported.

1. Load the five `.tgz` files and `SHA256SUMS` into one directory. The largest file has 377 MB, since the model for the search in memory is in it, and an install takes about 820 MB more.
2. Run `sha256sum -c SHA256SUMS` there. Each of the five lines has to end in `OK`. These digests are the only seal: the files are not signed.
3. Go on in README under "Install" at "Install the tarballs into a directory of their own". `T` in the `package.json` is the full path of your directory with the five files.

In an update this takes the place of step 1, the build; the other steps stay. Remove `node_modules` and `package-lock.json` ahead of `npm install`, as the steps say: every release has the version 0.1.0, and `npm` can leave you the old one. If your `package.json` names another directory, change all five paths.

You can build the packages yourself as before. Yours will have other digests: these are linked for the older glibc with zig 0.15.2, and they hold the licences of the libraries of others, in `LICENSE.third-party.txt` and in the `NOTICE` of `eidnara-host-linux-x64-gnu`.

## Before the first start

Your store keeps its form. In its first minutes the daemon deletes, once, an internal list of past changes; your memories stay. In a very large store that can take some seconds, and the disk needs free room for about the size of that list meanwhile. Three groups of users have something to do first.

**If messages of yours wait to be read for memory and you do not want them read, drop them before the update.** With a summarizer model named and capture on (`memory.auto_capture`, on by default), OpenCode now sends them to that model as soon as you open a session of their project: a new one, one reopened in the terminal, or an `opencode run`. Pi sends them at the opening already. `/eidnara-status` says how many wait in a project and since when. In OpenCode, type `/eidnara-memory-mark drop-waiting all`, ahead of any message there. It takes what waits in all your OpenCode projects, under the `principal` that you have set or under none. It asks first, and there is no way back.

**If messages wait and you do want them read, have them read before the update.** They wait, for example, where you named no summarizer model, or where you turned capture off later. From an hour after its start, the daemon now drops by itself what has waited too long, also with capture off: 30 days, or 7 days once you have worked in that project for an hour. Name a model or turn capture on, open the project and send a message there.

**If the path in `XDG_CONFIG_HOME` goes up with `..` from a folder that is not there, or holds a name that is not UTF-8, mend it before the steps.** The same goes for `HOME` where `XDG_CONFIG_HOME` is not set. This release reads no settings under such a path: memory and summaries are off, a warning says so, and `eidnara setup` ends with an error.

## Why to update

**In a long session, a rule that you typed there comes back after a summary has taken the place of your message.** It comes back where memory kept it and the memory block, the list of rules that Eidnara gives each session, has room. In a session summarized before the update, it comes with the next summary. Such rules take a quarter of the block at most, the newest first, and in a full block other lines give way. A rule stays out of its own session if you typed it as an answer to the agent's question, as a comment on a line, or in a message of more than 16 KiB. One that you took back with undo can still come back: mark it stale.

**In OpenCode, more of the agent's text stays as it wrote it,** such as `/§433$/` in code or a link to `#§433`. One limit remains, also inside code: a number between two section signs, or one with a sign ahead and a `$` behind, still goes where it begins the answer or has white space ahead of it.

**Two faults that could cost you memories or summaries are gone.** Deleting one project's memory could delete another's, where `--directory` had a link with `..` behind it; such a path is refused now. Two sessions with one id in two projects, as with `pi --session-id`, could cost the first its summaries. Now the first keeps them, and the second gets none and no memory block: give it an id of its own.

**What you type while Eidnara, memory or capture is off in your own settings file is no longer read into memory later.** Turn it on again by changing the file and not by removing it, and do not set the clock back in between. With capture off in a project's file alone, what you type there can still be read once that line is out. `source_capture.enabled` and `memory_reviewer.enabled`, off by default, can still store what you type while only capture is off.

**What you drop or erase leaves the store's files sooner.** After `drop-waiting` a copy stays only in rare cases. In a session that Eidnara summarizes, the words also stay in the stored history. `erase-record`, and a delete of a project's memory, now also remove a hash and the length of the text, once the command answers `done`. For a memory that you erased with an older release, run it once more.

**With `NODE_ENV` set to `test` in your shell and no `XDG_DATA_HOME`, each start now has your own store.** What such sessions stored in a temporary directory is not carried over.

**A damaged store is named at once in the daemon's log, with a remedy.** The daemon no longer tries again by itself, and a disk that was away for a moment looks the same. Check the disk first, then run `eidnara daemon restart` in a shell that has the API keys or the AWS profile that you use. If it answers `harness_unavailable`, it changed nothing: close every harness, run `eidnara daemon stop`, and open the harness again. Move no file away unless you have a whole copy of the store.

## What you lose

**Messages that waited too long to be read are dropped,** as "Before the first start" says.

**A change of your own settings file passes over what you typed before it and Eidnara had not taken in yet.** This is what you typed while the daemon did not run, or while it took nothing of a session because you call a provider at an address of your own or with another key than the daemon has. Until now the last 48 hours of it could still be read. State such a rule again. `eidnara setup` is such a change where it writes the file, and so is a backup that you restore over it. What waits already is still read.

**In Pi, a fork no longer brings what you typed ahead of the fork into its own project's memory.** The assistant's replies from ahead of it can still be read. What the daemon could not take from the first session is taken when you open that session again within 48 hours, with your settings file unchanged.

**Some sessions that you go on with in another folder get no memory block and no new summaries.** That happens where Eidnara recognizes no message of the session. A notice can say that memory takes no message there, and none names the missing summaries. Begin a new session in that folder.

**With `principal` set, the agent can no longer replace or retire a memory that is kept for the whole project,** unless the memory tool wrote it. To end such a rule, mark it stale with `/eidnara-memory-mark`: a new rule that you state stands beside the old one. Each line of the block that is for you alone now says "(for this user alone)", so a full block can hold fewer lines.

**Where a model ends without a reason that Eidnara knows, the next summary can come up to 15 minutes later.**

**The first request of a session that goes on is written to your provider's cache anew once.**

**In Pi, `/eidnara-status` needs a higher terminal,** or it writes a text with fewer figures into the session.

**If you seed memory through the gateway, a repeated `put` of the older release writes a second memory.**

## What you gain

**Pi: `/eidnara-forget` deletes what Eidnara stored of a session.** Close each other Pi that has the session open. Delete the session in Pi, then run the command in another session of the same project. It lists sessions whose file is gone, and deletes the one that you choose when you type `yes`. There is no way back, and a message of it that still waits to be read goes too. A file that you moved looks like one that you deleted, so look at the name. Memories made of the session and the agent's notes stay. The list has only sessions in which the agent has answered since this update, and none that ran with `--no-session`. For it, Eidnara now notes on your disk where each session's file is.

**Pi: summaries also with another Pi or Node.js.** Pi's summaries need a copy of Pi 1.10.0, 1.11.0 or 1.12.0 and of Node.js 24.24.0. If you never had these, you got none. Now `eidnara setup --harness pi` asks on x64 Linux whether to fetch them: 63 MB to load and 364 MB on the disk. Your own Pi and Node.js stay as they are. Enter means no. If your summaries work, you need none of it. Without a terminal, install that Pi by hand, under Node.js 24.24.0, and begin a session in it: `npm install -g @earendil-works/pi-coding-agent@1.12.0`. That takes the place of another Pi that you installed under the same Node.js.

**Pi: in a session that Eidnara cannot take in any more, `/compact` asks whether Pi is to make a summary of its own.** On a yes, Eidnara's summaries of that session are deleted once Eidnara can take it in again. Your memories stay.

**The list of memories says "no room in block" for a rule that your next session starts without,** where Eidnara can tell. `/eidnara-memory-mark show <object_id>` says where a memory came from.

**You hear of it when memory or summaries fail.** Where a message could not be read for memory, a notice names the kind of cause once: in Pi at the first failure, in OpenCode at a project's third. Where the model's answer is of no use to memory, you hear of it only when Eidnara gives the message up, after nine tries. After eight failures in a row at a summary, the session says so once.

**New setting: tools whose results Eidnara does not keep.** Name them in `retention.transient_tools` in your own file, as `["github_*"]` in OpenCode or `["mcp__github__*", "codemode"]` in Pi. Nothing tells you that an entry matches no tool. Eidnara then stores no text of their results, and makes no summary and no memory from the results themselves. Your harness and your model's provider still have them. Eidnara still keeps what the agent repeats of a result, in an answer or in a later tool call; a summary that Pi or OpenCode makes itself; in OpenCode, what you type in answer to the agent's question; and in Pi, the output of a command that you run with `!`. Where Eidnara cannot read the list or your file, it keeps no tool's result until you repair it and start your harness again. What was stored before stays.

## What still stands

What the page of `eidnara-2026.12.28.4` says under "Before the first start", "What still stands" and "What is known" holds here as well, but for these:

- A rule that you typed in a long session can come back there.
- The paragraph on `NODE_ENV`. Take it out only in the shell in which you build Eidnara: a build made there can write no log.
- For Pi there is now a command that deletes Eidnara's summaries of one session.
- What it says of the section sign in OpenCode. "Why to update" takes its place.

## What is known

**When OpenCode or Pi makes a summary of its own, Eidnara can still delete the summaries that it had made of that session,** and a search finds nothing of them then. So do not type `/compact` in OpenCode in a session that Eidnara summarizes while a short message still goes through, also where a notice names it: if the summarizer's provider is only away for a while, wait, then send a short message. A rule that you typed in the session comes back behind such a summary only with Eidnara's next one, and with `compaction.enabled` set to `false` not at all.

**Look at `/eidnara-status` before you change a key or a sign-in.** What still waits can go to the model under the new one when you open a session.

**A session left open across this update can tell you to reinstall.** Close the harness and open it again.

## Going back

**Going back to `eidnara-2026.12.28.4`.** If you set `retention.transient_tools`, take the whole `retention` block out of your file first: the older plugins refuse to start over it, and the older daemon keeps the results of those tools like any other. Then stop the daemon, and do the steps with that release's tag. Your store keeps its form. The older release can read for memory what you typed in the last 48 hours while Eidnara, memory or capture was off. If you do not want that, turn `memory_reviewer.enabled` off first if it is on, and begin new sessions. For a release older than that, read the paragraphs on going back on its page and on the pages between.

## How it was checked

The table of the checks is attached to this release. The walks in it ran on the five packages at the foot of this page: the update from `eidnara-2026.12.28.4` under an open session and the way back, both in Pi and in OpenCode, an install on a login without a compiler, and fourteen made-up users of OpenCode, of whom none got less than this page says. Every provider, key and answer of a model in these walks was made up.

**What comes back in later sessions.** In a replay with Pi over 1,077 sessions, a rule that the user had typed earlier should stand in the first request of a later session 2,788 times. This release brought 1,666, 1,500, 1,563 and 1,630 of them, a mean of 1,590. `eidnara-2026.12.28.4` brought 1,571 at the mean of six. Readings of one and the same release lie up to 222 apart, so such means show no small difference. In some 43 of 100 such places the rule is still missing.


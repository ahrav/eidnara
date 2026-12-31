`eidnara-2026.12.28.3`, the release after `eidnara-2026.12.28.2`. If you update from an earlier release, you need this page, and README at steps 1 and 7. What the releases before it cured still holds. Update if a session of yours goes on without Eidnara's summaries and memory, if you paste long texts, or if an extension of yours in Pi changes what a session sends.

## Look at these first

**A session that Eidnara can take in no more of says so now, and some of those that had stopped go on by themselves.** Until now such a session went on to its end without new summaries and memory, and nothing said it. What this update does for one that has already stopped:

| What stopped it | Behind this update |
| --- | --- |
| A message of more than 512 KiB, such as a long pasted log | it goes on by itself |
| A content filter of the provider that stopped the same part again and again | it goes on by itself, after some more tries |
| In Pi, an extension that adds a line or leaves its own note out | it goes on by itself |
| In Pi, a tool whose `details` hold a date or another value that is not plain text | it goes on by itself |
| Half of a character in a message, as where a program cut an emoji in two | it stays stopped, and the notice says what brings it back |
| In Pi, an extension that changes the session in another way | it stays stopped until you start Pi without that extension |
| A form that Eidnara does not read, more than it takes in at once, or a failure that comes again | it stays stopped. A new session has summaries and memory again, unless the same cause is in it |

"It goes on by itself" means from one of its next requests on, unless something else in it stands in the way too. A session that stays stopped keeps the summaries and memory that it had, and gets nothing new.

**Do you keep OpenCode to some providers, with `enabled_providers` or `disabled_providers`,** and is one of your summarizer models, the first or a later one, of a provider that you have switched off there? If OpenCode's configuration also has an entry under `provider` for that provider, or any entry with an address or a client library of its own, as for a local model or a gateway, Eidnara can no longer tell where that provider's models are called. Then it makes no summaries with that model for OpenCode, and nothing that you type there becomes a memory by itself. A notice says so once. `eidnara-2026.12.28.2` still did both. To have both again, name only summarizer models of providers that OpenCode lists, and set their keys in the environment. These providers then get the text and bill those keys, also for Pi, which reads the same file. If you let OpenCode list the switched-off provider instead: where its own entry names another address, Eidnara sees that and still makes no call to it. Otherwise the daemon sends the text to that provider itself, and not through a gateway that stands in another entry.

**If you come from `eidnara-2026.12.27.2` or an older release:** what you type in OpenCode as an answer to the agent's question, and as a comment on a line, is read for memory now, and so is what you typed that way in the last 48 hours of a session that goes on. If you do not want that, set `memory.auto_capture` to `false` in your own file before the first start behind the update. When you turn it on again, what was said while it was off is not read. Where `source_capture.enabled` or `memory_reviewer.enabled` is on, turn both off too.

**Is yours a gateway that Eidnara cannot see?** Where it can see that a session calls a provider at another address, or by another library, than the daemon would, the daemon makes no call to that provider for it, and says so. It cannot see a gateway that only your network knows, an `endpoint_url` or `use_fips_endpoint` in the AWS config file, a client library in OpenCode's configuration that passes over the address beside it, and a plugin of OpenCode's or an extension of Pi's that makes the calls in a way of its own. If you have one of these, or are not sure, set `history_summarizer.disable` to `true` in your own file before the first start behind the update. The daemon then makes no model call by itself, so no new summary and no new memory comes, in any folder. In OpenCode, type `/compact` when the conversation gets too long; what that takes away stands below. No notice about an address is no proof that yours is seen.

**With Amazon Bedrock, set `AWS_PROFILE` or AWS keys in the shell, one of the two, and nothing beside it.** Set `AWS_REGION` with either. Without it, and with a profile, the daemon does not start and Eidnara is off; and keys without it do not count. The profile has to be one of SSO or of a role. If yours holds plain keys or uses `credential_process`, the daemon does not start with it, so set the keys instead. Eidnara's daemon goes by `AWS_PROFILE`, and without one by the keys. Pi goes first by a sign-in that you stored with `/login`, or by `AWS_BEARER_TOKEN_BEDROCK`, then by the keys, and by `AWS_PROFILE` last. OpenCode goes by a Bedrock key that you stored in it, or by `AWS_BEARER_TOKEN_BEDROCK`, and else as the daemon does. Where your harness and the daemon differ, your text goes through another AWS account for the summaries than for your conversation. If you take the token or the stored sign-in away, your conversation too goes by what is left, and is billed there. With the token or the stored sign-in alone, Eidnara makes no summaries with a Bedrock model. When you point the same profile name at another account, close every Pi and OpenCode, run `eidnara daemon stop` and start again: until then the daemon goes on under the old account. This is so in every release up to this one.

**If you are signed in inside OpenCode or Pi and set a key in the environment as well,** as setup asks for, your conversation and the reading of your messages for memory go by what the harness has. The daemon's own calls, as for a summary, send the session's text to the provider under the key of the environment, and the provider bills them to that key and not to a subscription.

**When OpenCode or Pi makes a summary of its own, Eidnara can delete the summaries that it had made of that session.** In OpenCode that is `/compact`. In Pi it comes when the model refuses a request as too long. The harness's summary then takes their place in the conversation, and a search in memory finds nothing of the earlier summaries. They stay only where the harness keeps so many of the last turns that Eidnara's newest summary still reaches into them. Your memories stay, and so does the harness's own record of the conversation. Later parts get summaries from Eidnara again. If you want to keep them, do not type `/compact` in OpenCode in a session that Eidnara summarizes: it needs none there. The releases before do the same.

**The model that summarizes gets your text as it stands, with the secrets in it.** It gets what you and the agent wrote, and the pieces of a tool's output that it is shown. In the command, the path or the description of a call, and in what is stored, a mark stands in place of each secret that the scan knows. It knows keys by their form, and values beside a name such as password, secret or token. It does not know a password that stands alone below its name or in a column, a line `pass: ...`, or the cookie of a session, so such a value can be stored where a summary repeats it, or where you typed it. That was so in every release, and it is so in this one.

**Setup names no model when you only press Enter at the list.** Where your file names one already, Enter keeps it. If it names none, answer `Choose a summarizer model` if you want summaries. The list goes by name and not by price. A key that you pressed before a question stood there is no answer to it. If `history_summarizer.disable` is `true`, choose the answer that begins with `Keep the existing summarizer`: a model that you choose there takes that key out.

**The names of your models in `eidnara.jsonc`, with Pi.** Write each as the whole id in Pi's list. If your summarizer is `openai/gpt-5`, write it as `openai/gpt-5-2025-08-07`. Since Pi 1.11.0 the list has the long name and not the short one.

**Your proxy.** Set `HTTPS_PROXY`. With `ALL_PROXY` alone, some of Pi's calls do not use it. The daemon keeps the proxy of the harness that started it until you stop it. Where the daemon and your harness find two different user files, each goes by its own: yours says what the plugin does, the daemon's what is taken in, kept and sent to a model. Set a switch on memory, capture or summaries in both.

**`history_summarizer.disable` set to `true` ends the calls.** No new summary and no new memory comes by itself, whatever models are named beside it. What you type can still wait. So that nothing new waits, set `memory.auto_capture` to `false`.

**With Claude Haiku 4.5 as the summarizer, 40 of 246 answers were refused, about one in six. With Claude Haiku 5.5, 37 of 123, about three in ten.** You pay for a refused answer and for the next one. A refusal takes no message out of the conversation. Neither this release nor the one before it changes that prompt.

**If you do not want sessions in your home folder read.** If your file has a mistake in `output_reserve`, `host`, or one command, and also says `"allow_home_project": true`, sessions that you start in your home folder are read by the models it names, since `eidnara-2026.12.28.2`. In Pi, such a session is summarized without that key as well. In OpenCode take `allow_home_project` out; in Pi, or for both, set `history_summarizer.disable` to `true`, which ends new summaries and new memory in every folder. Or mend the mistake and take the models out. Do that before the first start.

**If an earlier release opened a box titled Eidnara Disabled or Eidnara Warning** that ended in "Fix these conflicts automatically?", and you pressed Enter, look whether opencode-dcp is still in the "plugin" list of `~/.config/opencode/opencode.json` (or `opencode.jsonc`, or the same file in your project), and whether `disabled_hooks` in `~/.config/opencode/oh-my-opencode.json` (or `oh-my-openagent.json`, or `[opencode]` in `~/.omo/omo.json`) names `context-window-monitor`, `preemptive-compaction` and `anthropic-context-window-limit-recovery`. To undo it, put the entry back as you had it, for example `"@tarquinen/opencode-dcp@latest"`, and take the three names out, then start OpenCode again. While opencode-dcp or one of the three hooks is on, Eidnara is off in OpenCode, since both shorten the same conversation: choose one.

**Going back to `eidnara-2026.12.27.2` or an older release.** That release does not read `history_summarizer.disable`. If yours is `true`, do this in the present release, before you install the older one, or it makes summaries and memories again, also of what waited. Take out `model`, `fallback_models`, `module_model` and `module_fallback_models`, or run `eidnara setup --harness pi` or `eidnara setup --harness opencode` and choose `No summarizer: remove every summarizer model field`. One of the four left there gets the text. Then run `/eidnara-memory-mark drop-waiting all` in each of Pi and OpenCode that you use, and answer its question or type the line that it prints. That drops what waits, in all projects of that harness: it becomes no memory any more. If your `disable` is not `true`, keep your models and drop nothing, but for one case: `eidnara-2026.12.27` and `contract-release-1` do not see a gateway. If you have one and go back to either of these, take the models out all the same.

If `memory.auto_capture` was off, that release can read what you typed meanwhile, of the last 48 hours, once you go on with such a session. Leave it at `false` in your own file, or begin new sessions, and turn `memory_reviewer.enabled` and `memory.statement_reading.enabled` off first where they are on. It reads no `memory.auto_capture` of a project, and in OpenCode no file at a checkout's root for a session that starts below it: set `memory.enabled` to `false` in the file of the directory you start in, or in your own. Then stop the daemon and do the steps of the update with that release's tag. Your store opens as it is.

**Going back to `eidnara-2026.12.28.2` or `eidnara-2026.12.28`.** Stop the daemon with `eidnara daemon stop`, then do the steps of the update with that release's tag. Your store opens as it is. A session that goes on by itself behind this update, by the table above, can stop again there. For `eidnara-2026.12.28` first write `true` or `false`, without quotes, at each memory switch, and mend what `eidnara doctor` warns of in your settings file: that release puts the defaults in place of the whole file for some mistakes. A session in which a tool printed a NUL byte can get no more summaries there.

## What is in it

**One long message no longer ends the session.** With a message of more than 512 KiB each request went out without Eidnara from there on. Now the session goes on with summaries and memory. A summary reads the beginning of such a message and stands for all of it, so say again in a short message what must hold.

**A content filter no longer has the same messages asked about each minute without an end.** Each stop makes the next part shorter, so what stands ahead of the message that the filter stops gets its summary, in our walk after some three and a half minutes. The part that holds the message gets none. Eidnara tries it five times in some five minutes and then about once in a quarter of an hour, and each try is paid. Once the request is at 95 percent of the model's limit, a note takes the place of these messages and says that they were not summarized; they stay in the harness's own session. A second model under `fallback_models` that answers ends it. It needs a key and credit of its own, and its provider gets the text of that part. No notice tells you of it. `/eidnara-status` does.

**In Pi, an extension may add a line to what the model gets, or leave its own note out.** The summary is made from the session's own messages. In place of a note that was left out, Eidnara reads `[left out by another extension]` and none of its words. What goes to your model is as the extension made it. `eidnara-2026.12.28.2` ended memory and summaries for that session, as with Pi's own example plan-mode.

**What a notice says, and when.** Half of a character is named at the first request that it stops. A form that Eidnara does not read, and a change by another extension of Pi, are named after two requests. More than Eidnara takes in at once, and a failure that comes again, are named after three. The status says it for as long as it holds, and the log has the reason.
- For half of a character: in OpenCode, once a few more turns stand behind that message, `/compact` can take it out, and OpenCode's own summary then takes the place of Eidnara's. In Pi, while that message is near, `/tree` goes back to before it and leaves out what came behind. Otherwise begin a new session.
- For a form that Eidnara does not read: where a new session says the same, another plugin is the cause.

**The first request behind a start can go out without the project's memory, and now it says so.** "This request went out without the project's memory: Eidnara's daemon is not up yet." Once a later request carries it, you are told that too.

**The daemon goes by where a harness's calls go.** Behind a start, the daemon's own calls for a harness wait until a session of it opens. It keeps where the harness's first session with its key says that each provider is called, and it calls a provider only for a session whose harness calls it at the provider's own address, as that first one said. Where it does not, the notice names the host, or the library, and not a path or a query. The daemon goes by the key of the environment, also where the harness itself is signed in otherwise.

**What the agent saves when you ask it to remember a rule is for the search, and a new session does not begin with it.** That was so before, and nothing said it. The agent is now asked to tell you, and `/eidnara-memory-mark list` marks such a memory. A new session begins with what you stated yourself: type the rule as a plain sentence.

**In OpenCode, what you typed while the daemon was not up is handed in again** for half an hour, as soon as the daemon answers, and once more at the close, as long as that OpenCode is open. In Pi a turn ends with its answer and does not wait for a daemon that is not there.

**`eidnara daemon status` and `eidnara doctor` say what waits to be read for memory,** since when, and how much was given up, over all projects of the daemon together. A long message counts as several. Doctor also names a file that turns capture off.

## What came with `eidnara-2026.12.28.2`

For who updates from an older release.

**A session in which a tool printed a NUL byte, as `find -print0` or `git ls-files -z` do, could get no more summaries.** Not every such session stopped. A small output is shown whole, and of a longer one only the first and last line, so a NUL in the middle of a long output did nothing. From that release on a session that had stopped gets summaries again by itself, from the first message that was left out. It makes the missing summaries one behind the other, and each is a paid call.

**Sorting is asked for only where a project's memories take more than three quarters of the room.**

**OpenCode's dialog took a stray Enter for a yes to edits of two other plugins, and now it asks for the word yes.** Enter alone changes nothing of another plugin. Where setup or that dialog would edit opencode-dcp or oh-my-opencode, it takes a yes that you type. One Enter is still a yes where the question is only about OpenCode's own compaction.

**A mistake in one of these no longer resets the rest of your settings.** One of these is `output_reserve`, `host`, or one command. In `eidnara-2026.12.28` a wrong `host.connection_file`, a wrong `template` in one command, or a number that is not allowed in `output_reserve.default`, put the defaults in place of the whole file, language and models included. A word there instead of a number cost only that entry already. If sessions in your home folder are not to be read, see above. Eidnara names the mistake when it starts. `cache_ttl` may now name a time for one model alone. The release before dropped the whole entry, with a warning, where `default` was missing.

**A memory switch that holds a word or a number counts as off, and Eidnara says so.** This is about `memory.enabled`, `memory.auto_capture` and `memory.auto_promote`. The daemon already took `"no"` at `memory.enabled` for off, while the warning said that the default holds. The warning now reads `memory.enabled is no boolean, so the user config counts as setting it to false`. If you wanted it on, write `true` without quotes: `"true"` in quotes counts as off as well. Go by that warning, and not by the second one beside it, which still speaks of defaults. New is also that such a word at `memory.auto_capture` in a project's file ends it for that project. Write `true` or `false` there, without quotes.

**A settings file that Eidnara cannot read turns memory off, and Pi's footer, the status and doctor say so.**

**A quit waits for the last thing you typed.** OpenCode waits up to three seconds until what you typed last is taken. Pi's whole quit has one limit of three seconds. Where the daemon gives no answer at all, the quit ends after three seconds, and that message can be missing from memory. It stands in the session, and is taken once you open that session again within 48 hours and type in it. The page of `eidnara-2026.12.28` named both of those losses as open. Pi also hands in what it still holds at a quit right behind a start that failed.

**`eidnara doctor` in a script now fails where it checked nothing.** With no terminal, and with OpenCode and Pi both installed or neither found, it asks nobody and ends with status 1. Name one with `--harness opencode` or `--harness pi`. `eidnara doctor --issue` needs a terminal and says so. Doctor names the settings in your own file that have no effect, such as `history_summarizer.temperature` and `history_summarizer.thinking_level`. They do nothing. Leave them or take them out. A key at its default is not named. For OpenCode it writes PASS, WARN or FAIL on each line, as Pi's did. Where nothing failed and a warning stands, the last line says so, and it no longer says that everything looks good. With the summarizer off, both doctors say that what you type still waits, and how to keep none of it.

**If you set `OPENCODE_CONFIG_DIR`, Eidnara reads OpenCode's settings from your own directory and from that one, as OpenCode does.** The release before did not see a plugin entry or a compaction setting that stood only in your own file, and called both missing.

**If Eidnara gives up on messages that no model could read, the next terminal says so, also where a run without a terminal met it first.**

**If Eidnara's daemon meets an internal error, its log names the place and none of your words.** None of them is handed to a summary that is being written.

**`/eidnara-status` answers in Pi over RPC, and counts the memories in that text.** It also says how many stored memories a new session does not begin with. Pi's footer, after a request, adds `on` where Eidnara prepared the request, `off` where it went out without Eidnara, or `wrapup` while one runs.

**A start goes on when you close the terminal of the harness.** It has a session of its own. Right behind a start, `eidnara daemon status` can ask you to look again while the store is still opening. Where a model refuses for the account, the notice names the credit. The status keeps saying that a session goes on without its memory until a request of that session goes out with what Eidnara made.

**Where the researcher of `/eidnara-aug` gives no answer, OpenCode tells you.** Where it ran and found nothing, that is not a failure. Doctor names a summarizer the daemon cannot call, and setup asks again instead of ending. The daemon calls Anthropic, OpenAI, Google and Amazon Bedrock.

**A summary ends before words that nobody has told.** A part the daemon does not know can hold what you typed, and that part stops the end, also beside a tool's call. The end moves past a gap only where nobody said a word. Where an answer leaves more out, it is refused and the model is asked again.

**What a command printed before you stopped it no longer has to stay in every request.** Where a file of Pi's install is wrong, a start can go on with a whole copy of another Pi release that Eidnara has already laid by.

**A store whose file had been made read-only opens again once the file has its mode back,** and the daemon's log names the files that it may not write.

**A message whose reading failed while the clock was ahead keeps its rest of six hours once the clock is right,** and is not given up within minutes.

## What still stands

**What is read, and what stays on your disk**

- When you delete a session in Pi's list, Pi removes its own file alone. What Eidnara stored of that session stays: its summaries, and text that you typed there. There is no way yet to delete that for one session of Pi's. README says how to delete all that Eidnara stored at once, under "Removing what Eidnara stored".
- The daemon's own interface does not yet keep two projects apart in every call. Gone are the call that gave out the notes of every project, and a deletion or a status of another project's session. The calls that summarize a session at your word do not ask yet. Pi and OpenCode do not use that way.
- A rule stays in memory where you undo the message in which you typed it. Mark it stale: `/eidnara-memory-mark mark_stale` with its id.

**What an agent can miss**

- In a long session, a rule that you stated there for the first time can drop out of what the agent reads, once a summary has taken the place of your message. Say it again when it matters. A later session gets it where memory kept it and it has room.
- A correction that you type can be set aside when the rule that it corrects is read after it. Normally the correction replaces the rule and is kept word for word.
- While no model answers, what you said waits. A message that has waited more than seven days can be dropped, and one of a project you have left, or of the other harness, after thirty. You hear of it once the oldest has waited four days. One case has no warning: a daemon started without the key of a model's provider keeps some messages for their own session, and only the status counts them.
- With `source_capture.enabled`, which is off by default, a message can be missing from what the review can cite until a later request offers it again.
- You go back ahead of a compaction that the harness made itself, and Eidnara had summarized since then: the agent can go on with the harness's own summary in place of the messages ahead of it, and nothing says so. Take `/fork` and choose the last prompt from before the compaction.
- When you quit, Eidnara waits up to three seconds until what you typed last is taken. With a store that is busy for longer it can still be missing, and is read when you open that session again within 48 hours.
- In an editor that runs `opencode acp`, a text whose first line looks like an attachment, such as `[/src/a.ts]` alone on its line, is not read for memory. We have not seen anybody type a first line of that shape.
- Pictures are counted by their size in bytes. A session that passes the limit gets nothing new from Eidnara, and now says so.
- A project that you move to a new path begins without its statements. Where a checkout was made within seven days at a path that already holds a memory, the memory list and the status say so, because that path may have held another checkout.
- If the first open of a store ends before its directory is saved, a power cut can drop that directory.
- If OpenCode reads a file with a very long line that holds emoji, it can cut one in two. Eidnara then stops for that session and says so. We have not seen that cut in 49 sessions of our own, which hold hardly any emoji. We made OpenCode read such a file on purpose.
- In Pi, an extension that takes one of your messages out, or changes one, ends new summaries and new memory for that session.
- Of a message over 512 KiB, Eidnara keeps no text of its own. A summary and a memory can hold parts of it, and a search finds those parts and not the whole message. The message stays in the harness's own session.
- `cache_ttl` written as `"5"` or `"300"` is read as milliseconds. Write `"5m"`.
- A provider's content filter that stops under a word that Eidnara does not know is taken for any other failure: the same messages are asked about again, a minute later each time, and each try is paid. We know the words of the pinned Pi and OpenCode.
- A memory that you marked as stale or disputed is no line of its own any more, but the line of another memory that it contradicts can still quote it to the agent, where a session begins and in a search.
- What you type in OpenCode is read for memory with the models that OpenCode lists. Where it lists none of those that your configuration names, as behind a ChatGPT sign-in that came later, nothing is read, and the notice comes only when the oldest message has waited four days. Run `eidnara setup` and choose a model from the list. The daemon makes the summaries with that model too, so its provider needs a key in the environment, and gets the text.
- A summary can still give the agent's words as yours. With today's prompt that is some 4 of 246 answers of Claude Haiku 4.5.

**Starts, waits and commands**

- A session that gets no summaries, since its key is another than the daemon's, stands still at the end of the model's window. In OpenCode, type `/compact` then; what that takes away stands above. Pi compacts by itself, unless you turned that off.
- On a slow disk the first copy can take longer than a minute. `eidnara daemon start` can print `wedged (startup_timeout)` while the copy goes on. You need not look for a process and may close the terminal: the copy goes on. Open the harness again after some minutes.
- With `AWS_PROFILE` set to a profile that holds plain keys and no role, the daemon does not start, and Eidnara is off. It answers `harness_unavailable`. Start the harness without that variable, and if you use Bedrock, put its keys and `AWS_REGION` in the shell.

In a second run with the same prompt, each of the two Haikus answered once on each of 60 pieces of made conversations, in which a mentor mixes small talk with coding rules. 118 of the 120 answers were kept. Of the 2,822 messages those summaries stood in for, 704, about one in four, are told in none. In 11 of those 118 answers both readers marked a message that may hold an instruction, an approval or a decision. No person has checked those marks.

## How to update

The steps are the same from `contract-release-1`, `eidnara-2026.12.27`, `eidnara-2026.12.27.2`, `eidnara-2026.12.28` and `eidnara-2026.12.28.2`. All of them, and this release, have the version 0.1.0, so the version does not tell them apart.

1. Build first. Your sessions can stay open meanwhile. In your clone of this repository: `git fetch --tags`, then check out this release's tag. Build and pack it as README says under "Install". Eidnara's own install needs a Node.js of yours. The one that Pi's installer may bring is for Pi alone.
2. In your install directory, note the sum of the old one: `sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json`.
3. Close every Pi and every OpenCode, also an OpenCode server that `opencode attach` clients use. A session that stays open through the update has the memory that it already had, or none. What you type in it is not read for memory at first. It is once you have closed that session, opened it again and sent a message there, within 48 hours of typing it.
4. Where `host.connection_file` names your daemon, the commands of this list do not reach it: stop it where it was started, before you go on, and copy its own data directory. Otherwise run `eidnara daemon stop`, with the same `HOME` and `XDG_DATA_HOME` that your harness has. See `eidnara daemon status` say `stopped (not_running)` before you copy the store, if you are keeping a way back: it is `$XDG_DATA_HOME/eidnara/context`, under `~/.local/share` where that variable is not set. An install alone does not change a daemon that is still running.
5. If you packed the tarballs into another directory than last time, change all five paths in your install directory's `package.json` first. Remove `node_modules` and `package-lock.json` there, then run `npm install`. If it breaks off, run it again before you open a harness: until it is through there is no `eidnara` command, and OpenCode does not compact where setup turned its own compaction off. Then take the sum again. It has to change, since npm can keep the old packages with no error. If Pi and OpenCode have an install directory each, do this step in both.
6. Run `eidnara daemon stop` once more, with the `eidnara` that you have just installed. A session or a server that you had forgotten can have started the old daemon again. Behind this second stop `eidnara daemon status` says `stopped`. Ahead of it, it can print `unknown (native_probe_unavailable)`, which does not say whether an old daemon runs, and names the stop.
7. Do the steps for each of your harnesses in README, then open it. If you have a gateway, read the next paragraph before you open it.

   Only if you have a gateway and come from `contract-release-1` or `eidnara-2026.12.27`: what that release queued behind the gateway can go out past it later. So set `history_summarizer.disable` to `true` in your own file before you open the harness, and keep that key at setup. Then type `/eidnara-memory-mark drop-waiting all` in each of Pi and OpenCode that you use, and answer its question or type the line that it prints. That drops what waits, in all projects of that harness: it becomes no memory any more. Type the command once more. When it answers `Nothing Waits` in each of them, and yours is a gateway that Eidnara sees, take the key out again. `eidnara-2026.12.27.2` queues none of that where it saw the gateway.

For an update of Eidnara alone, with every harness closed and the new build installed, `eidnara daemon restart` with the harness's `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, keys, AWS variables, and proxy and certificate variables can take the place of the two stops, unless `host.connection_file` names the daemon. It keeps the harness release the old daemon held, so after an update of Pi or OpenCode it is not enough. Where it answers `harness_unavailable`, the old daemon runs on: stop, then open the harness.

If Eidnara is off in a session behind the update, the old daemon can still run. Close every Pi and OpenCode, run `eidnara daemon stop`, and open your harness again.

For its own calls the daemon needs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 from nodejs.org, and OpenCode 1.19.6. With another release your harness works, but the daemon makes no summaries of its sessions and sorts none of their statements, unless it has a copy from before. Where Pi's installer brought a Node.js of its own, the `pi` it laid runs on that one and not on the one on your `PATH`. If that is another release than 24.24.0, putting 24.24.0 first on `PATH` is not enough: run `npm install -g @earendil-works/pi-coding-agent@1.12.0` with Node.js 24.24.0, and put that `pi` first on `PATH`. `eidnara doctor --harness pi` checks the Pi and the Node.js in two lines, and both have to be right.

A daemon that `host.connection_file` names is stopped and started where it was started. Your store opens as it is, and you do not reset it. Where setup turned OpenCode's own compaction off, it stays off, also when you take Eidnara out: README says how to turn it on again.

Stop the daemon before you copy its data directory, and before you put a copy back. If a copy of the whole directory is put back under a running daemon, `eidnara daemon stop` can no longer stop it, and your sessions have no memory until that process ends.

## How it was checked

On Linux x86-64. The last commits of this release change OpenCode's plugin, one notice and the documents. What they do not touch was checked on the tree ahead of them, and the rest on the release itself: 12,432 tests in Rust, the TypeScript suites, 225 end to end with a real daemon, five drills. On the packages themselves: the update from each of the five releases before, the way back to `eidnara-2026.12.28.2`, to `eidnara-2026.12.28` and to `contract-release-1` and forth again, a session that had stopped with `eidnara-2026.12.28.2` and goes on behind the update, for each of the first four lines of the table, half of a character in both harnesses, OpenCode with a key, a sign-in and a switched-off provider of its own, the last message ahead of a quit and of a kill, OpenCode's dialog, a home with a space in its name, Pi 1.11.0 and 1.12.0 by Pi's own installer, no model named, a gateway. The first request of a Pi session of 300 old messages went out after 718 ms at the median, against 686 ms with `eidnara-2026.12.28.2`. No model of a provider was called for these checks other than the replay below, and no other system than Linux x86-64 was checked.

**The same answers, the same memories.** Where a model gives the same answers to both, this release and `eidnara-2026.12.28.2` ask it the same, keep the same and begin each session with the same, in 13 of 13 projects with Pi.

**What comes back in later sessions.** In a replay with Pi over 1,077 sessions, a rule that the user had typed earlier should stand in the first request of a later session 2,788 times. This release brought 1,643, 1,620, 1,598 and 1,559 of them, a mean of 1,605. `eidnara-2026.12.28.2` brought 1,607 at the mean of four, `eidnara-2026.12.28` 1,545 at the mean of four, and `eidnara-2026.12.27.2` 1,623 at the mean of six. Readings of one and the same release lie up to 222 apart, so four of them show no small difference. In some 42 of 100 such places the rule is still missing.


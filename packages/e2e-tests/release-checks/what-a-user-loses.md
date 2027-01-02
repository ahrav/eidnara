# What a user loses by an update

Read this ahead of a release, before its commit is fixed, and answer the first three questions below. The fourth is for
whoever begins a change. Somebody answers them who wrote none of the changes. What a user loses stands on the release's
page.

Two words are used all through this file. *Summaries*: Eidnara's daemon asks the model that `history_summarizer`
names to tell the older part of a session in short. *Memory*: what the user types is queued, and later the harness,
which is Pi or OpenCode, has a model read it for rules that hold in later sessions.

## Four questions

### 1. What had a user in the release before that he has not in this one?

Ask it of each change, above all of one that is right in itself. In December 2026 a change kept the daemon from calling
a provider for a session that calls it somewhere else, or under another account. That was right, and every test was
green. It also took summaries and memory from people whom nobody had meant: who had a sign-in in OpenCode beside the
key that our own setup asks for, who had switched the provider off for the conversation, and who had named a second
model without having its key. No test found them. Reading the change with this question did, on the day of the release.

1. Read what the change adds to the product as a refusal: each new condition, each new early return, each "only where".
2. For each, name the person for whom it was a yes before and is a no now, by the settings that he has. "Nobody" is an
   answer if you can say why.
3. Run [the check](what-a-user-loses.ts) with the release before and the candidate. It names each user of the list
   below who got more before.
4. A loss is mended, or somebody chooses it and the page says so, with the way to have it again.

### 2. What else in one message has every request of its session refused?

A message stays in its session. If Eidnara cannot take one, it cannot take any later request of that session either,
and the session goes on to its end without anything new from Eidnara. One pasted log of more than 512 KiB did that, one
emoji cut in two, and one date in the result of a tool. One NUL byte from `find -print0` ended the summaries. Nothing
was said in any of them.

For each check of what a message holds, ask what becomes of the next request. The answer has to be one of three: the
message goes on without the part that nobody can read; or it passes out of the way by itself; or the user is told, with
a step that helps.

### 3. What does a step that we print take away?

Each notice, each page and each question of setup that says "do this" is a step that somebody takes. OpenCode's
`/undo` takes changed files back too. `/compact` deletes the summaries that Eidnara had made. Another model for the
summaries sends the text to another provider and bills another key, in both harnesses, since they read one file.
`AWS_PROFILE` without `AWS_REGION` keeps the daemon off.

For each step ask what it deletes, who gets the text behind it, who is billed, and what else reads the same setting. The
sentence says it, or another step is found.

### 4. Who knows it already, and does he say it?

Ask it of a change that looks at a conversation to find out what happened to it. Both harnesses tell a plugin when they
compact a session and when the user takes something back. Four forms of one change had guessed it from the messages, and
in each a reader found one more case in which they do not show it.

## Who gets no summaries or no memory

The daemon calls Anthropic, OpenAI, Google and Amazon Bedrock by itself, with the key of the environment that started
it. It reads no settings of the harness. So for each session it has to know two things: that the harness calls this
provider at the provider's own address, or not at all, and that the session's environment has the same key. Where it
does not know both, it makes no call for the session, so that no text goes to somebody whom the user did not choose. The
plugin tells it both when the session opens.

For a summary the first model counts. A later one steps in where the first gives no answer, but not where the first
one's provider is not in order: then no summary is made. What is typed is queued only if *every* provider that Eidnara's
configuration names is in order, since nobody knows yet who will read it. So a model too many can cost the memory and
leave the summaries.

The list was made by reading the code on 28 December 2026. A new reason to hold a session back needs a line here.
`src/held-back.test.ts` holds the users in quotes and the host's words against the code with every pull request, and
[the check](what-a-user-loses.ts) runs these users with the real OpenCode and the real daemon.

### By the key

| Who | Summaries | Memory | The host's word |
| --- | --- | --- | --- |
| "the key in the environment and nothing else" | yes | yes | |
| "another key stored in OpenCode", "a ChatGPT sign-in stored in OpenCode", "the key named in OpenCode's configuration": the conversation goes by those, and the daemon by the environment | yes | yes | |
| "one model, and no key for it", neither at the daemon nor in the session | no | yes; where the harness cannot ask the model either, it waits up to seven days | `credential_missing` |
| "a second model whose provider has no key", and "a second model whose provider has no key, beside a local model" | yes | yes | |
| The session has the key, and the daemon was started without it | no | yes | `credential_missing` |
| The daemon has the key, and the session has none | no | yes | `credential_snapshot_mismatch` |
| Two different keys, or two AWS profiles | no | no | `credential_snapshot_mismatch` |
| A key of more than 16 KiB | no | yes | `credential_value_too_large` |
| A model of any other provider | no | yes | `provider_unsupported` |

The host's list also has `auth_mechanism_unsupported`. Nothing answers it today.

### By where the harness sends its calls

Where the plugin knows that the address is another one, the host's word is `credential_snapshot_mismatch`, and where
nobody can tell, it is `provider_address_mismatch`.

| Who | Summaries | Memory |
| --- | --- | --- |
| "a model of the user's own under the provider" | yes | yes |
| "the provider at another address": a `baseURL` or `endpoint` in OpenCode, `ANTHROPIC_BASE_URL` or `OPENAI_BASE_URL`, a `baseUrl` in Pi, another region or a private endpoint for Bedrock, or another client library | no | no |
| "the provider switched off", by `disabled_providers` or `enabled_providers`, and "the provider switched off, and a local model too" | yes | yes |
| "the provider switched off beside a local model that is on", and "the provider switched off beside a firm's gateway": nobody can tell one from the other | no | no |
| "the provider switched off with an entry of its own" | no | no |
| OpenCode does not list a provider whose key is there, for any other reason, as where a `whitelist` leaves no model of it | no | no |
| OpenCode lists the provider with a model in a form that the plugin does not know. A new release of OpenCode can bring one, and then it is so for everybody | no | no |
| In Pi, an extension makes the calls to the provider itself, or Pi was started with `--no-extensions` | no | no |

### For a while

| When | What is missing |
| --- | --- |
| OpenCode has not yet given the plugin its list of providers, right behind its start | summaries and memory, until it has |
| The daemon was started anew | the daemon's own calls for a harness, until a session of that harness opens |
| The daemon is not up yet, or gives no answer | the request goes out without memory, or in OpenCode on the form sent last, and the user is told once for each of the two in an outage, and in OpenCode once more where the memory goes behind that form. What is typed is handed in later |
| A memory in the block of the form that an OpenCode session sent last was taken back or changed, and the daemon does not serve the session | that form goes out without that memory and with the other rules of its block until the daemon serves again, and the notice of the outage says "less what was taken back or changed since" |
| The project's memory was archived or deleted, or each rule of that block was taken back, and the daemon does not serve the session | that form goes out with its summaries and without the project's memory until the daemon serves again; the user is told at the second such request in a row where the daemon answers, and by the notice of the outage where it does not |
| The plugin cannot read the Kernel's list of what was taken back, or the daemon's answer named no project, no rows of the block or another list | the same, and the user is told once in the session |

### By what is installed and set

| Who | Summaries | Memory |
| --- | --- | --- |
| The daemon has no copy of the release of Pi or OpenCode that it runs its own calls with: `descriptor_absent`, `descriptor_invalid`, `closure_incomplete`, `argument_variant_invalid` | no | yes, unsorted |
| No summarizer model is named, or `history_summarizer.disable` is `true` | no | what is typed waits |
| Eidnara's own compaction is off | no | yes |
| `memory.enabled`, `memory.auto_capture` or `memory.auto_promote` is `false`, or no boolean, in the user's file or the project's | yes | no |
| A settings file cannot be read | no | no |
| The session began in another folder, and shows in this one a message that the daemon holds of it, unless the row on another `principal` below holds | yes | no |
| The session's id has a history in another folder, and the daemon cannot tell from the request that it is the same conversation: its passes are refused with `session_unresolved`. That is another conversation under that id. It can also be the same one: where an earlier version stored its messages in a form that differs, where the daemon holds summaries of it and none of its messages, or, with Eidnara's own compaction off, where its first or its newest message has left the window | no | yes, unless the daemon still holds a capture row of that id for the other folder, which it does for 30 days or longer behind a message. No memory block reaches this session |
| The user's file names a `principal`, and the daemon accepted this session's passes, in whatever folder, under another one and none under this one: its passes and the discovery ahead of them are refused with `session_unresolved`, also where they show the session's messages | no | yes, unless the daemon still holds a capture row of the session under the other name or for another folder. No memory block reaches this session |

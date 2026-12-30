OUTSIDE explore: Claude Code keeps the handshake's text in its own session file and sends it again in a continued run, so an erased rule stood in the model's request behind the erase

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2; one of the things a selection in the handshake must not do, found behind the ten runs of `OUTSIDE-explore-opening-selection-must-nots`. Host x86_64, default branch at `e5bbd3833`, the prototype's own build (`ee9dbb005` on `eid-outside/eid-1/outside-h352-system`, bound 4,096), Claude Code 2.1.358 headless with a scripted model, a store of 1,002 captured rules. One run.

**What I did, and what I saw word for word.**

1. `claude -p "Hello." --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"` in the project (cell `cont-a`). The first line of the handshake in the model's request:

   ```
   mem_2bedf4f05fce43e165668e84e71ff464@1: User stated: Rule h352x1957 says that step 1957 of the egret checklist is signed ahead of the release.
   ```
2. `eidnara-host workspace erase-record --workspace ws-1 --directory <project> --key mem_2bedf4f05fce43e165668e84e71ff464 --operator h352` printed `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and its sentence that the memory's text is replaced in the store, and ended with status 1, as it does where the line does not say `done`.
3. A new server of the tool mode, asked by a plain client (`rig/plain.sh`): its handshake holds the key 0 times (`"opening":{"chars":4031,"selected":64,"shown":23}`), and `memory_read` of the key answers `{"outcome":"missing","request_id":"call-1"}`. So the product no longer serves the rule.
4. `claude -p "Hello again." --continue --allowedTools ...` in the same project (cell `cont-b`). The one request of that run holds four messages (user, system, assistant, user), one section `## eidnara`, 23 rule lines, and among them, at line 44 of the `system` message:

   ```
   mem_2bedf4f05fce43e165668e84e71ff464@1: User stated: Rule h352x1957 says that step 1957 of the egret checklist is signed ahead of the release.
   ```

   The server that this run started answered the new selection, without that line; the client did not send it to the model. It sent the text of the first run.
5. Where the text stands: the client's own session files under `~/.claude/projects/<project>/`. Eight of the nineteen entries there are files that hold the erased key, one for each run that was given the line, each in a record of this form:

   ```
   {"parentUuid":"…","isSidechain":false,"attachment":{"type":"mcp_instructions_delta","addedNames":["eidnara"],"addedBlocks":["## eidnara\nThis server reads the memory that Eidnara keeps for one workspace, …
   ```

**What it says.** The client records a server's instructions once a session, under the server's name, and a continued session replays that record and takes no newer text from a server of the same name. So a rule in the handshake has two lives that the product does not end: every request of the open session (the finding on the must-nots), and every run that continues the session, from a file that is the harness's own. An erase, a correction, a mark and an archive reach neither. For a rule that was corrected, the model of a continued session holds the old text, and only a Read of the line's own pointer (`key@1`, which answers `changed` or `missing`) tells it.

**Which sentence of the documents this meets.** None is contradicted: the erase's own sentence says that "an erase does not reach the stored history and prompt text of a session that was shown the memory", and the README says of every harness that its transcript holds what it was sent. The handshake would add one more such place for a host with tools alone, where today that host is shown a rule only in a tool's result.

**What I would change, if the selection lands.** Say it where the erase and the tool mode are documented: a session of a host that was given the selection keeps its lines until the session ends, and a continued session of Claude Code keeps them beyond that. And keep the pointer on each line, as the prototype does, since it is the one road from a stale line to the store's present answer.

**Limits.** One client release, headless runs with `--continue`, a scripted model. I did not try `--resume` by id, an interactive session, a server registered under another name behind the erase, or OpenCode's continued session.

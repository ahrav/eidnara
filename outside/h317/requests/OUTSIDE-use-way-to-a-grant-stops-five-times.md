OUTSIDE use: by the documents alone the way to a grant in Pi or OpenCode stops five times before the first shared record is read

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h317 (use, usability), the start of the documented path: a team wants to share one workspace's memory with the people of a second workspace by a grant, in the two harnesses the product supports. Release `eidnara-2026.12.29` (`64398ec5b`), `README.md` and `docs/portable-contract.md` as they stand at the tag, on this host (x86_64), 30 December 2026. Each stop below is a place where I had to leave the two documents, write something of my own, or take a way that the documents call temporary. What I built to get past them is under `rig/` on the branch.

1. **The word.** `grep -i -c grant README.md` prints 0. The README names sharing for one account ("a rule saved to a project's memory can reach the sessions of everyone who works on that project in the account") and names "a revoked membership" once, as a case of a test target. A reader reaches the grant only in the contract's document, under Reach.

2. **The host.** "`reach` is version 2's request by which the host maps aliases of its Bind to workspaces. The host alone sends it". The one host the product ships is the tool mode, and the README says that it cannot: "where a launch of version 2 lists an alias, the alias answers `denied`, since no tool sends `reach`". The run agrees (`out/08-tool-mode-alias.txt`): `{"source":"tide","outcome":"denied"}`. The reference client (`crates/portable-conformance/examples/reference_client.rs`) holds no `reach` and no `end`; the crate's Rust client has both (`crates/portable-contract/src/client.rs:331`, `:374`), with no program that runs them for a harness. I wrote a host: `rig/teamhost.mjs`, 164 lines of Node, a server of the Model Context Protocol that starts `eidnara-host gateway`, sends Bind of version 2 and `reach`, forwards a Find and a Read, and sends `end` when a roster file changes.

3. **The harness.** The README registers the tool mode "In Claude Code." and nowhere else, and its table of harnesses names Pi and OpenCode for the plugins alone. For Pi and OpenCode I went by their own documents: `mcpServers` in `~/.pi/agent/mcp.json` and `mcp` in `opencode.jsonc`. Two things there are easy to miss, and I met both in the harnesses' documents and not in the README. In Pi a server's tools are by default not shown to the model (`codemode`), so the launch needs `"exposure":"direct"` before an agent can call `memory_find` as the README's listing describes it. And the tools' names differ by harness, `mcp__<server>__memory_find` in Pi and `<server>_memory_find` in OpenCode, which matters again where `retention.transient_tools` wants the name "right to the letter".

4. **The knowledge.** A workspace that no project maps has one writer in this release. The README: "in this release only the seeding mode adds a memory to it", and "The seeding mode is test support and is to be removed. It acts only where its marker file stands". The contract: "No `write` yet: the capability of `memory` lists no `write`, and a `write` that passes shape and ranges answers `denied`." So the team's three records went in by `touch <data root>/eidnara/portable-seeding.marker` and three `eidnara-host gateway --seed '…'` (`out/01-ada-seed.txt`). The other way is a workspace mapped to a project, whose memory the plugins fill: then the people who grant must run their harnesses on the data root that the gateways read, since one daemon serves one data root.

5. **The account.** A gateway connects to the daemon with the daemon's key, so it runs as the daemon's user ("every process that runs as the daemon's user can read the daemon's key"). The README's advice for people who are to be kept apart is "Give each person an `XDG_DATA_HOME` of their own". A team that shares by the gateway therefore needs a third data root that every member's gateway reads as one operating-system user, which is also the user who "can bind the workspace again". No sentence puts these three together for a team; I arrived at it by building it: a data root each for ben and cyd, a third for the team with `eidnara daemon start`, and `XDG_DATA_HOME` of the third in each registration, as the README's `claude mcp add … --env XDG_DATA_HOME="<data root>"` has it.

**What it took in all** before ben's first Find answered a record of the other workspace (05:12:17 UTC): one host program of 164 lines, one roster file, one marker file, four seeding statements, two registrations for each person in each harness, and one flag of Pi's.

**Where it stands.** `README.md:286` to `:300` (the table of harnesses), `:1164` to `:1248` (the tool mode), `:980` to `:1062` (the seeding mode); `docs/portable-contract.md:443` to `:503` (Reach), `:1713` to `:1808` (what the build serves); `crates/portable-gateway/src/tools.rs` (a host with no `reach`); `crates/portable-conformance/examples/`.

**What I would change.**

- One paragraph in the README's section on the tool mode, "Sharing a workspace between people": what there is (a membership by registration: two launches that name one workspace under two names), what there is not in this release (a grant in a harness, a writer for a workspace of its own, a take-back), which account and data root the launches need, and where the contract has the rest.
- The registration for Pi and for OpenCode beside the one for Claude Code, with Pi's `"exposure":"direct"` and the two forms of the tools' names.
- A host beside `reference_client` that sends `reach` and `end`, as the crate's client already can: the smallest program that a team would otherwise write from the contract, and the place where a take-back gets typed until the daemon holds one (finding `OUTSIDE-use-take-back-has-no-place`).

**Limits.** One reader, one host. I read the two documents and the harnesses' own for the registration; I did not read the tickets, so a stop that a ticket in work closes is still listed. `tod-1`, which builds a host on the contract, stands outside this seat.

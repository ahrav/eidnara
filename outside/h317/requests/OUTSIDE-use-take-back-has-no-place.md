OUTSIDE use: the take-back has no place where a person types it, says of no take-back for whom it took effect, and shows nobody who still reads

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h317 (use, usability), the chair of the one who takes back. Release `eidnara-2026.12.29` (`64398ec5b`), built and installed by the README's Install block on this host (x86_64), Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model, 30 December 2026, 05:07 to 05:43 UTC. The team's data root has a daemon of its own (`eidnara daemon start`), two workspaces that no project maps (`tide`, three records; `quay`, one record; written by the seeding mode, since the build serves no `write`), and two members, ben and cyd, each with a Pi and an OpenCode session open. The records stand under `~/research/outside/h317/out/` and on the branch `eid-outside/eid-1/outside-h317-usability` under `outside/h317/`.

**What I saw, as the one who takes back (ada).**

1. **No command.** `eidnara --help` lists `setup`, `doctor`, `daemon start|stop|restart|status|doctor` and `review list|show|outcome|status`. `eidnara-host --help` lists `workspace erase-record`, `workspace delete-memory`, `gateway`, `gateway --tools` and `gateway --seed`. No word of either names a grant, a member, a binding or a principal's access (`out/05-ada-what-commands.txt`). The documents hand the take-back to a program: "a host that takes a workspace from a principal sends `end` to each gateway that reaches it for that principal, or ends that gateway" (`docs/portable-contract.md`, End), and for the product's own host, the tool mode: "No line of a host reaches a running server, and neither tool ends its binding" (`README.md`, Taking a person out).

2. **The grant has no host in the product.** The README says of the tool mode: "where a launch of version 2 lists an alias, the alias answers `denied`, since no tool sends `reach`". The run agrees (`out/08-tool-mode-alias.txt`): a launch with `"versions":[2]` and `"sources":["memory","tide"]` answers a Find `{"source":"tide","outcome":"denied"}`. So in Pi and in OpenCode a grant exists only where the team writes a host of its own. I wrote one from the contract's document: `rig/teamhost.mjs`, 165 lines, a server of the Model Context Protocol that starts `eidnara-host gateway`, sends Bind of version 2 and `reach`, and follows a roster file. What ada typed went into that file of the seat's, not into the product:

   ```text
   05:17:53.048 roster now: {"members":{"ben":{"workspace":"quay","grants":{}},"cyd":{"workspace":"quay","grants":{"tide":"tide"}}}}
   ```

3. **What told her that it took effect, and for whom.** One line in the log of the seat's own host, for each of ben's two gateways, and nothing on any surface of the product:

   ```text
   05:17:53.170 to-gateway   {"end":{"request_id":"e-6","handle":"8fea735b…","source":"tide"}}
   05:17:53.171 from-gateway {"request_id":"e-6","outcome":"ended"}
   05:17:53.171 gateway-log  {"event":"answered","request_id":"e-6","outcome":"ended","duration_us":44,"wait_us":40}
   ```

   The answer names no source, no workspace and no principal. It is the same for an alias that was never mapped. With the alias misspelled (`tied` for `tide`) the gateway answered `ended` and the grant stood (`out/07-gateway-lines.txt`, `bun gw.ts typo`):

   ```text
   + 101 ms > {"end":{"request_id":"e-typo","handle":"2b9407b0…","source":"tied"}}
   + 101 ms < {"request_id":"e-typo","outcome":"ended"}
   + 151 ms > {"find":{"request_id":"f-after-typo","handle":"2b9407b0…","query":"release gate","sources":["memory","tide"],"limit":5,"deadline_ms":5000}}
   + 153 ms < {"request_id":"f-after-typo","results":[{"source":"tide","key":"mem_29c0772f2604e0079554f4bf0669a64e","revision":1, … }],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"tide","outcome":"complete","freshness":"current"}]}
   ```

   The contract says so ("whatever stood under the name before … The answer is the same for each"), so no sentence is contradicted. The one who takes back still has `ended` for a take-back that took nothing.

4. **Who still reads what.** Nothing of the product lists it (`out/06-ada-who-reads-before.txt`, eight gateways bound at that moment). `eidnara daemon status --json` has the keys `aws_credentials, bedrock_endpoint, checks, command, effects, memory_capture, network, ok, readiness, reason, remediation, schema, state, versions` and none for a connection, a gateway, a workspace or a principal. The daemon's log held 3 lines, none of a gateway. What showed the readers was `ps`, for the tool mode alone, because its launch stands in the command line; the four gateways of the team's hosts, which held the grant, showed nothing:

   ```text
   17099  <S>/…/eidnara-host gateway --tools {"request_id":"launch","versions":[1,2],"workspace":"tide","principal":"ben","host_session":"tools-ben-pi", … }
   17115  <S>/…/eidnara-host gateway
   ```

5. **The wrong one, taken and given again.** At 05:18:33.504 ada took cyd's grant in place of ben's. cyd's next Find in both harnesses answered `{"source":"tide","outcome":"denied"}`. At 05:18:35.133 she gave it again. "An `end` is final", so the host had to end cyd's gateway and start a new one (`b-9` bound, `r-10` reached, 05:18:35.245 to .254); cyd's next Read answered `content`. cyd was told nothing at either moment, and ada nothing either.

6. **The take-back holds only while the member starts no gateway.** With ben off the roster and his registration out of his files, a gateway that ben starts by hand is bound, reaches and reads (`bun gw.ts byhand ben`): `{"request_id":"b-1","version":2,"handle":"42a18173…", … }`, `{"request_id":"h-1","outcome":"reached"}`, `{"request_id":"r-own","outcome":"content", … "summary":"Tide team rule: every release goes through the gate named tidemark-osprey before noon." … }`. The README says it ("Whoever can still run a process as the daemon's user can bind the workspace again, so take that access away as well") and the isolation test's case 5 says it ("no part below the host holds the membership"). It means that in a team of one account, which is the deployment the gateway needs (every gateway runs as the daemon's user), a membership cannot be taken back at all.

**What the project's records say.** `docs/DECISIONS.md`, D100, names the launch in the process's arguments as a known limit ("another local user can read the workspace, the principal, the session and the directory from the process list"). In this walk that limit was the one who takes back's only list. No decision I found names a take-back; I searched the file for `revok`, `membership`, `reach`, `end`, `grant` and `tool mode`.

**Where it stands.** `crates/portable-gateway/src/lib.rs:811` (`Gateway::end`; line 824 is the arm that answers `ended` for a name the binding does not list). `crates/portable-gateway/src/tools.rs:70` (`serve_tools`: the tool mode reads the protocol's methods alone, so no line ends its binding). `README.md:1184` and `:1248`. `docs/portable-contract.md:505` to `:567`. The source of `crates/portable-gateway/src/` is the same at the tag and at `origin/main` `3a878c455` (`git diff --stat` prints nothing), and the quoted sentences stand in both.

**What I would change.** In this order of worth:

- A take-back that the daemon holds: one command of the operator's on the data root, as `eidnara-host workspace revoke --workspace <id> --principal <name> --operator <id>` with its `grant` back, read where a gateway opens a route and at each Find and Read. It would take effect in every gateway at once (a host's, the tool mode's, one started by hand), it could say for whom it took effect, and it would be the one place a person types. Today the source's statement "a revoked grant or membership ends access … for each later retrieval" (O2.4) holds only as far as every host is written to follow it and no member starts a process.
- A list: `eidnara-host gateway --list`, or rows in `status`, one for each bound gateway with workspace, principal, host session, version and the aliases it reaches. The daemon knows each route.
- Until then, two sentences. In the contract's row for `ended`: "The answer does not say that anything was mapped; hold the alias against your own Bind." In the README beside "Taking a person out": that no command lists who is bound, and that `ps` shows the launch of a tool-mode server and nothing of a host's gateway.

**Limits.** The cells above are of the first walk; a second walk on the release and a third on a build of `origin/main` `3a878c455` repeated the take-back of point 3 with the same answers (`ended`, and nothing on a surface of the product). One host; all people are one operating-system user, as the gateway's deployment requires; the model is a script. The host that held the grant is the seat's own, so what "the one who takes back types" is my construction of what the documents leave to a host.

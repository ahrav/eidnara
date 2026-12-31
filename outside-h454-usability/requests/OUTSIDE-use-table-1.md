OUTSIDE use: result table, part 1 of 3: the three ids a host supplies, on a workspace of its own, across restarts, builds and stores

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h454 (use, usability; O2.1). Every row is one run on this host (x86_64), each a new `eidnara-host gateway` that is sent one Bind and then Finds and Reads. Build unless a row says otherwise: `cargo build --release -p daemon --bin eidnara-host --locked` at the default branch's `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, program sha256 `a67ec4d5…1991fd`, daemon started with `--payload-dir` and its digest under a data root, a configuration home and a `HOME` of its own. Records were written with the README's seeding statement: in the workspace `ws-1` (no statement) a shared record `mem_0f6360…` ("the harbor opens at six") and one of alice's own, `mem_ddc905…` (`"author":"alice","own":true`, "alice wants the tide table in metres"). The baseline Bind is `{"versions":[1,2],"workspace":"ws-1","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}`; it answers `"version":2 … "scope":{"workspace":"ws-1","principal":"alice"}`, Find "harbor" names `mem_0f6360…@1` with `provenance {"scope":"workspace"}`, Find "tide" names `mem_ddc905…@1` with `{"scope":"principal","author":"alice","applies_to":"alice"}`, every report `complete`, `current`. The whole lines stand in `~/research/outside/walk.log` under each row's label. "For" and "against" are for the statement O2.1; "as written" means that the documents say what the run showed.

| Row | Event between the baseline and this Bind | Sent | Answered | Verdict |
| --- | --- | --- | --- | --- |
| U1 | a new gateway | the same Bind | same two keys and revisions; Read of `mem_ddc905…@1` answers `content` | for |
| U2, U3 | `eidnara-host restart`, then `stop`, `status` (`stopped`), `start` | the same Bind | same two keys and revisions | for |
| RB | the daemon ended with SIGKILL (a machine that went down), found as the README says; then `eidnara-host start` with no argument | the same Bind before and behind the start | before: `daemon_unreachable`, the log says `"cause":"dial_failed"`, `status` says `"reason":"not_running","remediation":"run_daemon_start"`; behind: same keys and revisions, unmapped and mapped | for; the words name the cure |
| A | a first gateway still bound under the same three ids | the same Bind on a second gateway | both bound, both serve the same keys | for |
| U4a | none | `"versions":[1]` | `"version":1`; "harbor" found; "tide": `complete`, no result; Read of `mem_ddc905…@1`: `missing` | as written (a version 1 binding does not see a principal's own record); the answer does not say so |
| U4b | none | `"versions":[2]` | as the baseline | for |
| U5 | none | `"host_session":"s-2"` | as the baseline | for; no answer and no row of either store differs by the session (see `OUTSIDE-use-host-session-unexplained`) |
| U6, UN2 | none | `principal` written `Alice`, `alice ` (a space behind), `alice@example.com`, `ALICE`; and, for a record kept for `José 张伟`, the `é` sent as `e` and a combining accent | 4 of 4 on `ws-1`: bound, `scope` returns the name as sent; "harbor" found; "tide": `complete`, no result; Read of alice's key: `missing`. UN2, in a project of its own: bound; the Find for the own record: `complete`, no result | as written ("compared byte for byte"); against in effect: a person whose name is written another way loses sight of their own records and is told `complete` |
| Q1 | the daemon's user file holds `{ "principal": "bob" }` | Bind as alice and as bob, `[1]` and `[1,2]` | the Bind's principal alone decides; the file's name changes nothing for a gateway | for |
| U7 | none | `workspace` written `WS-1` and `ws-1 ` | bound; both Finds `complete`, no result | as written |
| U8 | none | the baseline with `"directory":"$S/p/alpha","existing_project":true` added | bound, `scope` still `{"workspace":"ws-1",…}`; "harbor": no result; "lighthouse": the two records of the project alpha | as written ("whatever their workspace ids"); the answer's `scope` is equal for two different memories |
| U8b, U8c | none | `directory` alone, and with `"existing_project":false` | as the baseline | as written |
| U9 | none | workspace `alpha` with no statement | bound; "lighthouse": `complete`, no result | as written |
| C1 | the user file set to `{ "memory": { "enabled": false } }` | the same Bind, and the mapped one | bound; Find `complete`, no result; Read `missing`; `workspace show` still says `"memories":2 … "state":"open"`; the daemon's log says "was read whole and turns memory off" | as written |
| C3 | the user file cut short, then `restart` | the mapped Bind | bound; `complete`, no result; the log says "config warning: … is not valid JSONC …" | as written |
| C2 | `$S/p/alpha/.eidnara/eidnara.jsonc` set to `{ "memory": { "enabled": false } }` | the mapped Bind | bound; `complete`, no result; the log has no line for the project's file | as written |
| X1 | `workspace archive` | the mapped Bind | bound; `complete`, no result; `workspace show` says `"state":"archived"`; behind `restore` the same keys | as written |
| R2 | the pinned build of release 1 wrote the root (`mem_d81116…`, `mem_148e18…`); `stop`; the tip started on that root with its own `--payload-dir` | Binds `[1]` and `[1,2]`, unmapped and mapped | same keys and revisions under both versions; `status` `healthy` | for: the documented update keeps a project's identity and records |
| N2 | the newest release tag's build (`eidnara-2026.12.29`, `64398ec5ba`) wrote a root with the four records; `stop`; the tip started on it | the baseline and the mapped Bind | same four keys and revisions, the own records still alice's | for |
| Y1 | the tip's daemon runs on release 1's root | the pinned build's own gateway (release 1), `"versions":[1]` | bound at version 1; the same keys; Read `content` | for |
| Y2 | the tip's daemon runs on the release tag's root | the release tag's gateway, the baseline | `daemon_unreachable`; the log says `"cause":"another_build"` and "the daemon under this data root is of another build: stop it and start this build's" | as written: a host's `eidnara-host` has to be of the daemon's build |
| Z1 | the way back with no copy put back: the tip stopped on release 1's root, the pinned build started there again | the pinned gateway, `"versions":[1]` | bound; both records of the workspace, the one that release 1 wrote and the one that the tip wrote, found and read; `status` `healthy` | for |
| B3 | the README's way back: `stop`, `context` moved away, a copy from before a correction put in its place, `start` | a saved pair read by `resumed_task` | `told: changed`, and the earlier text as the current revision | against; filed as `OUTSIDE-use-store-unnamed` |
| B4 | the root removed and started anew at the same path, the same seeding name with another text | a saved pair read by `resumed_task` | `told: content` with the other text | against; same finding |

Counts for this part: 11 rows for (the same three ids gave the same keys and revisions behind every restart, a killed daemon, a second gateway, both updates, the way back and release 1's own gateway), 2 against (the store itself was another one), 11 as written, of which 2 leave a person with `complete` and no result where the records stand (U4a, U6).

What a pass leaves unestablished: one run a row; the records came from the seeding mode and not from a Pi or OpenCode session; the update rows used builds that I made from the tags' source with a payload manifest written by hand in the shape of the pinned build's, since no document gives a way to start a source build's daemon without the five tarballs and their 600 MB of inputs.

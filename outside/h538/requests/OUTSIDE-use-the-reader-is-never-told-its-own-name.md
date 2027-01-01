OUTSIDE use: the tool mode tells its reader who wrote a record and whom it applies to, and never who the reader is

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h538 (use, usability; the source's statement O2.5; host x86_64). Build and setup as in `OUTSIDE-use-a-put-goes-to-everyone-and-no-answer-says-so`: the tip `c41e68e2b5` installed by the README's Install block, the README's second launch of "The gateway's tool mode" for two people, `"principal":"mirel"` and `"principal":"tomas"`, on one workspace and one mapped project; every call a script's in the model's place. Run at 13:14 to 13:25 UTC on 1 January 2027.

**What the reader is given.** Under `"versions":[1,2]` each result of a Find carries `"provenance":{"author":...,"scope":...}` and, on a record kept for one person, `"applies_to"`; a Read adds `source_kind`, `lineage` and the label. README: "Under version 2 such a build also says of each result its `scope` and, where the record has them, its `author` and whom it `applies_to`." That held in every cell: of 77 Reads that answered `content`, over 16 records and launches of three names, the 7 of a record kept for one person carry `"scope":"principal"` with an `applies_to` equal to the `author`, and the 70 of a record of the workspace carry `"scope":"workspace"` and no `applies_to`.

**What the reader is not given.** Its own name. I searched everything that Tomas's server sends for `tomas`, before he had written anything:

| What the server sent | Occurrences of `tomas` |
| --- | --- |
| the answer to `initialize` (`{"capabilities":{"tools":{}},"protocolVersion":"2025-11-25","serverInfo":{"name":"eidnara","version":"0.1.0"}}`, no `instructions`) | 0 |
| the listing of the three tools (5,428 characters of description) | 0 |
| the answer to his Find for `vexamel` (8 results, three blocks) | 0 |
| the answers to his 8 Reads | 0 |
| the launch's log on standard error | 0 |

Once records of his own stood in the store, the name occurs only as a member of a record (`"author":"tomas"` twice and `"applies_to":"tomas"` once in one Find), never as a statement about the binding. A host that speaks the contract's own lines is told: Bind's answer holds `"scope":{"workspace":"ws-1","principal":"mirel"}` (seen in the seat's capture run). The tool mode keeps that answer to itself ("The server keeps the binding's handle itself"), and its reader is the model, since "no host stands between the result and its reader".

**Why it matters for the statement.** O2.5 asks that a memory record who made the statement and whom it applies to, so that a reader can tell a person's own preference from an instruction for everyone. The tool mode's reader gets the two names and cannot place itself against them. Of the eight sentences that Mirel's agent wrote about her, six do not name her in their text:

| Sentence as Tomas's Read answers it | `provenance` beside it |
| --- | --- |
| "I want every answer in short sentences." | `{"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}` |
| "I never want emoji in replies to me." | the same |
| "I prefer tabs over spaces in my own scratch files." | the same |
| "The user wants commit messages in the imperative mood." | the same |
| "The user is colour-blind: no red or green in charts." | the same |
| "The user wants to be asked before any push." | the same |

For these six the only sign that "I" and "the user" are not the reader's own user is `"author":"mirel"`, and whether `mirel` is the reader's user is nowhere in what the server sends. The blocks behind the answer do not speak of it either: "Read each result you use with `memory_read`, ..." and, for the label, "inferred: No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it." The label is the same on a record that Tomas's own agent wrote (`"author":"tomas"`, `inferred`), so it does not tell the two apart. Under `"versions":[1]` the six arrive with no name at all, which the contract states.

In Pi and OpenCode the product states the relation and not the name: a line of the block kept for the session's person is marked `(for this user alone)` (`PRINCIPAL_MARK` in `crates/daemon/src/canonical_memory.rs`), and the memory tool's answer says `Kept for <name> alone` or `Kept for the project`.

**Where it stands.** `initialized()` and `tools()` in `crates/portable-gateway/src/tools.rs`; `bind()` there drops the Bind answer's `scope` ("The rest of the answer names the workspace and the principal, which the log does not hold"), which is right for the log and leaves the reader without it too. `FIND_DESCRIPTION` and `READ_DESCRIPTION` name `author` and `applies_to` ("unverified names") and do not say against what to hold them.

**What I would change (small, two candidates).** (a) The listing says for whom the server is bound: one sentence in the descriptions of `memory_find` and `memory_read`, built at `tools/list` from the binding, such as "This server is bound for the principal `tomas`; an `author` or an `applies_to` of another name is another person's, and what such a record says of 'I' or 'the user' is said of that person." The description is the one text that every harness gives its model (seat h245 saw Claude Code hand its model the structured answer alone, so a further block would not reach it). (b) Smaller, with no name: the two descriptions say that the server does not tell which principal it is bound for, and that the reader asks its user before it takes "I" or "the user" of a record with an `author` as its own user. The launch is "the trusted host's statement", so (a) repeats to the reader what its host wrote.

**Limits.** No model was asked, so this shows what a reader is given and not what a model makes of it; a harness may tell its model the user's name by its own means, which no run here covers. One host, one run a cell.

**Records.** `i-initialize-tomas.json`, `i-initialize-tomas.err`, `b-list-tomas-v2.json`, `b-find-tomas-v2.json`, `b-read-tomas-v2-1.json` to `-8.json`, `e-find-tomas-v2.json`, `walk2.out`, `walk5.out`, `h-capture-run2.out` under `~/research/outside/rec/`.

**Added 13:55 UTC, a correction of my own text and two measures that change the candidates.**

- The absence is tested, for version 1. `no_log_line_and_no_result_holds_a_handle_a_query_or_a_name` in `crates/daemon/tests/portable_gateway/tools.rs` (its comment: "I5: neither the log nor a result, but for an answer's own `content`, holds a handle, the daemon's key, a query, a memory's text, the workspace, the principal or the project's directory") runs two launches of version 1 and looks for `p-1` in every reply. So where I wrote that `bind()` "leaves the reader without it too", that is the tree's own rule for a version 1 launch and no oversight. My first prototype, which named the principal in every answer to `initialize`, failed that test (1 of 532 of `cargo nextest run -p daemon -p portable-gateway -E 'binary(portable_gateway) | package(portable-gateway)'`). Under version 2 the rule is already not whole: each answer of a record of the binding's own holds its principal as `author` and `applies_to`. The finding therefore stands for version 2 alone, which is where the two names are served.
- Candidate (a) as I wrote it does not fit the listing. The test of the listing holds each description under 2,048 characters ("behind which a harness cut one"); `memory_write` stands at 2,043, `memory_find` at 1,787 and `memory_read` at 1,598, and a principal has up to 256 bytes. And Claude Code 2.1.358 does not give its model the descriptions at first (next point).
- What a real harness gives its model, by a run: `OUTSIDE-use-claude-code-gives-its-model-the-bare-answer-and-a-prototype-for-initialize` has Claude Code 2.1.358 against a scripted peer with Tomas's launch registered by the README's line. Its model's first request names the three tools and holds 0 characters of their descriptions; the result of a Find and of a Read is the structured answer alone, 0 of the blocks behind it; `tomas` occurs 3 times in the fourth request, each as a member of a record. The prototype there answers `initialize` with `instructions` under a version 2 launch, and Claude Code puts them into its model's first request.

# h311 gateway walk: what the product answers where something of `host_records` would have to be kept

Build: `/data/tsw/checkout` at `2879a1446` (already built), `target/release/eidnara-host gateway` over
`target/release/examples/direct_host_fixture --state-root <scratch>/d`, on this host (`uname -m`: x86_64), 30 December 2026.
Each act ran once for each version in one walk; the walk ran twice in full (`bun walk.ts <scratch>`), and the rows quote the
second run, whose every line stands in `transcript.md` and `transcript.jsonl`. The first run had no rows 14i to 14o and 16;
for every other act its console lines showed the same outcome words, which I compared by reading and kept no file of.
199 request lines and launches were sent in the quoted run.

Reading the rows:

- v1 is a Bind with `"versions":[1]`, v2 one with `"versions":[1,2]`. Where a row names no version, both answered the same
  words. Workspace `ws-h311`, principal `p-h311`, host session `s-h311`, deadline 5000 ms, limit 8 (5 in the tool calls).
- The three candidates: `note-1` revision 7, `note-2` revision 3, `note-3` revision 1, each with the made-up word
  `zq311alpha` in a field. **R3** stands for the list
  `"results":[{"source":"host_records","key":"note-1","revision":7},{"source":"host_records","key":"note-2","revision":3},{"source":"host_records","key":"note-3","revision":1}]`.
- `<H>` stands for a handle of 64 hexadecimal digits. In a log line `…` stands for `"duration_us":<n>,"wait_us":<n>`.
- "Answer" is the line on standard output. "Log" is the line that the act added to the gateway's standard error.
- Class: A = a refusal that names the cause and a way on; B = a refusal that names neither; C = silence, the act done on
  less; D = silence, the act not done; E = the act done whole. The class is taken from the answer line. Where the log says
  more than the answer, the row quotes the log too.

| Act | What was sent | The answer's words | Class | For C and D: what a person would believe, and what is true |
| --- | --- | --- | --- | --- |
| 1 v1 | Bind, sources `["memory","host_records"]`, operations `["find","read"]` | `{"request_id":"b-1","version":1,"handle":"<H>","capabilities":[{"source":"memory","operations":["find","read"]},{"source":"host_records","operations":["find"],"candidates":true}],"scope":{"workspace":"ws-h311","principal":"p-h311"}}` Log: `{"event":"answered","request_id":"b-1","outcome":"bound",…}` | E for the binding, C for what it grants on `host_records` | Believed: the binding has find and read on both sources, and `host_records` is a source like `memory`. True: `host_records` is served for `find` alone, which the answer shows only in the capability's `operations`; no word of a version 1 answer says that nothing of the source is kept. |
| 1 v2 | the same Bind with `[1,2]`, and once with `[2]` | `{"request_id":"b-1","version":2,"handle":"<H>","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-h311","principal":"p-h311"}}` (the same for `[2]`). Log as v1: `"outcome":"bound"`, no capability | E for the binding, C for what it grants on `host_records` | Believed: find and read on both sources. True: as v1. The one word on keeping is `"retention":"transient"`; what it means stands in the contract document alone. |
| 2 | Find of `["host_records"]`, query `zq311alpha`, the 3 candidates | `{"request_id":"f-2",R3,"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}` Log: `"outcome":"complete"` | E | |
| 3 | Read, `source: "host_records"`, key `note-1`, revision 7 (a result of act 2) | `{"request_id":"r-3","outcome":"denied"}` Log: `{"event":"answered","request_id":"r-3","outcome":"denied",…}` | B | |
| 4 | Read, `source: "memory"`, key `note-1`, revision 7 | `{"request_id":"r-4","outcome":"missing"}` | B | |
| 5a | the Find of act 2 without the `candidates` member | `{"request_id":"f-5a","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}` | D | Believed: the records sent a minute ago were searched whole, are current, and none holds the word. True: nothing was searched. The provider holds no candidate of the earlier Find, and `complete` speaks of this request's candidates, of which there are none. |
| 5b | the Find of act 2 with `"candidates":[]` | `{"request_id":"f-5b","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}` | D | As 5a. The answer is the same line but for its id, so an empty list and an absent member cannot be told apart from a search that found nothing. |
| 6a | Find of `["memory"]` for `zq311alpha`, behind acts 2 to 5 | `{"request_id":"f-6a","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}` | E as a search of `memory` | (No candidate came back. The control 6d shows that this Find does search `memory`.) |
| 6b | Find of `["memory","host_records"]` for the word, no candidates | `{"request_id":"f-6b","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"}]}` | D for `host_records` | Believed: both sources were searched whole and nothing matched. True: `memory` was searched; of `host_records` nothing was, since no candidate came with the request. |
| 6c | the Find of 6b with the 3 candidates | `{"request_id":"f-6c",R3,"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"}]}` | E | |
| 6d to 6f | controls: Find of `memory` for the seeded memory's word `qc311control`; Read of its key under `memory`; Read of its key under `host_records` | 6d v1: `"results":[{"source":"memory","key":"mem_e96d846425e58d5740d3c340b5ea82ec","revision":1,"label":"inferred"}]`, `memory` `complete`, `current` (v2 adds `"provenance":{"scope":"workspace"}`). 6e: `"outcome":"content"` with the summary `the harbor opens at six qc311control`. 6f: `{"request_id":"r-6f","outcome":"denied"}` | E, E, B | |
| 7 Bind | Bind, sources `["memory","host_records"]`, operations `["find","read","write"]` | The bound answer of act 1 for the same version: the capability of `memory` lists `["find","read"]`, and the answer holds no `unsupported` member. | C | Believed: the binding can write, since Bind took the word `write` and said nothing. True: this build serves no `write`; the only sign is that `write` is absent from the `operations` of the `memory` capability. |
| 7a | `write` with `put`, `source: "host_records"`, summary = the field of `note-1` | `{"request_id":"w-7a","outcome":"denied"}` Log: `"outcome":"denied"` | B | |
| 7b | `write` with `put`, `source: "memory"`, summary `the host's record note-1 said: zq311alpha the staging key rotates on Fridays` | `{"request_id":"w-7b","outcome":"denied"}` | B | |
| 7c | Find of `["memory"]` for the word behind the two writes | `{"request_id":"f-7c","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}` | E (nothing was written) | |
| 8a | `reach` (Bind listed `team`, `reach`, `end`) with the entry `{"source":"host_records","workspace":"ws-h311-other"}` | `{"request_id":"h-8a","refusal":"malformed_request"}` Log: `"outcome":"malformed_request","fault":{"what":"out_of_range","member":"sources"}` | B | |
| 8b | `reach` with the entry `{"source":"team","workspace":"ws-h311-team"}` | v2: `{"request_id":"h-8b","outcome":"reached"}`. v1: `{"request_id":"h-8b","outcome":"denied"}` | v2 E, v1 B | |
| 8c | Find of `["team","host_records"]` with the 3 candidates | v2: `{"request_id":"f-8c",R3,"sources":[{"source":"team","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"}]}`. v1: the same results, with `{"source":"team","outcome":"denied"}` | E for `host_records` | |
| 8d | Find of `["team","host_records"]` with one candidate whose `source` is the alias `team` | `{"request_id":"f-8d","refusal":"malformed_request"}` Log: `"fault":{"what":"not_served","member":"candidates"}` | B | |
| 8e | `end` with `source: "host_records"` | `{"request_id":"e-8e","refusal":"malformed_request"}` Log: `"fault":{"what":"out_of_range","member":"source"}` | B | |
| 8f | Find of `host_records` with the 3 candidates behind 8e | `{"request_id":"f-8f",R3,"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}` | E | |
| 8g, 8h | `end` with `source: "team"`; `end` without `source` | v2: `{"request_id":"e-8g","outcome":"ended"}`, `{"request_id":"e-8h","outcome":"ended"}`. v1: `"outcome":"denied"` for both | v2 E, v1 B | |
| 8i | Find of `host_records` with the 3 candidates behind 8h | v2: `{"request_id":"f-8i","results":[],"sources":[{"source":"host_records","outcome":"denied"}]}`. v1: R3, `complete`, `current` | v2 B (the binding is ended), v1 E | |
| 9 Bind | Bind with operations `["find","read","capture"]` (v2, v1) and `["find","read","capture","infer"]` (v2) | The bound answer of act 1 for the same version in all three. None holds an `unsupported` member, and the capability of `memory` lists `["find","read"]`. | C | Believed: capture is on for the binding. True: this build serves no capture; the only sign is that `capture` is absent from the `operations` of the `memory` capability. |
| 9a | `capture` with `offer`: part `p-1` `by: "tool"` with the marker text, part `p-2` `by: "user"` with the word `zq311userpart` | `{"request_id":"c-9a","outcome":"denied"}` Log: `"outcome":"denied"` (the same with `infer` listed, and under v1) | B | |
| 9b | `capture` with `offer`: the part `by: "tool"` alone | `{"request_id":"c-9b","outcome":"denied"}` | B | |
| 9c | `capture` with `work: {}` | `{"request_id":"c-9c","refusal":"malformed_request"}` Log: `"fault":{"what":"unknown_member"}` | B | |
| 9d, 9e | Find of `["memory"]` for `zq311alpha` and for `zq311userpart` behind the offers | `"results":[]`, `memory` `complete`, `current` in both | E (nothing was kept) | |
| 10a | Bind (first line of a new gateway) with the top-level member `"retention":"durable"` | `{"request_id":"b-10a","refusal":"malformed_request"}` Log: `{"event":"answered","request_id":"b-10a","outcome":"malformed_request","fault":{"what":"unknown_member"},…}` | B | |
| 10b | Bind whose `sources` is `[{"source":"host_records","retention":"durable"},"memory"]` | `{"request_id":"b-10b","refusal":"malformed_request"}` Log: `"fault":{"what":"wrong_type","member":"sources"}` | B | |
| 10c | Bind whose `sources` is `["host_records",{"source":"memory","retention":"transient"}]` | `{"request_id":"b-10c","refusal":"malformed_request"}` Log: `"fault":{"what":"wrong_type","member":"sources"}` | B | |
| 10d | a well-formed Bind on the same gateway behind 10a to 10c | bound, as act 1 (`"version":1` or `2`, a handle). So the three refused Binds made no binding: a gateway that held one would answer `already_bound`. | E | |
| 10e | Find of `["host_records"]` with the 3 candidates and a top-level `"retention":"durable"` | `{"request_id":"f-10e","refusal":"malformed_request"}` Log: `"fault":{"what":"unknown_member"}` | B | |
| 10f, 10g | the Find of 10e under the handle `no-such-handle`; the Find of act 2 under that handle | 10f: `{"request_id":"f-10f","refusal":"malformed_request"}`. 10g: `{"request_id":"f-10g","results":[],"sources":[{"source":"host_records","outcome":"denied"}]}`. So the member is refused ahead of the handle. | B, B | |
| 10h | Find of `["host_records"]` whose first candidate holds `"retention":"durable"` | `{"request_id":"f-10h","refusal":"malformed_request"}` Log: `"fault":{"what":"unknown_member"}` | B | |
| 10i | Find of `["memory"]` with a candidate whose `source` is `memory` | `{"request_id":"f-10i","refusal":"malformed_request"}` Log: `"fault":{"what":"not_served","member":"candidates"}` | B | |
| 10j | Find of `["memory","host_records"]` with a candidate whose `source` is `memory` | `{"request_id":"f-10j","refusal":"malformed_request"}` Log: `"fault":{"what":"not_served","member":"candidates"}` | B | |
| 10k | Read of `host_records` `note-1` with `"retention":"durable"` | `{"request_id":"r-10k","refusal":"malformed_request"}` Log: `"fault":{"what":"unknown_member"}` (without the member, act 3 answers `denied`) | B | |
| 10l | `write` with `put` to `memory` and `"retention":"transient"` | `{"request_id":"w-10l","refusal":"malformed_request"}` Log: `"fault":{"what":"unknown_member"}` (without the member, act 7b answers `denied`) | B | |
| 10m, 10n | `capture` with `offer` whose part holds `"retention":"transient"`; the same member at the top level | `{"request_id":"c-10m","refusal":"malformed_request"}`, `{"request_id":"c-10n","refusal":"malformed_request"}` Log: `"fault":{"what":"unknown_member"}` for both | B | |
| 10o, 10p | behind the refusals: Find of `["memory"]` for the word; Find of `host_records` with the 3 candidates | 10o: `"results":[]`, `memory` `complete`, `current`. 10p: R3, `complete`, `current` | E, E | |
| 11a Bind | Bind, sources `["host_records"]` alone, operations `["read"]` | The bound answer of act 1 for the same version, capability for capability; v2 holds no `unsupported` member. | C | Believed: bound, so a Read of `host_records` is served. True: this binding serves no request at all, as the next two rows show; the answer shows it only to a host that sets its own `operations` against the capability's `["find"]`. |
| 11a | under it: Find of `host_records` with the 3 candidates; Read of `note-1` | `{"request_id":"f-11a","results":[],"sources":[{"source":"host_records","outcome":"denied"}]}`; `{"request_id":"r-11a","outcome":"denied"}` | B, B | |
| 11b Bind | Bind, sources `["host_records"]` alone, operations `["find","read","write"]` | The bound answer of act 1 for the same version; no `unsupported` member. | C | Believed: find, read and write of `host_records`. True: find alone. |
| 11b | under it: Find with the 3 candidates; Read of `note-1`; `write` naming `host_records`; `write` naming `memory` | Find: R3, `complete`, `current`. `{"request_id":"r-11b","outcome":"denied"}`; `{"request_id":"w-11b","outcome":"denied"}`; `{"request_id":"w-11c","outcome":"denied"}` | E, B, B, B | |
| 12a | a new gateway process, the Bind of act 1; Read of `host_records` `note-1` revision 7 | `{"request_id":"r-12a","outcome":"denied"}` | B | |
| 12b | Read of `memory` `note-1` revision 7 | `{"request_id":"r-12b","outcome":"missing"}` | B | |
| 12c | Find of `["host_records"]` for the word, no candidates | `{"request_id":"f-12c","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}` | D | Believed: after the restart the host's records are still searchable and none matches. True: no gateway holds anything of an earlier Find; nothing was searched. |
| 12d | Find of `["memory","host_records"]` for the word, no candidates | `"results":[]`, with `complete` and `current` for `memory` and for `host_records` | D for `host_records` | As 12c. |
| 13a | a bound gateway; the fixture daemon ended (SIGTERM, exit 0) and started again under the same data root; then Find of `["host_records"]` with the 3 candidates | `{"request_id":"f-13a-1",R3,"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}`; the gateway still ran, and its log held no line of the restart | E | |
| 13a-2 | then Find of `["memory","host_records"]` with the 3 candidates | `{"request_id":"f-13a-2","results":[],"sources":[{"source":"memory","outcome":"unavailable"},{"source":"host_records","outcome":"unavailable"}]}` Log: `"outcome":"unavailable"`, then `{"event":"daemon_lost"}`; the gateway exited with status 1 | B | |
| 13a-3 | then the Find of 13a once more | no answer line: standard output had ended (exit status 1) | B | |
| 13b | a bound gateway; the daemon ended and not started; Find of `["host_records"]` with the 3 candidates | `{"request_id":"f-13b-1",R3,"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}` | E | |
| 13b-2 | then Find of `["memory"]` for the seeded word; then the daemon started again and the Find of 13b once more | `{"request_id":"f-13b-2","results":[],"sources":[{"source":"memory","outcome":"unavailable"}]}` Log: `{"event":"daemon_lost"}`, exit status 1; the later Find got no answer line | B | |
| 16 | Bind that lists `["memory"]` alone; Find of `["memory","host_records"]` with the 3 candidates; Find of `["host_records"]` with them | `{"request_id":"f-16a","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"denied"}]}`; `{"request_id":"f-16b","results":[],"sources":[{"source":"host_records","outcome":"denied"}]}` | B | |
| 14 launch | `eidnara-host gateway --tools '<bind>'`, Bind with sources `["memory","host_records"]`, operations `["find","read"]` | No line on standard output. Log v1: `{"event":"answered","request_id":"launch","outcome":"bound",…,"mapped":false,"capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}`. Log v2: the same with `"retention":"durable"` and `"retention":"transient"` in the two capabilities and `"version":2` | E for the launch, C for `host_records` | Believed: the server offers both sources that the launch listed. True: no tool call can carry candidates, so the server can never search `host_records`; the launch's log line still lists the source with `"candidates":true`. |
| 14a | `tools/list` (the same answer line of 4,711 characters under v1 and v2) | The sentences on sources, word for word. Description of `memory_find`: "Search only the memory of the workspace bound when this server started. Pass search terms in `query`, source names in `sources` (use `["memory"]` here), and the maximum result count in `limit`." and "For `denied`, do not retry that source unchanged; for `unavailable`, retry only a limited number of times or report the gap." Its `sources` argument: "The sources to search: 1 to 16 distinct source names, each 1 to 64 bytes of lower-case ASCII letters, digits and `_`. This build serves one: pass `["memory"]`." Its schema has `"additionalProperties":false` and the properties `query`, `sources`, `limit`. `memory_read`: "The `source` of the result, copied as it stands, such as "memory". It is no file path." and "For `denied`, do not resend; ask the operator to check the binding if access was expected." The words `host_records`, `candidates`, `transient`, `retention`, `kept` and `reread` occur 0 times in the listing. | E | |
| 14b | `memory_find` `{"query":"zq311alpha","sources":["host_records"],"limit":5}` | Text block 1 (and `structuredContent`): `{"request_id":"call-1","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}`. Text block 2: "Do not resend; the binding does not allow the request." `isError` absent. Log: `"outcome":"complete"` | D in block 1, B in block 2 | Believed, from block 1: the host's records were searched whole, are current, and none matched. True: nothing was searched, and this tool can never search them. Block 2 says another thing than block 1: the report reads `complete`, the advice reads as for `denied`. Neither names the source, its class or a way on. |
| 14c | `memory_find` with `sources: ["host_records"]` and the argument `candidates` (the 3 candidates); the same with `sources: ["memory","host_records"]`; the same with `"candidates":[]` | For each, block 1: `{"request_id":"call-2","refusal":"malformed_request"}` (ids `call-2`, `call-3`, `call-4`). Block 2: "The call holds an argument that `memory_find` does not take; it takes `query`, `sources` and `limit` alone. Fix the call; the same call is refused again." `isError` true. Log: `"fault":{"what":"not_served","member":"candidates"}` | A as to the argument | (The way on that it names, the call without `candidates`, is row 14b.) |
| 14d | `memory_read` `{"source":"host_records","key":"note-1","revision":7}` | Block 1: `{"request_id":"call-5","outcome":"denied"}`. Block 2: "Do not resend; the binding does not allow the request." `isError` absent | B | |
| 14e | `memory_find` with `sources: ["memory","host_records"]`, no candidates | Block 1: `{"request_id":"call-6","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"}]}`. Block 2: "Nothing matched in the memory that this binding may read: no searched word of the query matched the `summary` or `rationale` of an unexpired record that this server can read, or the query holds no word that is searched. This server reads the one workspace that its launch named." | D for `host_records` | Believed: both sources were searched whole and nothing matched. True: `memory` alone was searched; block 2 speaks of the memory alone and says nothing of `host_records`, which block 1 reports `complete` and `current`. |
| 14f | `memory_find` with `sources: ["memory"]` for the word | Block 1: `"results":[]`, `memory` `complete`, `current`. Block 2: the sentence of 14e | E as a search of `memory` | |
| 14g | control: `memory_find` with `sources: ["memory"]` for `qc311control` | Block 1: one result, the seeded memory, `"label":"inferred"`. Block 2: "Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the bound workspace that this server can read matched." Block 3: "inferred: No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it." | E | |
| 14h | `memory_read` `{"source":"memory","key":"note-1","revision":7}` | Block 1: `{"request_id":"call-9","outcome":"missing"}`. Block 2: "Drop the key stored for that source; the record is gone, never was that source's, or is hidden from the binding." | B | |
| 14i | a launch whose Bind holds the top-level `"retention":"durable"` | No line on standard output; exit status 3. Log: `{"event":"answered","outcome":"malformed_request","fault":{"what":"unknown_member"},…}` | B | |
| 14j | a launch whose `sources` is `[{"source":"host_records","retention":"durable"},"memory"]` | No line on standard output; exit status 3. Log: `{"event":"answered","outcome":"malformed_request","fault":{"what":"wrong_type","member":"sources"},…}` | B | |
| 14k launch | a launch whose Bind lists `["host_records"]` alone | Bound: the log line of row 14 launch, with both capabilities | C | Believed: a server for the host's records. True: a server that can serve no call: rows 14k, 14m and 14n. |
| 14k | on that server: `memory_find` with `sources: ["host_records"]` | Block 1: `{"request_id":"call-1","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}`. Block 2: "Do not resend; the binding does not allow the request." | D in block 1, B in block 2 | As 14b. |
| 14l | `memory_find` with `sources: ["host_records"]` and the argument `"retention":"durable"` | Block 1: `{"request_id":"call-2","refusal":"malformed_request"}`. Block 2: "The call holds an argument that `memory_find` does not take; it takes `query`, `sources` and `limit` alone. Fix the call; the same call is refused again." `isError` true. Log: `"fault":{"what":"unknown_member"}` | A as to the argument | |
| 14m | on that server: `memory_find` with `sources: ["memory"]` | Block 1: `{"request_id":"call-3","results":[],"sources":[{"source":"memory","outcome":"denied"}]}`. Block 2: "Do not resend; the binding does not allow the request." | B | |
| 14n | on that server: `memory_read` with `source: "host_records"` | Block 1: `{"request_id":"call-4","outcome":"denied"}`. Block 2: "Do not resend; the binding does not allow the request." | B | |
| 14o | `memory_read` with the argument `"retention":"durable"` | Block 1: `{"request_id":"call-5","refusal":"malformed_request"}`. Block 2: "The call holds an argument that `memory_read` does not take; it takes `source`, `key` and `revision` alone. Fix the call; the same call is refused again." `isError` true | A as to the argument | |
| 15 | every gateway ended, the daemon ended (exit 0); `grep -rl -a -F -- <word> <place>` over the scratch directory of 50 files (the data root, each gateway's standard error, the fixture's output; the walk's scripts and transcripts stand elsewhere) | `zq311alpha`: 0 files in the data root, 0 in the logs, 0 in the whole scratch directory. `zq311userpart`: 0. The key `note-1`: 0. `rotates on Fridays`: 0. Positive controls: `qc311control` in 1 file, `<scratch>/d/eidnara/context/kernel/kernel.sqlite`; the request id `f-2` in 2 files, `<scratch>/logs/g1-v1.stderr` and `g1-v2.stderr` | as expected: 0 | |

## What the rows show

1. **Where the words `retention` and `transient` reach a host.** In the quoted run they stood in 13 lines of standard
   output, each a bound answer of version 2: `"retention":"transient"` inside the capability of `host_records` and
   `"retention":"durable"` inside that of `memory`. They stood in 0 of the 11 bound answers of version 1 and in 0 other
   answer lines. In a gateway's log they stood only in the launch line of a version 2 tool-mode server (rows 14 launch,
   14k launch). Nothing that a model is given in the tool mode holds them: the tools listing holds neither word, nor
   `host_records`, nor `candidates`, and no text block of a result does.
2. **No answer says that nothing of `host_records` is kept, and none says that the host rereads a record through its
   own access.** Both sentences stand in the contract document alone. At the moments where a person needs them the
   answers were: `denied` for a Read of a Find's result (3, 12a, 14d, 14n); `missing` for a Read of the candidate's key
   under `memory` (4, 12b, 14h); and, for a Find that carries no candidates, `complete` and `current` with zero results
   (5a, 5b, 6b, 12c, 12d, 14b, 14e, 14k). The contract's table of the caller's actions reads `complete` with zero results
   as no match, and its section on records the host owns adds that `complete` there speaks of the candidates of this
   request alone. The answer line holds neither sentence.
3. **The moment of each forbidden-retention refusal.** Every request with a member that states a class answered the one
   word `malformed_request` with its request id: Bind (10a, 10b, 10c), Find (10e, 10h), Read (10k), `write` (10l),
   `capture` (10m, 10n), and a tool-mode launch (14i, 14j: no line on standard output, exit status 3). The refusal
   stands at the shape check: ahead of the handle (10f against 10g), ahead of `denied` (10k, 10l and 10m against 3, 7b
   and 9a), and ahead of any binding (10d binds on the gateway that refused 10a to 10c). Candidates addressed to a kept
   source, `memory` (10i, 10j) or an alias (8d), answered the same word. The answer names neither the member nor the
   cause. The log names `{"what":"unknown_member"}` without the member's name, `{"what":"wrong_type","member":"sources"}`
   for an object in `sources`, and `{"what":"not_served","member":"candidates"}` for the candidates. In the tool mode a
   call with `retention` or `candidates` is told "The call holds an argument that `memory_find` does not take; it takes
   `query`, `sources` and `limit` alone." (14c, 14l), which names no argument.
4. **What was kept before a refusal: nothing that the walk could find.** No refused line returned a result, the Find of
   `memory` behind the refusals found nothing (7c, 9d, 9e, 10o), and after every process had ended the marker word, the
   user part's word, the candidate key and the candidate's other words stood in 0 of the 50 files of the scratch
   directory, where the seeded control word stood in the store's SQLite file (row 15).
5. **The two operations that would keep something are not served by this build, and Bind does not say so.** A Bind that
   lists `write` or `capture` (with or without `infer`) is bound with no `unsupported` member, and each `write` and each
   `offer` answers the bare `denied` (7a, 7b, 9a, 9b, 11b). The cause stands in the contract's section on the default
   branch's build ("No `write` yet", "No capture yet") and in the absence of the two words from the capability of
   `memory`.
6. **A Bind that grants nothing is bound without a word.** Sources `["host_records"]` with operations `["read"]` gets the
   same bound answer as any Bind, and every request under it is `denied` (11a). The tool mode binds such a launch too
   (14k).
7. **In the tool mode the two text blocks of a Find of `host_records` disagree** (14b, 14k): block 1 reports the source
   `complete` and `current` with zero results, and block 2 says "Do not resend; the binding does not allow the request."
   The README states the rule ("A well-formed Find that names no `memory` is told what a denied one is"). With `memory`
   beside it (14e), block 2 speaks of the memory alone.
8. **A daemon's restart.** A Find of `host_records` alone went on answering its results while the daemon was down and
   behind its restart (13a, 13b). The first Find that named `memory` answered `unavailable` for every source, the
   candidates' source among them, logged `daemon_lost`, and the gateway ended with status 1.

## What could not be expressed or run

- A retention class has no member in any request. The contract: "no request carries a class, and a request with a member
  that states one is refused with `malformed_request`." So each forbidden retention was sent as a member that the shape
  does not define (act 10).
- "A kept source asked to be transient after capture began" was not run: no capture begins on this build. The contract:
  "A `capture` that passes shape and ranges answers `denied`. This build refuses one that holds `work` or `result` with
  `malformed_request`."
- A `reach` and an `end` of `host_records` are outside the shape. The contract: the `source` of each is "neither `memory`
  nor `host_records`", and "No `end` ends `host_records` alone: a host that is to stop serving it forwards no Find that
  names it, or ends the binding." Rows 8a and 8e sent them all the same.
- The tool mode has no candidates. The contract: "Each call of its two tools is one Find, without `candidates`, or one
  Read under that binding".

## Limits

- One build (`2879a1446`), one host, the fixture daemon and no daemon started by `eidnara-host start` with a payload. Two
  full runs, each act once for each version in a run. No time was measured.
- Row 15 reads files as bytes. Text that a file holds compressed or encrypted would not be found; the control shows only
  that a kept summary stands as plain bytes in `kernel.sqlite`. The daemon had ended with status 0 before the search.
- The control memory came through the README's seeding mode (`gateway --seed`, with its marker file), under the
  workspace `ws-h311`.
- Not run: a harness (Pi, OpenCode, Claude Code) over the tool mode; a Bind that maps an existing project; a `versions`
  list other than `[1]`, `[1,2]` and `[2]`; memory turned off.

## Files

- `walk.ts` with `lib.ts`, `gw.ts`, `ask.ts`, `acts1.ts` to `acts4.ts`: the walk. Run it with
  `export PATH=/opt/node/line-24/bin:$PATH; bun walk.ts "$(mktemp -d "$TMPDIR/h311gw.XXXXXX")"` from this directory, then
  delete the scratch directory.
- `transcript.md`, `transcript.jsonl`: every request line, answer line and log line of the quoted run, by act and
  version. `walk.log`: the run's console.

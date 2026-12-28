# Outside seat h186 (explore, system): an investigation handed from one harness to another

A prototype branch of an outside seat of the campaign eid-1. Nothing here is for landing.

The product change (the first commit): `eidnara_memory` takes a category `FINDING` and a member `evidence`.
A finding is refused without its evidence, the evidence is kept as the decision's rationale, which every read
already serves (`content.rationale` of the contract's Read, the second line of an `eidnara_search` result), and
a search result names that line `Evidence:`. Pi and OpenCode share the code under
`packages/opencode-plugin/src/tools/eidnara-memory/`.

The second product change (`c31626570`): `eidnara_search` with no query returns the newest memories of the project,
newest first, where it answered an error; a session that takes work up asks so first and needs no word of what was
left. `tables/table-proto2.md` is its table.

The kit (this directory) runs one hand-over: harness A takes the first six steps of a twelve-step investigation
of a made-up fault in a made-up repository and ends; harness B takes it up, asks memory first, and does each
step again whose result it was not told.

- `repo.ts`: the made-up repository, what the person types, what the model states, the made-up words that count.
- `model.ts`: the scripted model of both sessions and the scripted extractor, behind the e2e package's mock provider.
- `tool-harness.ts`: a harness with tools alone, over `eidnara-host gateway --tools` and three tools of its own.
- `run.ts`: one run, `TMPDIR=<out>/t bun run.ts --a pi|oc|tool --b pi|oc|tool --variant plain|observed|guessed|explicit|seeded|proto --memory on|off --out <out>`; it writes `row.json` and every request body.
- `matrix.sh` (round 1), `matrix2.sh` (round 2 and the prototype): every run of a table, in parallel.
- What a run reads from its environment: `H186_WORDING=task` (round 1's wording), `H186_TAKE_UP` and `H186_QUERY` (what the
  second person types and the one search, for the same thing said in other words), `H186_SOURCES=1` (source capture on),
  `H186_PROBE_WORDS` (the words the gateway's Find is asked behind a run), `H186_PROBES=0` (none).
- `table.ts DIR`: the table of the runs under DIR, as Markdown. `tables/` holds the seat's tables: round 1, round 2, the prototype,
  the take-up in other words (`table-paraphrase.md`), the same with a query for the newest (`table-newest.md`), and three runs
  with source capture on.
- `probe-search.ts`: which words of the product's own find a record (the prefix of a summary, the provenance).
- `round1/`: `repo.ts` and `model.ts` as round 1 ran them (each stated result repeats the task's words).
- `proxy/h186-proxy.ts`, `env.sh`: the proxy that stood in the way of every call that leaves the host. Its
  certificate and key are made on the host (`openssl req -x509 ...`) and are not in the tree.

The daemon is the tree's `direct_host_fixture`, the gateway its release `eidnara-host`, the plugins its `dist`.
The paths inside the files are those of the seat's host. The findings are requests to the campaign's lead.

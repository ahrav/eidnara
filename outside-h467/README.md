# Outside seat h467: the name that did not take

The records of an outside seat of the campaign eid-1 (lens use, word ergonomics, the source's statement O2.5), 31
December 2026, on a host of x86_64. No gate and no lane reads this directory.

The target: every ordinary way in which a person who follows the README's sentence "name yourself in the user
configuration" believes that a name is in force and it is not. A name is the one switch between "kept for you alone"
and "the project's". Each form is one slip in writing `principal`. A person (meant name: mirel) starts a harness in a
project of the form's own, reads `/eidnara-status` and `/eidnara-memory-mark list`, types one marked sentence about
herself, and the walk then reads where the sentence stands and what a second person (bren, named correctly) and a
session with no name are given.

## What stands here

- `runs/tip-pi/`: 45 forms in Pi 1.10.0 at the default branch's tip `77cc66a206`. `walk-1-part{0,1,2}` hold 34 forms,
  `walk-2` ten more, `walk-3-json-alone` one control. Each `.md` is the whole record of its forms, word for word; each
  `.tsv` is one row a form.
- `runs/tip-opencode/`: 10 of the forms in OpenCode 1.19.6 (`opencode serve`), at the same tip.
- `runs/tip-pi-second-run/`: a second run of 14 of the forms at the tip (the twelve in which the statement was not
  met, and two controls), on a build of the tip's plugins; 14 of 14 rows equal those of the first run.
- `runs/prototype-pi/` and `runs/prototype-opencode/`: 22 and 7 of the forms on this branch's prototype, behind its
  first three commits. `runs/prototype-doctor/`: 6 forms behind the fourth, for doctor's line on the name.
- `runs/prototype-head-pi/` and `runs/prototype-head-opencode/`: all 45 forms in Pi and 10 in OpenCode at the
  prototype's head of code `9a3d51568e`; `table-pi-proto-head.md` and `table-oc-proto-head.md` are their tables.
- `runs/way-back/`: the README's means to undo a slip for one sentence, for two forms (`H467_REPAIR=1`).
- `table-pi-tip.md`, `table-pi-proto.md`, `table-oc-tip.md`, `table-oc-proto.md`: the tables that `table.awk` and
  `table-oc.awk` make of the `.tsv` files.
- `requests/`: the seat's requests to the campaign's lead as filed: the bet, the findings, the result tables and the
  result note.

## How a run is made

The walks are `packages/e2e-tests/scripts/outside-h467-name-slips.ts` (Pi) and
`packages/e2e-tests/scripts/outside-h467-name-slips-opencode.ts` (OpenCode). They need what the package's own Pi and
OpenCode tests need: the daemon's `direct_host_fixture`, both plugins built, the pinned OpenCode and Node.js on the
path. The model is scripted: the extractor quotes each marked sentence, and nothing else is asked of a model.

```
cd packages/e2e-tests
TMPDIR=<a short directory of the run's own> H467_OUT=<file>.md bun scripts/outside-h467-name-slips.ts
TMPDIR=<a short directory of the run's own> H467_OUT=<file>.md bun scripts/outside-h467-name-slips-opencode.ts
```

`H467_ONLY=id,id` walks the named forms alone, and `H467_PART=k/n` every n-th form from the k-th, for runs side by
side. A table: `awk -F'\t' -f table.awk <file>.md.tsv | sort`.

## What the prototype changes

- A `principal` in the form of a token that nothing replaces (`$NAME`, `${NAME}`, `$(command)`, `%NAME%`, `<your
  name>`, `{ENV:NAME}`, `{env.NAME}`) is refused as a name that cannot be read is, with a sentence of its own.
- Where no name is in force and a file that is not read writes one (the project's `.eidnara/eidnara.jsonc`, an
  `eidnara.json` beside the `eidnara.jsonc`, the file under `$HOME/.config` while `XDG_CONFIG_HOME` names another
  directory), the load carries a warning that names the file. Pi shows it at a session's start; the plugin's log and
  `eidnara doctor` hold it for both harnesses.
- Both doctors print the name that a session started now goes by, in quotes, or `Name: none`.
- An address in angle brackets, such as `<alice@example.com>`, stays a name.

## Limits

One run a form, on one host, with debug builds and a scripted model. Pi is driven over its RPC mode and OpenCode as a
server with no terminal attached, so what a terminal draws was not read. The notice of OpenCode's terminal at its start
is known from the code alone.

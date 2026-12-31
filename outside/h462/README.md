# Outside seat h462 (use, ergonomics; O5.3): who else edits this history?

The operator's road by which Eidnara finds, names and removes a second editor of the session history that it
edits itself, on `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d` (x86_64, OpenCode 1.19.6,
`@tarquinen/opencode-dcp` 3.2.2). The findings are the files under `requests/`; this directory holds what they
rest on.

- `m-run.sh <state>`: one state of a second editor in a scratch home, then `eidnara doctor`, `opencode debug config`,
  `eidnara doctor --force`, and both again. Records: `m/<state>/`. `m-sum.sh <state>...` prints them side by side.
- `s-run.sh <state>`: `eidnara setup --harness opencode` at a pseudo-terminal in a fresh home. Records: `s/<state>/`.
- `notice.ts`: the notice that the plugin's own functions give for a state's files.
- `packages/e2e-tests/outside-h462/two-editors.ts`: one OpenCode session over the repository's runner, read at the
  provider, in arms that differ by one file or one plugin entry. Records: `r/<run>/<arm>.json` with the plugin's log.
- `shape.sh <record> <turn>`: the messages of one turn's request, first words of each.

The scripts name the seat's scratch directory; change `S=` and `R=` at their heads to run them elsewhere.

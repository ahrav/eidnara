OUTSIDE use: a list that stands twice in the person's file loses its first half, the text is kept, and the session does not say so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h348 (use, usability), 30 December, for the source's statement O3.3. **The run:** origin/main `3f3e86067` installed by the README's Install block, host x86_64, Pi 1.10.0 (RPC mode), OpenCode 1.19.6 (`opencode serve`, and its terminal under tmux for the start notice), a scripted model. A tool's result holds a made-up word that stands nowhere in its call; "stands" is `grep -rlaF <word>` over `$XDG_DATA_HOME/eidnara` and `.eidnara-coordination`. Controls: no list, both words in `eidnara/context/store.db-wal`; `["bash"]`, the shell's word in no file.

**What I did.** A person who already listed one tool adds a second block for another tool below, in place of a second entry:

```jsonc
"retention": { "transient_tools": ["bash"] },
"retention": { "transient_tools": ["read"] },
```

and three neighbours of it: the list first and an empty block last (`"retention": { … ["bash"] }, "retention": {}`), the empty block first, and `transient_tools` twice inside one block (`["bash"]`, then `[]`).

| What stands in the file | Pi: shell's word / read's word | OpenCode: shell's word / read's word | Pi's session | OpenCode | Doctor, both |
|---|---|---|---|---|---|
| two blocks, `["bash"]` then `["read"]` | 1 file / none | 1 file / none | no notice at the start, no line in `/eidnara-status` | server: no toast | `WARN [user config] …/eidnara.jsonc: retention stands more than once. Only the last one counts, and nothing of the others does.` |
| `["bash"]`, then `{}` | 1 file / 1 file (runs `pw08ax`, `pcw08ax`) | 1 file / 1 file | nothing | server: nothing; terminal: the start toast of about 5 s with the doctor's sentence | the same WARN, `PASS 8 / WARN 1 / FAIL 0` (Pi), `PASS 10 / WARN 1 / FAIL 0` |
| `{}`, then `["bash"]` | none / 1 file | none / 1 file | nothing | nothing | the same WARN |
| one block, `transient_tools` `["bash"]` then `[]` | 1 file / 1 file | 1 file / 1 file | nothing | nothing | `… retention.transient_tools stands more than once. Only the last one counts, and nothing of the others does.` |

So the two readers agree with each other (the last one counts), and the tool that the person listed first is kept: `zqq08db1` in `eidnara/context/store.db-wal`, `zqr08db1` the same; warm and cold start alike (`p-w08a.row`, `p-cw08a.row`). A Pi session shows nothing at all; the sentence stands in the plugin's log (`$TMPDIR/eidnara-<uid>/pi/eidnara.log`, 6 lines), in the daemon's log ("daemon: config warning: config file …: /retention stands more than once. …", 2 lines a pass) and in the doctor. In OpenCode's terminal the same sentence is one start toast that I saw at second 5 and no longer at second 11 (`r-tui4.t5.txt`); the shell's word then stood in `eidnara/context/store.db`. No surface holds the word "transient", "tool" or "kept" for it.

**Against the statement and the documents.** README, Configuration: "Where Eidnara cannot read the list, or cannot read your file whole, it takes every tool for listed". Here it reads half of what the person wrote and takes the other half for nothing, which is the one outcome among the ways of this walk (the result table has them) in which a tool that stands, rightly spelled, in the one file that both readers read is kept. The neighbour rule goes the other way: a second key inside the block (`"retention": { "transient_tools": ["bash"], "note": "…" }`) lists every tool, with the daemon's comment "A misspelled key can be the list that the user wrote" (`crates/daemon/src/transient.rs`, `names`); a block written twice can be that list as well.

**Where it stands in the code.** The daemon notes each repeated key as a warning and nothing more (`repeated_keys` of `TierConfig`, `crates/daemon/src/config.rs`; `TierConfig::transient_tools` reads the parsed value, in which the last key has won). The plugins do the same in `faultOf` (`packages/opencode-plugin/src/config/transient-tools.ts`), over `parseConfigJsonc`. Pi shows the loader's warnings on a list that cannot be read and on an unresolved configuration, and not this one.

**What I would change.** Count `/retention` or `/retention/transient_tools` standing more than once as a list that cannot be read, in both readers, with the cause "retention stands more than once": every tool is then listed, and the three surfaces that already speak for an unread list (Pi's notice and status, OpenCode's start toast, the doctor) say so in the words that name tools. That is one more arm in `names` and in `faultOf` and one row in the shared fixture `packages/opencode-plugin/src/config/__fixtures__/transient-tools.json`. The lesser change: leave the last-one-counts rule and have the warning name what it costs ("…, so the tools that an earlier `retention` lists are kept"), and show it in a Pi session.

**Limits.** One run a cell (the first two rows twice, warm and cold, for Pi); a scripted model; OpenCode's terminal opened for the second row alone. Records: `~/research/outside/h348/run/p-w08a.row`, `p-w08b.row`, `p-w08c.row`, `o-w08a.row`, `o-w08b.row`, `o-w08c.row`, `p-cw08*.row`, `q-w08d.record`, `r-w08d.record`, `r-tui4.t5.txt`.

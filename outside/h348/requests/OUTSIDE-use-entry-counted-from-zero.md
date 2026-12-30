OUTSIDE use: the cause of an unread list counts its entries from zero, so the person is sent to the entry before the faulty one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h348 (use, usability), 30 December, for the source's statement O3.3 (the repair of a list that cannot be read, by the words shown). **The run:** origin/main `3f3e86067` installed by the README's Install block, host x86_64, Pi 1.10.0 (RPC mode), OpenCode 1.19.6 (`opencode serve`), a scripted model; rows w12 and w14 of `OUTSIDE-use-table-1-ways.md`, warm and cold, both harnesses.

**What I did and saw.** The person's file holds `"retention": { "transient_tools": ["bash", "ba*sh"] }`: the second entry is no name. Pi's warning at the start, the last line of its status and the doctor of both harnesses read, word for word:

"…/eidnara.jsonc: entry 1 of /retention/transient_tools is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again"

With `["bash", "read", "bash"]`: "entry 2 of /retention/transient_tools repeats an earlier one, …". With `["*"]`: "entry 0 of /retention/transient_tools is not a tool name …". So the count starts at zero. A person reads "entry 1" as the first entry, which is `bash` and is right, and the sentence gives no other hold: by design it shows nothing of the entry itself ("The error names the first fault and nothing of the entry", `names` in `crates/daemon/src/transient.rs`). In a list of the 64 entries that the schema allows, the faulty one is one further down than the number says.

**Where the documents stand.** Neither the README's paragraph on the list (Configuration, "A transient tool is one whose results Eidnara does not keep. …") nor the schema's description of `retention.transient_tools` (`assets/eidnara.schema.json`) says how entries are counted; the paragraph holds the word once ("nothing tells you that an entry matches no tool").

**Where it stands in the code.** `names` in `crates/daemon/src/transient.rs` (`format!("entry {index} of /retention/transient_tools {what}")` over `enumerate()`), `faultOf` in `packages/opencode-plugin/src/config/transient-tools.ts` (`entry ${index} of …` over `entries.entries()`), and the rows of `packages/opencode-plugin/src/config/__fixtures__/transient-tools.json` that hold the words ("entry 2 of /retention/transient_tools repeats an earlier one" for the third entry).

**What I would change.** Count from one in both readers and the fixture, or keep the index and say what it is: "entry 1 (the second) of …". The second keeps a JSON pointer's count for a reader who knows it and costs four words.

**Limits.** A wording finding: the file is refused rightly and every tool's result is left out in all four rows of each way (0 files hold a word). Records: `~/research/outside/h348/run/p-w12.row`, `p-w14.row`, `p-w26.row`, `o-w12.row`, `o-w14.row`.

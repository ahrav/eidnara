// make-rules.ts (seat h260): writes RULES.md from the checker's own rule list, the two lookups of the product's source
// (which line makes a rule true, what breaks it, where the daemon checks it) and the seat's notes.
//   bun make-rules.ts LOOKUP_A.md LOOKUP_B.md > RULES.md
import { readFileSync } from "node:fs";
import { join } from "node:path";

const source = readFileSync(join(import.meta.dir, "rootcheck.ts"), "utf8");
const rules: { id: string; kind: string; title: string }[] = [];
const pattern = /\n {8}id: "([A-Z]\d\d)",\n {8}kind: "(\w+)",\n {8}title: "((?:[^"\\]|\\.)*)",/g;
for (let match = pattern.exec(source); match; match = pattern.exec(source)) rules.push({ id: match[1], kind: match[2], title: match[3].replace(/\\`/g, "`") });

const blocks = new Map<string, string[]>();
for (const file of process.argv.slice(2)) {
    let id: string | undefined;
    let keep = false;
    for (const line of readFileSync(file, "utf8").split("\n")) {
        const head = /^### ([A-Z]\d\d) /.exec(line);
        if (head) {
            id = head[1];
            blocks.set(id, []);
            keep = false;
            continue;
        }
        if (line.startsWith("## ")) id = undefined;
        if (!id) continue;
        if (line.startsWith("- ")) keep = /^- (Made true by|Can be broken by|Checked by the daemon|Document):/.test(line);
        if (keep && line.trim() !== "") blocks.get(id)?.push(line);
    }
}
const notes: Record<string, string> = {
    K02: "The checker flags an absent record beside a log with commits; the product makes the record at its next open.",
    K05: "The checker's first form also flagged two objects replaced by one. The product folds a correction into a live survivor, so that test went; the note counts such folds.",
    K06: "An end by an artifact's deletion is logged under the digest; the checker accepts that event.",
    K09: "Residue until the collector's pass, which takes an unnamed file once it is an hour old.",
    K10: "The checker flags a file only behind the collector's 14 days, read against the store's own newest commit; inside them it counts the files and their bytes in its note.",
    K13: "The checker counts an event of a live memory and an admission of a live subject as naming the evidence. What it then flags is what the product ends nowhere: the evidence rows of a memory's descriptors behind a correction or a retirement.",
    K14: "A purge ends cited evidence by design (the property document cited). The checker names it all the same: the memory's citation then leads to no text.",
    K15: "After the lookup the rule was split. K15 keeps the half the consumer enforces; K25 carries the other half as a note, since a consumer that has just registered walks the standing memories in slices.",
    K17: "The kernel keeps no such pairing, so the rule is residue: an approval that approves nothing live. The note counts live memories whose approval has ended.",
    K21: "A restore through the kernel's own backup sets the fence to the restoring store's lease epoch. No road of the daemon that the seat drove does that.",
    M02: "`pass_trace` and `transform_session_roots` are left out: a pass that was received and never committed writes them alone.",
    Q01: "A job marked at a commit behind its receipt's is accepted (the tip of the moment at which a held receipt was met); the note counts them.",
    Q03: "The join takes the first 64 characters of the queue's `project`, which is the reader key (the digest, or the digest and a principal's term).",
    X01: "The join includes the harness: a delete is per project, harness and session.",
    S01: "Run by the seat: the daemon notices this at its start and refuses the search (`no_family`); it repairs nothing, and no `search` command of the launcher brings the search back (finding `restore-leaves-search-dead`).",
    S06: "Only descriptors that carry an occurrence id are counted.",
    S08: "The note splits typed messages (a later pass takes them) from the other classes (kept until the family is rebuilt).",
    S10: "Left out: the two classes found by words alone, a projection with no vector generation, and a row whose kernel object has ended.",
};
const byHand: Record<string, string[]> = {
    K25: [
        "- Made true by: the consumer `claim-sources` publishes a memory's descriptors in a later commit of its own (`crates/daemon/src/claim_sources.rs:1329`), from the commit log behind its checkpoint and, behind a registration, from a walk of the standing memories in slices (`claim_sources.rs:646`).",
        "- Can be broken by: no crash is needed: a memory committed between the consumer's release and its next registration is written by that walk, and the checkpoint can stand beyond it meanwhile. Seen in 7 of 445 killed roots (8 memories), each gone behind the next start.",
        "- Checked by the daemon: at a use, by the consumer's next pass; nothing at start beyond that pass.",
        "- Document: `docs/search-projection.md:12`; `docs/properties/canonical-positive-claim-projection/catalog.md:397`.",
    ],
    E01: [
        "- Made true by: the calls of the erase itself: behind its commit and on each repeat the daemon ends the descriptors and evidence published from the record's text, removes their artifacts and waits for the search projection, and answers `pending` until a call finds all of it done (`docs/host-wire-protocol.md`, section 7.16; `crates/daemon/src/kernel_routes/erase.rs:229-232`, the cause `search_projection` at `:271`).",
        "- Can be broken by: no crash is needed: a caller that does not repeat the erase to `done`. Run by the seat: 12 of 16 erases cut by a kill left the words in an object file and in the search file behind the next start (finding `erase-owed-nowhere`).",
        "- Checked by the daemon: at a use, by the next call of the same erase alone; the daemon \"stores nothing of\" the state it computes, so no start and no pass goes on with it.",
        "- Document: `docs/host-wire-protocol.md` section 7.16 (\"`done` says four things and no more\").",
    ],
    S13: [
        "- Made true by: the lifecycle writes its intent record first (`search-lifecycle/intent.json`, beside `eidnara` in the data root) and the kernel's commit of the attempt and of its consumer follows; a restart \"resumes it as recorded\" (`docs/search-projection.md:33`).",
        "- Can be broken by: a kill or a stop between the record's write and the kernel's commit (2 of 445 killed roots before the next start and 3 behind it, each gone by the next kill's copy: the lifecycle goes on); and, for good, a copy of `eidnara` or of `eidnara/context` put back without `search-lifecycle`: the kernel that returns never held the attempt (findings `restore-leaves-search-dead`, `restore-context-variant`, `restore-control`).",
        "- Checked by the daemon: at a use, by the lifecycle's slice loop, which reports `replacement contract mismatch` and stops; it repairs nothing where the kernel is older than the record.",
        "- Document: `docs/search-projection.md:33` (the record \"fixes the cause, attempt identity, consumer binding, allowance, and deadline\").",
    ],
    S14: [
        "- Made true by: a rebuild's slice that reaches the tip completes the attempt and the record moves under `current`; \"each slice that stops before the family reaches the tip spends one episode, so a record whose slices keep stopping short is blocked once its allowance is spent\" (`docs/search-projection.md:181-183`). The allowance is 3 and an undisturbed rebuild spends 2.",
        "- Can be broken by: daemon lives that end inside a rebuild's slice. Every start behind a stop that left the family behind the tip begins a rebuild (cause `CatchUpHoldLost`); two SIGKILLs in a row, each at the moment the record showed its next episode (5.0 to 5.1 s behind a start), left the rebuild of a root of 250 memories one episode short, and the third life spent the last (finding `search-frozen-behind-short-lives`; one such kill is survived). In the kill runs the search checkpoint of all eight lineages stood still from kill 19 to 27 on, through the 28 to 37 kills and starts that followed.",
        "- Checked by the daemon: at a use, by the slice loop, which reports `did not advance: every episode of the allowance is consumed` in the search's status and refuses admission (`no_family`) or keeps serving the selected family; `search rebuild` then answers `not_current`. A record with no staged seed is renewed when its deadline (4 hours) passes; one with a staged seed is left for the operator.",
        "- Document: `docs/search-projection.md:176-185` and its section \"Expiry and renewal\".",
    ],
    Q05: [
        "- Made true by: step 2 of `session.delete` deletes the session's waiting jobs with its other rows in one transaction (`crates/memory-store/src/lib.rs:9697-9742`, called at `crates/daemon/src/lib.rs:8490-8491`), and the gate of deleted sessions refuses a later capture of the id (`crates/daemon/src/lib.rs:8498`; `crates/daemon/src/memory_capture/deleted.rs:27-45`).",
        "- Can be broken by: a kill between the kernel step (`crates/daemon/src/lib.rs:8473`) and the Memory Store step (`:8490`): the jobs stay, the gate is memory only (\"A daemon that starts again keeps none\", `deleted.rs:29-31`), and the capture worker of the next start reads and stores them. Run by the seat: 30 live memories from one such session (finding `half-delete-comes-back`).",
        "- Checked by the daemon: nowhere found. The repair of the delete is the caller's next `session.delete` (`crates/daemon/src/lib.rs:8409`); nothing ends a memory that was stored meanwhile.",
        "- Document: `docs/host-wire-protocol.md:1309` (the 4,096 ids, forgotten at a stop).",
    ],
};
const kinds: Record<string, string> = { break: "break", residue: "residue", info: "note" };
const out: string[] = [];
for (const rule of rules) {
    out.push(`### ${rule.id} (${kinds[rule.kind]}) ${rule.title}`, "");
    const block = byHand[rule.id] ?? blocks.get(rule.id);
    if (block && block.length > 0) out.push(...block);
    else out.push("- Not looked up.");
    if (notes[rule.id]) out.push(`- Seat's note: ${notes[rule.id]}`);
    out.push("");
}
console.log(out.join("\n"));
console.error(`${rules.length} rules; ${rules.filter((rule) => !(byHand[rule.id] ?? blocks.get(rule.id))).map((rule) => rule.id).join(",") || "none"} without a block`);

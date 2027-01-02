// custody-sheet.ts: a read-only sheet for the records of one export file (`eidnara-host workspace export`), as an
// evidence room keeps it: one line for each hand that wrote a revision, and `not recorded` where the file holds no tag.
// It reads the file alone. Usage: bun run custody-sheet.ts <export.jsonl> [key] [--names a,b,...]
// The file names a person by a digest; behind --names stand guesses, and a guess that the digest confirms is printed.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

interface Line {
    object_id: string;
    replaces?: string;
    revision: number;
    lineage: string;
    source_kind: string;
    summary: string;
    rationale: string;
    state: string;
    own?: string;
    author?: string;
}

const args = process.argv.slice(2);
const at = args.indexOf("--names");
const guesses = at < 0 ? [] : (args.splice(at, 2)[1] ?? "").split(",").filter(Boolean);
const [file, only] = args;
if (!file) throw new Error("usage: custody-sheet.ts <export.jsonl> [key] [--names a,b,...]");
/** The term of a principal's name, as `principal_term` of `crates/daemon/src/kernel_routes/project.rs` makes it. */
function term(name: string): string {
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(Buffer.byteLength(name)));
    return `principal:${createHash("sha256").update("eidnara.principal.v1").update(length).update(name).digest("hex")}`;
}
const confirmed = new Map(guesses.map((name) => [term(name), name]));
const lines = readFileSync(file, "utf8").trim().split("\n").map((line) => JSON.parse(line));
const revisions = lines.slice(1, -1) as Line[];
const NONE = "not recorded";
const short = (digest: string | undefined) =>
    digest === undefined ? undefined : confirmed.has(digest) ? `${confirmed.get(digest)} (a guess that the file's digest confirms)` : `${digest.slice(0, 18)}…`;

/** The key of each revision: the first id of its chain. */
const keyOf = new Map<string, string>();
for (const line of revisions) keyOf.set(line.object_id, line.replaces ? (keyOf.get(line.replaces) ?? line.replaces) : line.object_id);

const held = { speaker: 0, applies_to: 0, readers: 0, said: 0, written: 0, writer: 0 };
let count = 0;
for (const line of revisions) {
    const key = keyOf.get(line.object_id) ?? line.object_id;
    if (only && key !== only) continue;
    count += 1;
    let capture: Record<string, unknown> = {};
    try {
        const parsed = JSON.parse(line.rationale);
        if (parsed && typeof parsed === "object" && parsed.source === "memory_capture") capture = parsed;
    } catch {
        // A rationale that is no JSON object is a writer's plain text.
    }
    const opening = /^(User stated|Relayed text|Assistant reported|From a user message): /.exec(line.summary)?.[1];
    const speaker = typeof capture.speaker === "string" ? `${capture.speaker} (the reading's word)` : opening ? `by the summary's opening "${opening}:" alone` : undefined;
    const session = typeof capture.session === "string" ? capture.session : undefined;
    const said =
        typeof capture.said_at_ms === "number"
            ? `${new Date(capture.said_at_ms).toISOString()} (${session?.startsWith("gw-") ? "the arrival of the host's hand-in, by the contract" : "the harness's time of the message"})`
            : undefined;
    if (speaker) held.speaker += 1;
    if (line.own) held.applies_to += 1;
    held.readers += 1;
    if (said) held.said += 1;
    if (line.author) held.writer += 1;
    console.log(
        [
            `${key} revision ${line.revision} (${line.state}${line.replaces ? `, in the place of ${line.replaces}` : ""})`,
            `  written in the name of: ${short(line.author) ?? NONE}; kind of writer: ${line.source_kind}; lineage: ${line.lineage}`,
            `  speaker of the words: ${speaker ?? NONE}`,
            `  applies to: ${short(line.own) ?? "no one person (the workspace's)"}; may be read by: ${line.own ? "that person's bindings alone" : "every binding of the workspace"}`,
            `  said at: ${said ?? NONE}; written at: ${NONE}`,
            `  session: ${session ?? NONE}; message: ${typeof capture.message === "string" ? capture.message : NONE}`,
            `  words: ${line.summary}`,
        ].join("\n"),
    );
}
console.log(`\n${count} revisions. The file holds: the writer's name (a digest) on ${held.writer}, a speaker on ${held.speaker}, whom it applies to on ${held.applies_to}, who may read on ${held.readers}, a time of saying on ${held.said}, a time of writing on ${held.written}.`);

// Seat h495's small case outside ASCII: made-up records and questions in scripts whose words hold marks that carry
// Unicode's Alphabetic property and are no letter (vowel signs, for the most part). The reference function keeps such
// a word whole (`char::is_alphanumeric`), and a host that writes the document's rule in another runtime as "a letter,
// a number or `_`" (`\p{L}`, `\p{N}`), as this repository's TypeScript plugins do in their own search, splits it.
// For each question the program prints the host's terms by that rule, the terms the prototype's answer names, the
// records the gateway ranks when it is sent all of them, and the records the host's rule would have selected.
// Run: bun unicode.ts <the prototype's program>   (with EIDNARA_PROTOTYPE_TERMS=1 set by this program)
import { readFileSync } from "node:fs";
import { OMITTED } from "./terms";

const [program] = process.argv.slice(2);
if (!program) throw new Error("usage: bun unicode.ts <program>");
const home = "/home/tsw/research/outside";
const scratch = readFileSync(`${home}/scratch-path`, "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: `${scratch}/d1`, EIDNARA_PROTOTYPE_TERMS: "1" };

// The document's rule as a host in JavaScript would write it from the words "letter" and "number".
function hostTerms(query: string): string[] {
    const all: string[] = [];
    for (const piece of query.toLowerCase().split(/[^\p{L}\p{N}_]+/u)) if (piece.length >= 2 && !all.includes(piece)) all.push(piece);
    const kept = all.filter((term) => !OMITTED.has(term));
    return kept.length === 0 ? all : kept;
}
const holds = (text: string, terms: string[]) => terms.filter((term) => text.toLowerCase().includes(term)).length;

const CASES: { name: string; query: string; records: [string, string][] }[] = [
    { name: "ASCII, for comparison", query: "harbor opens", records: [["a/1", "The harbor opens at six"], ["a/2", "The crane is out of order"]] },
    { name: "Devanagari (vowel signs)", query: "\u0939\u093f\u0928\u094d\u0926\u0940 \u0928\u093f\u092f\u092e", records: [["d/1", "\u0939\u093f\u0928\u094d\u0926\u0940 \u092d\u093e\u0937\u093e \u0915\u093e \u0928\u093f\u092f\u092e"], ["d/2", "\u092c\u0902\u0926\u0930\u0917\u093e\u0939 \u091b\u0939 \u092c\u091c\u0947 \u0916\u0941\u0932\u0924\u093e \u0939\u0948"]] },
    { name: "Thai (vowel signs, no spaces)", query: "\u0e17\u0e48\u0e32\u0e40\u0e23\u0e37\u0e2d", records: [["t/1", "\u0e01\u0e0e\u0e02\u0e2d\u0e07\u0e17\u0e48\u0e32\u0e40\u0e23\u0e37\u0e2d \u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e01\u0e42\u0e21\u0e07"], ["t/2", "\u0e20\u0e32\u0e29\u0e32\u0e44\u0e17\u0e22"]] },
    { name: "Arabic (with its short vowels written)", query: "\u0645\u0650\u064a\u0646\u064e\u0627\u0621", records: [["r/1", "\u0627\u0644\u0645\u0650\u064a\u0646\u064e\u0627\u0621 \u064a\u0641\u062a\u062d \u0641\u064a \u0627\u0644\u0633\u0627\u062f\u0633\u0629"], ["r/2", "\u0627\u0644\u0631\u0627\u0641\u0639\u0629 \u0645\u0639\u0637\u0644\u0629"]] },
    { name: "German (letters alone)", query: "Stra\u00dfe \u00d6FFNET", records: [["g/1", "Der Hafen \u00f6ffnet um sechs"], ["g/2", "Die Stra\u00dfe ist gesperrt"]] },
];

const child = Bun.spawn([program, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const decoder = new TextDecoder();
const reader = child.stdout.getReader();
let pending = "";
async function ask(request: unknown): Promise<any> {
    child.stdin.write(`${JSON.stringify(request)}\n`);
    await child.stdin.flush();
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const line = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return JSON.parse(line);
        }
        const got = await reader.read();
        if (got.done) throw new Error("the gateway's output ended");
        pending += decoder.decode(got.value, { stream: true });
    }
}
const bound = await ask({ bind: { request_id: "b1", versions: [2], workspace: "ws-h495-unicode", principal: "h495", host_session: "h495-unicode", sources: ["host_records"], operations: ["find"] } });
const show = (terms: string[]) => terms.map((term) => JSON.stringify(term)).join(" ");
console.log("| case | question | the host's terms | the answer's terms | the gateway's results of all records sent, with `matched` | records the host's terms hold |");
console.log("| --- | --- | --- | --- | --- | --- |");
let asked = 0;
for (const entry of CASES) {
    const candidates = entry.records.map(([key, text]) => ({ source: "host_records", key, revision: 1, fields: [text] }));
    const got = await ask({ find: { request_id: `f${++asked}`, handle: bound.handle, query: entry.query, sources: ["host_records"], limit: 32, deadline_ms: 5000, candidates } });
    const mine = hostTerms(entry.query);
    const ranked = got.results.map((result: any) => `${result.key} (${result.matched})`).join(", ") || "none";
    const selected = entry.records.filter(([, text]) => holds(text, mine) > 0).map(([key, text]) => `${key} (${holds(text, mine)})`).join(", ") || "none";
    console.log(`| ${entry.name} | ${JSON.stringify(entry.query)} | ${show(mine) || "none"} | ${show(got.terms)} | ${ranked} | ${selected} |`);
}
child.stdin.end();
await child.exited;

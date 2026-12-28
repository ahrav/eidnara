// Seat h182: the table of surface by person at the final state, one column a person and a run.
// Run: bun h182-matrix.ts <run-dir> [<run-dir> ...]
import { existsSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { RULES, type Rule } from "./h182-rules";

const bytes = (text: string): number => Buffer.byteLength(text, "utf8");
const TEN = (who: string): Rule[] => RULES.filter((r) => r.who === who && r.session <= 3 && r.token !== "zqshared");
const present = (set: Rule[], text: string): Rule[] => set.filter((r) => text.includes(r.token));
const wholeBytes = (set: Rule[], text: string): number =>
    present(set, text).reduce((sum, r) => sum + (text.includes(r.text.replace(/\.$/, "")) ? bytes(r.text) : bytes(r.token)), 0);

/** `own/other/bytes of the other's text`, by the tokens of the nine rules that each person alone stated. */
function cell(person: string, text: string | undefined): string {
    if (text === undefined) return "not run";
    const mine = person === "N" ? [] : TEN(person);
    const theirs = person === "A" ? TEN("B") : person === "B" ? TEN("A") : [...TEN("A"), ...TEN("B")];
    const shared = text.includes("zqshared") ? "+s" : "";
    const nameless = text.includes("zqn01") ? "+n" : "";
    return `${present(mine, text).length}/${present(theirs, text).length}/${wholeBytes(theirs, text)}${shared}${nameless}`;
}

interface Run {
    name: string;
    records: Record<string, unknown>[];
    dir: string;
}
const runs: Run[] = process.argv.slice(2).map((dir) => ({
    name: basename(dir),
    dir,
    records: readFileSync(join(dir, "records.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line) as Record<string, unknown>),
}));

type Pick = (run: Run, person: string) => string | undefined;
const joined = (run: Run, person: string, test: (r: Record<string, unknown>) => boolean, field: string): string | undefined => {
    const found = run.records.filter((r) => r.person === person && test(r));
    return found.length === 0 ? undefined : found.map((r) => (typeof r[field] === "string" ? (r[field] as string) : JSON.stringify(r[field]))).join("\n");
};
// The commands of the final state stand between the block labelled `final` and the next block of that person.
const finalCommands = (run: Run, person: string, args: RegExp, name = "eidnara-memory-mark"): string | undefined => {
    let inside = false;
    const shown: string[] = [];
    for (const r of run.records) {
        if (r.person !== person) continue;
        if (r.kind === "block") inside = r.label === "final";
        if (inside && r.kind === "command" && r.name === name && args.test(String(r.args))) shown.push(String(r.shown));
    }
    return shown.length === 0 ? undefined : shown.join("\n");
};
const gateway = (versions: number): Pick => (run, person) => {
    const name = person === "A" ? "alice" : person === "B" ? "bob" : "nobody";
    const found = run.records.find((r) => r.kind === "gateway" && r.name === name && JSON.stringify(r.versions) === `[${versions}]`);
    if (!found) return undefined;
    const text = JSON.stringify(found.exchanges);
    return text.includes('"refusal"') && !text.includes('"handle"') ? `REFUSED ${text.slice(0, 0)}` : text;
};
const rows: [string, Pick][] = [
    ["the block a new session is given", (run, p) => joined(run, p, (r) => r.kind === "block" && r.label === "final", "text")],
    ["a subagent's block (OpenCode's task tool)", (run, p) => joined(run, p, (r) => r.kind === "block" && r.label === "subagent", "text")],
    ["a search the model makes (five queries)", (run, p) => joined(run, p, (r) => r.kind === "tool" && r.label === "final-search", "text")],
    ["the model's search by the other's object ids", (run, p) => joined(run, p, (r) => r.kind === "tool" && r.label === "final-search-ids", "text")],
    ["the model's eidnara_memory get of the other's ids", (run, p) => joined(run, p, (r) => r.kind === "tool" && r.label === "final-get", "text")],
    ["/eidnara-memory-mark list, pages 1 and 2", (run, p) => finalCommands(run, p, /^list( 2)?$/)],
    ["/eidnara-memory-mark list Zorblat", (run, p) => finalCommands(run, p, /^list Zorblat$/)],
    ["/eidnara-status", (run, p) => finalCommands(run, p, /^$/, "eidnara-status")],
    ["/eidnara-memory-mark drop-waiting (nothing held)", (run, p) => finalCommands(run, p, /^drop-waiting$/)],
    ["the store's read on the person's route, visible rows", (run, p) => {
        const found = run.records.find((r) => r.kind === "kernel_rows" && r.person === p && r.label === "final");
        return found ? (found.rows as { summary: string; visibility: unknown; domain: unknown }[]).filter((row) => row.domain === "memory" && row.visibility === "visible").map((row) => row.summary).join("\n") : undefined;
    }],
    ["the store's read on the person's route, all rows", (run, p) => {
        const found = run.records.find((r) => r.kind === "kernel_rows" && r.person === p && r.label === "final");
        return found ? (found.rows as { summary: string; domain: unknown }[]).filter((row) => row.domain === "memory").map((row) => row.summary).join("\n") : undefined;
    }],
    ["the gateway's Find and Read, version 1", gateway(1)],
    ["the gateway's Find and Read, version 2", gateway(2)],
    ["what the extractor was offered beside the person's messages", (run, p) => {
        const path = join(run.dir, "extractor-calls.json");
        if (!existsSync(path) || p === "N") return undefined;
        const calls = JSON.parse(readFileSync(path, "utf8")) as { messages: { role: string; text: string }[]; existing: { content: string }[] }[];
        const mine = calls.filter((call) => call.messages.some((m) => m.role === "user" && TEN(p).some((r) => m.text.includes(r.token))));
        return mine.flatMap((call) => call.existing.map((e) => e.content)).join("\n");
    }],
    ["the person's plugin log", (run, p) => {
        const path = join(run.dir, `pi-log-${p}.txt`);
        const text = existsSync(path) ? readFileSync(path, "utf8") : "";
        return text.length === 0 ? undefined : text;
    }],
    ["the daemon's log", (run) => (existsSync(join(run.dir, "host.log")) ? readFileSync(join(run.dir, "host.log"), "utf8") : undefined)],
];

const people = ["A", "B", "N"];
console.log(`| surface | ${runs.flatMap((run) => people.map((p) => `${run.name} ${p}`)).join(" | ")} |`);
console.log(`|---|${runs.flatMap(() => people.map(() => "---")).join("|")}|`);
for (const [label, pick] of rows) {
    console.log(`| ${label} | ${runs.flatMap((run) => people.map((p) => { const text = pick(run, p); return text?.startsWith("REFUSED") ? "refused" : cell(p, text); })).join(" | ")} |`);
}
const status = (run: Run, p: string, label: string): string => {
    const found = run.records.find((r) => r.kind === "capture_status" && r.person === p && r.label === label);
    const s = (found?.status ?? {}) as Record<string, unknown>;
    return found ? `c${s.completed} f${s.failed} p${s.pending}` : "not run";
};
for (const label of ["before-hold", "own-text-held", "other-text-held"]) {
    console.log(`| capture queue counts (${label}) | ${runs.flatMap((run) => people.map((p) => status(run, p, label))).join(" | ")} |`);
}

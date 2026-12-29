// h284 rig: the markdown table of kind by place, listed against unlisted. bun table2.ts <outdir>
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Hit } from "./lib";
import type { Report } from "./phase";

const outDir = process.argv[2] as string;
const SUBS: Record<string, Record<string, string[]>> = {
    oc: { "01": ["a"], "02": ["a", "i"], "03": ["h", "m", "t"], "04": ["h", "m", "t"], "05": ["a", "i"], "06": ["a"], "07": ["a"], "08": ["a"], "09": ["a", "c", "d", "x", "t", "f"], "10": ["a"] },
    pi: { "01": ["a"], "02": ["a", "i"], "03": ["h", "m", "t"], "04": ["h", "m", "t"], "05": ["a", "i"], "06": ["a"], "07": ["a"], "08": ["a"], "09": ["a", "b", "c", "d", "x"], "10": ["a"] },
};
const COLUMNS: Array<[string, string[]]> = [
    ["memory store", ["eidnara-memory-store", "eidnara-other-store"]],
    ["kernel store", ["eidnara-kernel-store"]],
    ["artifacts", ["eidnara-artifacts"]],
    ["logs", ["eidnara-log"]],
    ["other Eidnara, config, cache, workdir, temp", ["eidnara-data-other", "config-or-cache", "workdir", "tmp-or-other"]],
    ["harness store", ["harness-store"]],
    ["harness other", ["harness-other"]],
];
const SHORT: Record<string, string> = { plain: "plain", "json-escaped": "esc", "json-escaped-twice": "esc2", raw: "raw", b64: "b64", b64url: "b64", utf16le: "utf16", hex: "hex" };

function state(hits: Hit[], subs: string[], numbers: number): string {
    const forms = new Map<string, Set<string>>();
    let digest = false;
    for (const hit of hits) {
        const id = hit.id.split("@")[0] as string;
        if (id === "sha256") digest = true;
        if (!subs.includes(id)) continue;
        const set = forms.get(id) ?? new Set<string>();
        if (hit.form === "raw" && Object.keys(hit.shapes).length > 0) for (const shape of Object.keys(hit.shapes)) set.add(SHORT[shape.startsWith("other") ? "raw" : shape] ?? shape);
        else set.add(SHORT[hit.form.replace(/-\d$/, "")] ?? hit.form);
        forms.set(id, set);
    }
    const extra = [digest ? "digest" : "", numbers > 0 ? "size" : ""].filter(Boolean).join("+");
    if (forms.size === 0) return extra ? `${extra} alone` : "absent";
    const list = [...forms.entries()].map(([id, set]) => `${id}:${[...set].filter((f) => f !== "raw" || set.size === 1).join("+")}`).join(" ");
    const whole = subs.every((sub) => forms.has(sub));
    return `${whole ? "whole" : "part"} (${list})${extra ? ` +${extra}` : ""}`;
}

const reports = readdirSync(outDir).filter((file) => file.endsWith(".json")).map((file) => JSON.parse(readFileSync(join(outDir, file), "utf8")) as Report);
const lines: string[] = [];
const tally = { listedCells: 0, listedPresent: 0, unlistedRuns: 0, unlistedPresent: 0, echo: 0, listedRuns: 0 };
for (const harness of ["oc", "pi"] as const) {
    lines.push(`### ${harness === "oc" ? "OpenCode 1.19.6" : "Pi 1.10.0"}: kind by place, listed / unlisted, at the run's end (behind the fold and the harness's compaction)`, "");
    lines.push(`| kind | request that carried it | ${COLUMNS.map(([name]) => name).join(" | ")} | last request |`, `|---|---|${COLUMNS.map(() => "---").join("|")}|---|`);
    for (const report of reports.filter((r) => r.run.harness === harness && r.run.arm === "L").sort((a, b) => a.run.kind.localeCompare(b.run.kind))) {
        const other = reports.find((r) => r.run.harness === harness && r.run.arm === "U" && r.run.kind === report.run.kind) as Report;
        const subs = SUBS[harness]?.[report.run.kind.slice(0, 2)] ?? [];
        const cellsOf = (r: Report) => {
            const scan = r.phases.C;
            const carried = state(r.requests.filter((q) => q.phase === "A-result").flatMap((q) => q.hits), subs, 0);
            const last = state(r.requests.filter((q) => q.kind === "main").at(-1)?.hits ?? [], subs, 0);
            const places = COLUMNS.map(([, names]) => {
                const files = (scan?.files ?? []).filter((file) => names.includes(file.place));
                const numbers = (scan?.numbers ?? []).filter((n) => names.includes(n.place)).length;
                return state(files.flatMap((file) => [...file.hits, ...(file.inflated ?? [])]), subs, numbers);
            });
            return { carried, places, last, scan };
        };
        const listed = cellsOf(report);
        const unlisted = cellsOf(other);
        tally.listedRuns += 1;
        tally.unlistedRuns += 1;
        listed.places.slice(0, 5).forEach((cell) => { tally.listedCells += 1; if (/^(whole|part)/.test(cell)) tally.listedPresent += 1; });
        if (unlisted.places.slice(0, 5).some((cell) => /^(whole|part)/.test(cell))) tally.unlistedPresent += 1;
        const echo = (listed.scan?.files ?? []).filter((file) => file.place.startsWith("eidnara")).some((file) => file.hits.some((hit) => hit.id === "W2"));
        if (echo) tally.echo += 1;
        const pair = (a: string, b: string) => (a === b ? a : `${a} / ${b}`);
        lines.push(`| ${report.run.kind} | ${pair(listed.carried, unlisted.carried)} | ${listed.places.map((cell, index) => pair(cell, unlisted.places[index] as string)).join(" | ")} | ${pair(listed.last, unlisted.last)} |`);
    }
    lines.push("");
}
lines.push(`Listed: ${tally.listedPresent} of ${tally.listedCells} cells of Eidnara's own places (5 places by ${tally.listedRuns} runs) hold a marker of the result. Unlisted: ${tally.unlistedPresent} of ${tally.unlistedRuns} runs hold one in at least one of them. The word that the assistant's answer repeated stands in an Eidnara file in ${tally.echo} of ${tally.listedRuns} listed runs.`);
console.log(lines.join("\n"));

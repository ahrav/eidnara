// h284 rig: the table of kind by place from the reports of a batch. bun table.ts <outdir> [phase]
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Hit } from "./lib";
import type { Report } from "./phase";

const [outDir, phase = "C"] = process.argv.slice(2) as [string, string | undefined];
const PLACES = ["eidnara-memory-store", "eidnara-kernel-store", "eidnara-artifacts", "eidnara-log", "eidnara-data-other", "eidnara-other-store", "config-or-cache", "workdir", "tmp-or-other", "harness-store", "harness-other"];

function cell(hits: Hit[]): string {
    const by = new Map<string, Set<string>>();
    for (const hit of hits) {
        const id = hit.id.split("@")[0] as string;
        const forms = by.get(id) ?? new Set<string>();
        if (hit.form === "raw" && Object.keys(hit.shapes).length > 0) for (const shape of Object.keys(hit.shapes)) forms.add(shape.startsWith("other") ? "raw" : shape);
        else forms.add(hit.form.replace(/-\d$/, ""));
        by.set(id, forms);
    }
    if (by.size === 0) return "-";
    return [...by.entries()].map(([id, forms]) => `${id}:${[...forms].join("+")}`).join(" ");
}

const rows: string[] = [];
for (const name of readdirSync(outDir).filter((file) => file.endsWith(".json")).sort()) {
    const report = JSON.parse(readFileSync(join(outDir, name), "utf8")) as Report;
    const scan = report.phases[phase];
    const id = `${report.run.kind} ${report.run.harness} ${report.run.arm}`;
    if (!scan) {
        rows.push(`${id} | no phase ${phase}: ${report.notes.at(-1)?.slice(0, 200)}`);
        continue;
    }
    const byPlace = new Map<string, Hit[]>();
    for (const file of scan.files) {
        const list = byPlace.get(file.place) ?? [];
        list.push(...file.hits, ...(file.inflated ?? []).filter((hit) => hit.id !== "error"));
        byPlace.set(file.place, list);
    }
    const carried = report.requests.filter((request) => request.phase === "A-result").flatMap((request) => request.hits);
    const later = report.requests.filter((request) => request.phase !== "A-result" && request.kind === "main").at(-1)?.hits ?? [];
    const summaryCall = report.requests.filter((request) => request.kind === "harness-summary-call" || (request.phase === "C-compaction" && request.kind === "other")).flatMap((request) => request.hits);
    const cells = PLACES.map((place) => `${place}=[${cell(byPlace.get(place) ?? [])}]`).filter((text) => !text.endsWith("=[-]"));
    const numbers = scan.numbers.map((n) => `${n.place}:${n.number}x${n.count}`).join(",");
    rows.push(`${id} | carried=[${cell(carried)}] | last-request=[${cell(later)}] | summary-call=[${cell(summaryCall)}] | ${cells.join(" | ")}${numbers ? ` | sizes: ${numbers}` : ""}`);
}
console.log(rows.join("\n"));

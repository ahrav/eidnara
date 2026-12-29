// h284 rig, part 3: one phase's scan, the request search, and the report's shape.
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { type Hit, hitsIn, type Needle, type Run } from "./lib";
import { type FileHits, numberHits, scanFiles } from "./scan";

export interface PhaseScan {
    scanned: number;
    bytes: number;
    files: Array<FileHits & { place: string }>;
    numbers: Array<{ path: string; place: string; number: number; count: number; sample: string }>;
}
export interface Report {
    run: Run;
    sizes: { bytes: number; chars: number };
    commit: string;
    phases: Record<string, PhaseScan>;
    requests: Array<{ n: number; phase: string; main: boolean; bytes: number; hits: Hit[]; kind: string }>;
    notes: string[];
}

export const snip = (text: string, n: number) => text.slice(0, n).replace(/[^\x20-\x7e]/g, ".");

/** The place that a file belongs to, by its path below the run's directory. */
export function placeOf(path: string): string {
    if (/(^|\/)(direct-host\.log|eidnara-e2e\.log|eidnara\.log)$/.test(path)) return "eidnara-log";
    if (/\/data\/opencode\/opencode\.db/.test(path)) return "harness-store";
    if (/\/data\/opencode\//.test(path)) return "harness-other";
    if (/\/\.pi\/agent\/sessions\//.test(path)) return "harness-store";
    if (/\/\.pi\//.test(path)) return "harness-other";
    if (/\/(data|host)\/.*kernel\/artifacts\//.test(path)) return "eidnara-artifacts";
    if (/\/(data|host)\/.*kernel\.sqlite/.test(path)) return "eidnara-kernel-store";
    if (/\/(data|host)\/.*context\/store\.db/.test(path)) return "eidnara-memory-store";
    if (/\/(data|host)\/.*\.(db|sqlite)(-wal|-shm|-journal)?$/.test(path)) return "eidnara-other-store";
    if (/\/(data|host)\//.test(path)) return "eidnara-data-other";
    if (/\/(config|cache)\//.test(path)) return "config-or-cache";
    if (/\/work\//.test(path)) return "workdir";
    return "tmp-or-other";
}

export function phaseScan(base: string, roots: string[], needles: Needle[], sizes: { bytes: number; chars: number }, skip: (path: string) => boolean): PhaseScan {
    const scratch = mkdtempSync(join(roots[0] as string, "scan-"));
    const skipAll = (path: string) => skip(path) || path.startsWith(scratch);
    try {
        const { files, scanned, bytes } = scanFiles(roots[0] as string, roots, needles, scratch, skipAll);
        const wanted = [...new Set([sizes.bytes, sizes.chars])].filter((n) => n >= 1_000);
        const numbers = numberHits(roots[0] as string, roots, wanted, skipAll)
            .map((hit) => ({ ...hit, place: placeOf(hit.path) }))
            .filter((hit) => hit.place.startsWith("eidnara"));
        return { scanned, bytes, files: files.map((file) => ({ ...file, place: placeOf(file.path) })), numbers };
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}

/** What a model request holds of the needles, and which request of a turn it is. */
export function requestHits(body: Record<string, unknown>, needles: Needle[]): { main: boolean; bytes: number; hits: Hit[]; kind: string } {
    const text = JSON.stringify(body);
    const system = JSON.stringify(body.system ?? "");
    const hasTools = Array.isArray(body.tools) && body.tools.length > 0;
    const kind = text.includes("anchored summary") ? "harness-summary-call" : system.includes("## Eidnara") || hasTools ? "main" : "other";
    const buf = Buffer.from(text, "utf8");
    return { main: kind === "main", bytes: buf.length, hits: hitsIn(buf, needles).map((hit) => ({ ...hit, sample: hit.sample.slice(0, 120) })), kind };
}

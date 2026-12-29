// Seat h255: bun table.ts ROOT... prints a run's measures by turn count, and for each whether it levels off.
import { existsSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

type Q = { n: number; median: number; p95: number; max: number; sum: number };
type Snap = {
    turn: number; label: string; turn_ms: Q; settle_ms: Q; first_gap_ms: Q; step_gap_ms: Q; requests: number; request_bytes: Q; tokens: number; new_bytes: number;
    memory_bytes: Q; history_bytes: Q; last?: Record<string, number>; refused: number; errors: number; calls: Record<string, { calls: number; tokens: number; out: number }>;
    rules: Record<string, number>; daemon: Record<string, number>[]; harness: Record<string, number>[]; files: { path: string; bytes: number; files?: number }[]; pi_files: { path: string; bytes: number }[];
    plugin_log: number; waiting: number; tables: Record<string, Record<string, number>>; pages: Record<string, Record<string, number>>;
    log: { passes: Record<string, Q>; said: Record<string, number>; bytes: number }; notices: number;
};
export const rows = <T>(root: string, file: string): T[] => {
    const path = join(root, "out", file);
    return existsSync(path) ? readFileSync(path, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line) as T) : [];
};
const file = (snap: Snap, test: (path: string) => boolean): number => snap.files.filter(({ path }) => test(path)).reduce((sum, { bytes }) => sum + bytes, 0);
const sum = (list: Record<string, number>[], key: string): number => list.reduce((total, row) => total + Number(row[key] ?? 0), 0);
const STORE = "eidnara/context/store.db";
const KERNEL = "eidnara/context/kernel/kernel.sqlite";
const own = (snap: Snap): number =>
    Object.entries(snap.calls).filter(([caller]) => ["history_summarizer", "memory_capture", "memory_classifier", "context_researcher"].includes(caller)).reduce((total, [, { tokens, out }]) => total + tokens + out, 0);
/** Each measure by its name: how it is read from a snapshot, and whether it counts from the start (its step is shown too). */
export const MEASURES: [string, (snap: Snap, before?: Snap) => number | undefined][] = [
    ["request, bytes (median of 100 turns)", (s) => s.request_bytes.median],
    ["request, bytes (largest)", (s) => s.request_bytes.max],
    ["system text, bytes", (s) => s.last?.system],
    ["tool descriptions, bytes", (s) => s.last?.tools],
    ["m0 (history and memory block), bytes", (s) => s.last?.m0],
    ["m1 (what is new since m0), bytes", (s) => s.last?.m1],
    ["memory block, bytes", (s) => s.last?.memory],
    ["history, bytes", (s) => s.last?.history],
    ["requests in 100 turns", (s) => s.requests],
    ["bytes sent in 100 turns that no cache holds", (s) => s.new_bytes],
    ["turn, ms (median)", (s) => s.turn_ms.median],
    ["turn, ms (95th)", (s) => s.turn_ms.p95],
    ["turn, ms (longest)", (s) => s.turn_ms.max],
    ["typed text to request, ms (median)", (s) => s.first_gap_ms.median],
    ["answer to next request, ms (median)", (s) => s.step_gap_ms.median],
    ["answer to next request, ms (95th)", (s) => s.step_gap_ms.p95],
    ["harness work in 100 turns, s", (s) => Math.round((s.first_gap_ms.sum + s.step_gap_ms.sum) / 100) / 10],
    ["daemon pass, ms (median)", (s) => s.log.passes.handler_total?.median],
    ["daemon pass, ms (95th)", (s) => s.log.passes.handler_total?.p95],
    ["daemon pass, ms (longest)", (s) => s.log.passes.handler_total?.max],
    ["summary calls so far", (s) => s.calls.history_summarizer?.calls ?? 0],
    ["summary calls in 100 turns", (s, b) => (s.calls.history_summarizer?.calls ?? 0) - (b?.calls.history_summarizer?.calls ?? 0)],
    ["summary tokens in 100 turns", (s, b) => (s.calls.history_summarizer?.tokens ?? 0) + (s.calls.history_summarizer?.out ?? 0) - (b?.calls.history_summarizer?.tokens ?? 0) - (b?.calls.history_summarizer?.out ?? 0)],
    ["extraction calls in 100 turns", (s, b) => (s.calls.memory_capture?.calls ?? 0) - (b?.calls.memory_capture?.calls ?? 0)],
    ["extraction tokens in 100 turns", (s, b) => (s.calls.memory_capture?.tokens ?? 0) + (s.calls.memory_capture?.out ?? 0) - (b?.calls.memory_capture?.tokens ?? 0) - (b?.calls.memory_capture?.out ?? 0)],
    ["sorting calls so far", (s) => s.calls.memory_classifier?.calls ?? 0],
    ["the product's tokens in 100 turns", (s, b) => own(s) - (b ? own(b) : 0)],
    ["the conversation's tokens in 100 turns", (s) => s.tokens],
    ["harness compactions so far", (s) => s.calls.native_compaction?.calls ?? 0],
    ["daemon resident, MB", (s) => Math.round(sum(s.daemon, "rss_kb") / 1024)],
    ["daemon descriptors", (s) => sum(s.daemon, "fds")],
    ["daemon threads", (s) => sum(s.daemon, "threads")],
    ["daemon CPU in 100 turns, s", (s, b) => { const now = sum(s.daemon, "cpu_ms"); const then = b ? sum(b.daemon, "cpu_ms") : 0; return Math.round((now >= then ? now - then : now) / 100) / 10; }],
    ["harness resident, MB", (s) => Math.round(sum(s.harness, "rss_kb") / 1024)],
    ["harness descriptors", (s) => sum(s.harness, "fds")],
    ["harness threads", (s) => sum(s.harness, "threads")],
    ["harness CPU in 100 turns, s", (s, b) => { const now = sum(s.harness, "cpu_ms"); const then = b ? sum(b.harness, "cpu_ms") : 0; return Math.round((now >= then ? now - then : now) / 100) / 10; }],
    ["memory store, bytes", (s) => file(s, (p) => p === STORE)],
    ["memory store's log, bytes", (s) => file(s, (p) => p === `${STORE}-wal`)],
    ["kernel store, bytes", (s) => file(s, (p) => p === KERNEL)],
    ["kernel store's log, bytes", (s) => file(s, (p) => p === `${KERNEL}-wal`)],
    ["daemon's log, bytes", (s) => file(s, (p) => p.endsWith("eidnara.log"))],
    ["plugin's log, bytes", (s) => s.plugin_log],
    ["harness's session store, bytes", (s) => s.pi_files.reduce((total, { bytes }) => total + bytes, 0) || file(s, (p) => p.startsWith("opencode/opencode.db"))],
    ["other files of the product, bytes", (s) => file(s, (p) => p.startsWith("eidnara/") && !p.startsWith("eidnara/context/") && !p.startsWith("eidnara/runtime") && !p.includes("generations"))],
    ["messages that wait for extraction", (s) => s.waiting],
    ["notices to the person so far", (s) => s.notices],
    ["refused requests so far", (s) => s.refused],
    ["rules stated", (s) => s.rules.stated],
    ["rules in the memory block", (s) => s.rules.in_memory],
    ["rules anywhere in the request", (s) => s.rules.anywhere],
    ["rules gone from the request", (s) => s.rules.gone],
];
/** level: the last 1,000 turns moved it by less than a tenth; otherwise the step of its second half beside that of its first. */
export function shape(points: [number, number][]): string {
    const at = (turn: number): number | undefined => points.find(([t]) => t === turn)?.[1];
    const last = points.at(-1)?.[0] ?? 0;
    const mean = (from: number, to: number): number | undefined => {
        const held = points.filter(([t]) => t > from && t <= to).map(([, v]) => v);
        return held.length > 0 ? held.reduce((a, b) => a + b, 0) / held.length : undefined;
    };
    const quarter = last / 4;
    const parts = [mean(last * 0.1, quarter * 1.6), mean(quarter * 1.6, quarter * 2.8), mean(quarter * 2.8, last)];
    if (parts.some((part) => part === undefined) || at(last) === undefined) return "";
    const [a, b, c] = parts as [number, number, number];
    const base = Math.max(1e-9, Math.abs(b));
    if (Math.abs(c - b) / base < 0.1) return "level";
    if (c < b) return "falls";
    const early = b - a;
    const late = c - b;
    if (early <= 0) return "grows late";
    const ratio = late / early;
    return ratio > 1.5 ? "faster than a line" : ratio < 0.55 ? "slows" : "a line";
}
const short = (value: number | undefined): string => {
    if (value === undefined || Number.isNaN(value)) return "-";
    if (Math.abs(value) >= 10_000_000) return `${(value / 1e6).toFixed(1)}M`;
    if (Math.abs(value) >= 100_000) return `${Math.round(value / 1e3)}k`;
    return Number.isInteger(value) ? String(value) : value.toFixed(1);
};
if (import.meta.main) {
    const turns = (process.env.H255_AT ?? "100,300,500,1000,1500,2000").split(",").map(Number);
    for (const root of process.argv.slice(2)) {
        const snaps = rows<Snap>(root, "snaps.jsonl").filter(({ label }) => label === "");
        console.log(`\n### ${basename(root)}\n`);
        console.log(`| measure | ${turns.map((turn) => `turn ${turn}`).join(" | ")} | shape |`);
        console.log(`|---|${turns.map(() => "---:").join("|")}|---|`);
        for (const [name, read] of MEASURES) {
            const points = snaps.map((snap, i) => [snap.turn, read(snap, snaps[i - 1])] as [number, number | undefined]);
            const known = points.filter((point): point is [number, number] => point[1] !== undefined && !Number.isNaN(point[1]));
            if (known.every(([, value]) => value === 0)) continue;
            console.log(`| ${name} | ${turns.map((turn) => short(points.find(([t]) => t === turn)?.[1])).join(" | ")} | ${shape(known)} |`);
        }
        for (const [path, wanted] of [[STORE, 12], [KERNEL, 8]] as [string, number][]) {
            const last = snaps.at(-1)?.tables[path] ?? {};
            const names = Object.entries(last).filter(([name, n]) => !name.startsWith("(") && n > 40).sort((a, b) => b[1] - a[1]).slice(0, wanted).map(([name]) => name);
            for (const name of names) {
                const points = snaps.map((snap) => [snap.turn, snap.tables[path]?.[name] ?? 0] as [number, number]);
                console.log(`| rows of ${name} | ${turns.map((turn) => short(points.find(([t]) => t === turn)?.[1])).join(" | ")} | ${shape(points)} |`);
            }
            const held = Object.entries(snaps.at(-1)?.pages[path] ?? {}).slice(0, 8).map(([name]) => name);
            for (const name of held) {
                const points = snaps.map((snap) => [snap.turn, snap.pages[path]?.[name] ?? 0] as [number, number]);
                console.log(`| bytes of ${name} | ${turns.map((turn) => short(points.find(([t]) => t === turn)?.[1])).join(" | ")} | ${shape(points)} |`);
            }
        }
        const opens = rows<Record<string, unknown>>(root, "opens.jsonl");
        if (opens.length > 0) console.log(`\nopened again: ${opens.map((open) => `${open.turn}: ${open.opened_ms ?? open.ms} ms + ${open.first_turn_ms ?? open.serving_ms} ms (${open.label})`).join("; ")}`);
    }
}

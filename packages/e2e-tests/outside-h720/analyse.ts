/**
 * Outside seat h720: reads the records of the cells and says for each request of the scripted model whether every
 * message of the person's branch stands in it once and in her order, as itself or under one summary, whether a summary
 * stands for a message that she took back, and whether the daemon's rendered boundary names an entry that her branch
 * still holds.
 *
 * Run from packages/e2e-tests: bun outside-h720/analyse.ts <out-dir> [name-filter]
 */
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type Json, numberOf, type RequestView, readEvents, spans } from "./lib";

const OUT = process.argv[2] as string;
const FILTER = process.argv[3] ? new RegExp(process.argv[3]) : undefined;

interface Entry {
    id: string;
    parentId: string | null;
    type: string;
    n?: number;
    /** The call that a tool's result answers, and whether an answer of the agent calls `eidnara_reduce`. */
    result?: string;
    asks?: boolean;
}
function entriesOf(paths: string[]): Map<string, Entry> {
    const map = new Map<string, Entry>();
    for (const path of paths) {
        if (!existsSync(path)) continue;
        for (const line of readFileSync(path, "utf8").split("\n").filter(Boolean)) {
            let entry: Json;
            try {
                entry = JSON.parse(line) as Json;
            } catch {
                continue;
            }
            if (typeof entry.id !== "string" || entry.type === "session") continue;
            if (!map.has(entry.id))
                map.set(entry.id, {
                    id: entry.id,
                    parentId: (entry.parentId as string | null) ?? null,
                    type: String(entry.type),
                    ...(entry.type === "message" && numberOf(entry.message) !== undefined
                        ? { n: numberOf(entry.message) as number }
                        : {}),
                    ...((entry.message as Json | undefined)?.role === "toolResult"
                        ? { result: String((entry.message as Json).toolCallId) }
                        : {}),
                    ...(Array.isArray((entry.message as Json | undefined)?.content) &&
                    ((entry.message as Json).content as Json[]).some((part) => part.type === "toolCall" && String(part.name).endsWith("eidnara_reduce"))
                        ? { asks: true }
                        : {}),
                });
        }
    }
    return map;
}
/** The entries from the root to `id`, oldest first. */
function pathTo(map: Map<string, Entry>, id: string | null | undefined): Entry[] {
    const path: Entry[] = [];
    for (let at = id ? map.get(id) : undefined; at; at = at.parentId ? map.get(at.parentId) : undefined) path.unshift(at);
    return path;
}
const bare = (mid: unknown): string => String(mid ?? "").replace(/#\d+$/, "");

interface Seg {
    seq: number;
    a: number;
    b: number;
    from: string;
    to: string;
}
export interface Judged {
    cell: string;
    who: string;
    step: number;
    op: string;
    n: number | undefined;
    how: string;
    words: string;
    lost: number[];
    twice: number[];
    tookBack: number[];
    stray: number[];
    disorder: boolean;
    unknownRanges: string[];
    unpaired: string[];
    cut: string;
    mark: string;
    ok: boolean;
}

function wordsOf(view: RequestView): string {
    const parts: string[] = [];
    let run: number[] = [];
    const flush = () => {
        if (run.length) parts.push(spans(run).replaceAll(",", " "));
        run = [];
    };
    let rangeAt = 0;
    for (const item of view.shape) {
        const n = /^[uat](\d+)$/.exec(item)?.[1];
        if (n !== undefined) {
            run.push(Number(n));
            continue;
        }
        flush();
        parts.push(item);
    }
    flush();
    void rangeAt;
    return `${view.count} messages: ${parts.join(" ")}${view.ranges.length ? ` | summaries ${view.ranges.join(",")}` : " | no summary"}`;
}

function judgeCell(name: string): { rows: Judged[]; notes: string[]; steps: Json[]; events: Json[] } {
    const events = readEvents(join(OUT, "cells", `${name}.events.jsonl`));
    const map = entriesOf([join(OUT, "cells", `${name}.session.jsonl`), join(OUT, "cells", `${name}.fork.jsonl`)]);
    const notes: string[] = [];
    // Every segment row that the daemon showed at the end of a step, with the time of the look.
    const looks: { at: number; segs: Seg[] }[] = [];
    for (const event of events)
        if (event.ev === "step" && (event.daemon as Json | undefined)?.segments)
            looks.push({ at: event.at as number, segs: (event.daemon as Json).segments as Seg[] });
    const segFor = (range: string, at: number): Seg | undefined => {
        const [a, b] = range.split("-").map(Number);
        const after = looks.find((look) => look.at >= at)?.segs.find((seg) => seg.a === a && seg.b === b);
        if (after) return after;
        return [...looks].reverse().flatMap((look) => look.segs).find((seg) => seg.a === a && seg.b === b);
    };
    const standsFor = (seg: Seg): number[] => {
        const path = pathTo(map, bare(seg.to));
        const start = path.findIndex((entry) => entry.id === bare(seg.from));
        return path
            .slice(Math.max(0, start))
            .flatMap((entry) => (entry.n === undefined ? [] : [entry.n]));
    };
    const rows: Judged[] = [];
    const stepOps = new Map<string, string>();
    for (const event of events) if (event.ev === "step") stepOps.set(`${event.who}:${event.step}`, String(event.op));
    for (const event of events) {
        if (event.ev !== "request") continue;
        const view = event.view as RequestView;
        const branch = ((event.branch as Json).numbers as number[]) ?? [];
        const held = new Set(branch);
        const under = new Set<number>();
        const unknownRanges: string[] = [];
        for (const range of new Set(view.ranges)) {
            const seg = segFor(range, event.at as number);
            if (!seg) {
                unknownRanges.push(range);
                continue;
            }
            for (const n of standsFor(seg)) under.add(n);
        }
        const raw = view.raw;
        const rawSet = new Set(raw);
        const lost = branch.filter((n) => !rawSet.has(n) && !under.has(n));
        const twice = [...new Set([...branch.filter((n) => rawSet.has(n) && under.has(n)), ...raw.filter((n, at) => raw.indexOf(n) !== at)])];
        const tookBack = [...under].filter((n) => !held.has(n)).sort((x, y) => x - y);
        const stray = raw.filter((n) => !held.has(n));
        const inOrder = branch.filter((n) => rawSet.has(n));
        const disorder = JSON.stringify(inOrder) !== JSON.stringify(raw.filter((n) => held.has(n)));
        const unpaired = view.unpaired ?? [];
        // The cut: the marked output stands in the request where her branch holds the read and no request of the
        // agent for its cut, and does not where her branch holds that request.
        let cut = "";
        if (name.startsWith("C-")) {
            const path = pathTo(map, (event.branch as Json).leaf as string);
            const hasRead = path.some((entry) => entry.result?.startsWith("call-read-"));
            const hasAsk = path.some((entry) => entry.asks);
            const shown = (view.marks ?? 0) + (view.strayMarks ?? 0) > 0;
            if (hasRead && !hasAsk && !shown) cut = "the output is cut though her branch holds no request for it";
            if (hasAsk && shown) cut = "the output stands though her branch holds the request for its cut";
            if (!hasRead && shown) cut = "the output stands though her branch does not hold the read";
        }
        const ok = !lost.length && !twice.length && !tookBack.length && !stray.length && !disorder && !unknownRanges.length && !unpaired.length && cut === "";
        rows.push({
            cell: name,
            who: String(event.who),
            step: event.step as number,
            op: "turn",
            n: event.n as number | undefined,
            how: String(event.how),
            words: wordsOf(view),
            lost,
            twice,
            tookBack,
            stray,
            disorder,
            unknownRanges,
            unpaired,
            cut,
            mark: (view.marks ?? 0) + (view.strayMarks ?? 0) > 0 ? "shown" : "not shown",
            ok,
        });
    }
    // The daemon's rendered boundary against her branch, at the end of each turn.
    const steps: Json[] = [];
    for (const event of events) {
        if (event.ev !== "step") continue;
        const daemon = event.daemon as Json | undefined;
        const branch = event.branch as Json;
        const rendered = daemon?.rendered as { mid: string; sequence: number } | null | undefined;
        const path = new Set(pathTo(map, branch.leaf as string).map((entry) => entry.id));
        const gone = rendered ? !path.has(bare(rendered.mid)) : false;
        steps.push({
            who: event.who,
            step: event.step,
            op: event.op,
            n: event.n,
            rendered: rendered ? `${rendered.sequence}@${bare(rendered.mid)}` : "none",
            renderedOffBranch: gone,
            segments: ((daemon?.segments as Seg[] | undefined) ?? []).map((seg) => `${seg.seq}:${seg.a}-${seg.b}@${bare(seg.to)}`),
            compactions: (branch.compactions as Json[]).map((row) => `${row.sequence ?? (row.fromHook ? "hook" : "pi")}>${row.firstKept}[${(row.ranges as string[]).join(",")}]`),
            notices: event.notices,
            daemonError: daemon?.error,
        });
    }
    if (existsSync(join(OUT, "cells", `${name}.broken.txt`)))
        notes.push(`broken: ${readFileSync(join(OUT, "cells", `${name}.broken.txt`), "utf8").trim()}`);
    for (const event of events)
        if (event.ev === "failed" || event.ev === "prompt-threw") notes.push(`${event.ev} at step ${event.step}: ${String(event.error).slice(0, 200)}`);
    return { rows, notes, steps, events };
}

const names = readdirSync(join(OUT, "cells"))
    .filter((file) => file.endsWith(".events.jsonl"))
    .map((file) => file.replace(".events.jsonl", ""))
    .filter((name) => !FILTER || FILTER.test(name))
    .sort();
const all: Json[] = [];
const costs: Json[] = [];
const lines: string[] = [];
for (const name of names) {
    const { rows, notes, steps, events } = judgeCell(name);
    const bad = rows.filter((row) => !row.ok);
    const goneSteps = steps.filter((step) => step.renderedOffBranch && step.op === "turn");
    all.push({ name, ok: bad.length === 0 && notes.length === 0, rows, notes, steps });
    lines.push(`## ${name}: ${bad.length === 0 ? "held" : `NOT held in ${bad.length} of ${rows.length} requests`}${goneSteps.length ? `; rendered boundary off her branch at the end of ${goneSteps.length} turns` : ""}${notes.length ? `; ${notes.join("; ")}` : ""}`);
    for (const row of rows)
        lines.push(
            `- ${row.who} step ${row.step} prompt ${row.n} (${row.how}): ${row.ok ? "ok" : "NOT"} · ${row.words}${row.lost.length ? ` · lost ${spans(row.lost)}` : ""}${row.twice.length ? ` · twice ${spans(row.twice)}` : ""}${row.tookBack.length ? ` · a summary stands for taken-back ${spans(row.tookBack)}` : ""}${row.stray.length ? ` · holds taken-back ${spans(row.stray)}` : ""}${row.disorder ? " · out of her order" : ""}${row.unknownRanges.length ? ` · ranges with no row ${row.unknownRanges.join(",")}` : ""}${row.unpaired.length ? ` · UNPAIRED ${row.unpaired.join(", ")}` : ""}${row.cut ? ` · ${row.cut}` : ""}${name.startsWith("C-") ? ` · output ${row.mark}` : ""}`,
        );
    for (const step of steps)
        lines.push(
            `  - end of ${step.who} step ${step.step} ${step.op}${step.n === undefined ? "" : ` ${step.n}`}: rendered ${step.rendered}${step.renderedOffBranch ? " (OFF her branch)" : ""}; segments ${(step.segments as string[]).join(" ") || "none"}; rows in her branch ${(step.compactions as string[]).join(" ") || "none"}${(step.notices as string[] | undefined)?.length ? `; notices ${JSON.stringify(step.notices).slice(0, 400)}` : ""}${step.daemonError ? `; daemon ${step.daemonError}` : ""}`,
        );
    const acts = events.filter((event) => ["tree", "compact", "model", "second", "forked", "killed", "released", "during", "escape", "prompt-threw"].includes(String(event.ev)));
    for (const act of acts) lines.push(`  - ${act.who} ${act.ev}: ${JSON.stringify({ ...act, at: undefined, pid: undefined, who: undefined, ev: undefined }).slice(0, 500)}`);
    // What the cell cost: the calls of the summarizer's model, and what went to the scripted model.
    let started = 0;
    let before = 0;
    for (const event of events) {
        const now = ((event.daemon as Json | undefined)?.backend as Json | undefined)?.started as number | undefined;
        if (event.ev !== "step" || now === undefined) continue;
        // A daemon that was started anew counts from nought.
        started += now >= before ? now - before : now;
        before = now;
    }
    const keys = new Set(events.flatMap((event) => (event.ev === "call" && event.method === "transform" ? [String(event.key)] : [])));
    const asked = events.filter((event) => event.ev === "call" && event.method === "transform.boundary").length;
    const cost = {
        name,
        ok: bad.length === 0,
        notHeld: bad.length,
        requests: rows.length,
        runs: started,
        messages: rows.reduce((sum, row) => sum + Number(/^(\d+) messages/.exec(row.words)?.[1] ?? 0), 0),
        largest: Math.max(0, ...rows.map((row) => Number(/^(\d+) messages/.exec(row.words)?.[1] ?? 0))),
        bytes: events.reduce((sum, event) => sum + (event.ev === "request" ? ((event.view as RequestView).bytes ?? 0) : 0), 0),
        keys: keys.size,
        boundaryCalls: asked,
        twice: [...new Set(rows.flatMap((row) => row.twice))],
    };
    costs.push(cost);
    lines.push(`  - cost: ${cost.runs} calls of the summarizer's model; ${cost.requests} requests of ${cost.messages} messages in all, the largest ${cost.largest}; ${cost.bytes} bytes of text; ${cost.keys} keys named to the daemon; ${cost.boundaryCalls} asks for the anchors`);
}
writeFileSync(join(OUT, "cost.json"), JSON.stringify(costs));
writeFileSync(join(OUT, "judged.json"), JSON.stringify(all));
writeFileSync(join(OUT, "judged.md"), `${lines.join("\n")}\n`);
console.log(lines.filter((line) => line.startsWith("## ")).join("\n"));

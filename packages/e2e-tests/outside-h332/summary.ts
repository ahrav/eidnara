/**
 * Seat h332: the result table. For each kept case it answers the four questions of the bet from the case's record:
 * whether the daemon's boundary moved on in answer to a call that did not declare the boundary before it, in how many
 * turns the model's request went out without the history that the daemon held as rendered (or with a summary that the
 * daemon does not hold), which messages no request told, and whether the last turn has the three things in agreement.
 *
 * Run from packages/e2e-tests: bun outside-h332/summary.ts <out-dir> [family-prefix | ^pattern]
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { accounts, type DaemonView, type Json, readEvents, spans } from "./lib";

const OUT = process.argv[2] as string;
const FAMILY = process.argv[3];
type View = { ranges: string[]; raw: number[]; head: string; bytes: number; marks: number; unpaired?: string[]; roles?: string[] };
type Boundary = { mid: string; sequence: number } | null | undefined;

interface Verdict {
    processes: number;
    faults: string;
    /** Answers that moved the boundary on though the call declared another one than the boundary before. */
    unconfirmed: string[];
    /** Turns whose last request did not carry what the daemon held as rendered at the turn's end. */
    daemonAhead: number[];
    /** Turns whose last request, or Pi's latest eviction, told a summary that the daemon did not hold as rendered. */
    harnessAhead: number[];
    lost: string[];
    /** Whether the last turn's request shows exactly the daemon's rendered summaries, and Pi's eviction none beyond them. */
    agreesAtEnd: boolean;
    marks: string;
    bytes: string;
    failed: string;
    /** Requests with their roles on record, numbered messages in them, those of another role than the session gives them, and marked outputs outside a tool's result. */
    roles: [number, number, number, number];
}

function verdict(events: Json[], control: Json[], byPlace: boolean): Verdict {
    const unconfirmed: string[] = [];
    let rendered: number | undefined;
    let declared: Boundary;
    for (const event of events) {
        if (event.method !== "transform") continue;
        if (event.ev === "call") declared = event.boundary as Boundary;
        if (event.ev !== "answer" || event.status !== "ok") continue;
        const now = (event.boundary as Boundary)?.sequence;
        if (now !== undefined && rendered !== undefined && now > rendered && declared?.sequence !== rendered)
            unconfirmed.push(`t${event.turn}:${rendered}->${now} declared ${declared?.sequence ?? "none"}`);
        if (now !== undefined) rendered = now;
        // A session that the daemon reset has no boundary, and the next one is its first.
        else rendered = undefined;
    }
    const daemonAhead: number[] = [];
    const harnessAhead: number[] = [];
    const lost: string[] = [];
    let agreesAtEnd = false;
    const marks: string[] = [];
    const bytes: string[] = [];
    const roles: [number, number, number, number] = [0, 0, 0, 0];
    /** The role of each number in the run without a fault: a family can store a tool's call under a number. */
    const given = new Map<string, string>();
    for (const event of control)
        for (const each of (event.ev === "request" ? (event.view as View).roles : undefined) ?? []) {
            const [, role, number] = /^(.)(\d+)!?$/.exec(each) ?? [];
            if (number && role && !given.has(number)) given.set(number, role);
        }
    for (const event of events) {
        const told = event.ev === "request" ? (event.view as View).roles : undefined;
        if (!told) continue;
        roles[0] += 1;
        for (const each of told) {
            const [, role, number, stray] = /^(.)(\d*)(!?)$/.exec(each) ?? [];
            if (stray) roles[3] += 1;
            if (!number || role === "t") continue;
            roles[1] += 1;
            // Beyond the run without a fault, a prompt has an odd number and an answer an even one.
            if (role !== (given.get(number) ?? (Number(number) % 2 === 1 ? "u" : "a"))) roles[2] += 1;
        }
    }
    const turns = events.filter((event) => event.ev === "turn");
    for (const turn of turns) {
        const t = turn.turn as number;
        const views = events.filter((event) => event.ev === "request" && event.turn === t).map((event) => event.view as View);
        const view = views.at(-1);
        const daemon = turn.daemon as DaemonView;
        const before = ((turn.branch ?? []) as number[]).filter((n) => n <= (turn.prompt as number));
        for (const each of views) {
            const gone = accounts(each as never, before, byPlace).lost;
            if (gone.length > 0) lost.push(`t${t}:${spans(gone)}`);
            if (each.unpaired?.length) lost.push(`t${t}:a result without its call (${each.unpaired.join(",")})`);
        }
        const base = control.filter((event) => event.ev === "request" && event.turn === t).map((event) => event.view as View);
        const sum = (list: View[]) => list.reduce((total, each) => total + each.bytes, 0);
        if (base.length > 0 && sum(views) !== sum(base)) bytes.push(`t${t}:${sum(views)}/${sum(base)}`);
        const marked = views.map((each) => each.marks).join(",");
        if (base.length > 0 && marked !== base.map((each) => each.marks).join(",")) marks.push(`t${t}:${marked}`);
        if (!view || daemon.error) continue;
        const through = Number(daemon.rendered.split("@")[0]);
        const held = new Set(
            daemon.segments.flatMap((row) => {
                const [sequence, range] = row.split(":");
                return Number(sequence) <= through ? [range as string] : [];
            }),
        );
        const shown = new Set(view.ranges);
        const missing = [...held].filter((range) => !shown.has(range));
        const strange = [...shown].filter((range) => !held.has(range));
        // Pi's latest eviction on the branch; one of a branch that was left binds nothing.
        const evicted = (turn.evicted ?? []) as string[];
        const beyond = evicted.filter((range) => !held.has(range));
        if (missing.length > 0) daemonAhead.push(t);
        if (strange.length > 0 || beyond.length > 0) harnessAhead.push(t);
        agreesAtEnd = missing.length === 0 && strange.length === 0 && beyond.length === 0;
    }
    return {
        processes: new Set(events.map((event) => event.pid)).size,
        faults: events.filter((event) => event.ev === "fault").map((event) => `${event.point}:${event.fault}@t${event.turn}`).join(","),
        unconfirmed,
        daemonAhead,
        harnessAhead,
        lost,
        agreesAtEnd,
        marks: marks.join(" "),
        bytes: bytes.join(" "),
        roles,
        failed: events.filter((event) => event.ev === "failed" || event.ev === "driver-failed").map((event) => String(event.error).slice(0, 80)).join(";"),
    };
}

const names = readdirSync(join(OUT, "cases")).sort();
const families = [...new Set(names.map((name) => name.split(".")[0] as string))].filter(
    (family) => !FAMILY || (FAMILY.startsWith("^") ? new RegExp(FAMILY).test(family) : family.startsWith(FAMILY)),
);
const totals: string[] = [];
const roleTotals: [number, number, number, number] = [0, 0, 0, 0];
for (const family of families) {
    const read = (name: string) => readEvents(join(OUT, "cases", name, "events.jsonl"));
    const control = read(`${family}.control`);
    const again = read(`${family}.control-again`);
    const digest = (events: Json[]) =>
        events
            .filter((event) => event.ev === "request" || event.ev === "turn")
            .map((event) =>
                event.ev === "request"
                    ? (event.view as { sha: string }).sha
                    : `${(event.file as { sha: string }).sha}/${(event.daemon as { sha: string }).sha}`,
            )
            .join(" ");
    // In the drop families a tool's call and result have no number, so their ranges are read as numbers.
    const byPlace = !family.includes("drop");
    const base = verdict(control, control, byPlace);
    console.log(`\n### ${family}`);
    console.log(
        `The run without a fault, made twice: ${digest(control) === digest(again) ? "every digest equal" : "DIGESTS DIFFER"} (${control.filter((event) => event.ev === "request").length} requests, ${control.filter((event) => event.ev === "turn").length} turns). In it: moved on unconfirmed ${base.unconfirmed.length}, daemon ahead in turns [${base.daemonAhead}], harness ahead in turns [${base.harnessAhead}], lost ${base.lost.join(" ") || "none"}, agreement at the last turn ${base.agreesAtEnd ? "yes" : "no"}.`,
    );
    console.log("");
    console.log("| cut | processes | boundary moved on, unconfirmed | daemon ahead of the request (turns) | harness ahead of the daemon (turns) | lost | agree at t6 | marks apart from the control | request bytes apart (case/control) |");
    console.log("|---|---|---|---|---|---|---|---|---|");
    let cuts = 0;
    const count = { unconfirmed: 0, daemonAhead: 0, harnessAhead: 0, lost: 0, disagree: 0, failed: 0 };
    for (const name of names.filter((each) => each.startsWith(`${family}.`) && !each.includes("control"))) {
        const result = verdict(read(name), control, byPlace);
        result.roles.forEach((value, at) => {
            roleTotals[at] = (roleTotals[at] as number) + value;
        });
        cuts += 1;
        if (result.unconfirmed.length > 0) count.unconfirmed += 1;
        if (result.daemonAhead.length > 0) count.daemonAhead += 1;
        if (result.harnessAhead.length > 0) count.harnessAhead += 1;
        if (result.lost.length > 0) count.lost += 1;
        if (!result.agreesAtEnd) count.disagree += 1;
        if (result.failed) count.failed += 1;
        console.log(
            `| ${name.slice(family.length + 1)} | ${result.processes} | ${result.unconfirmed.join("; ") || "-"} | ${result.daemonAhead.join(",") || "-"} | ${result.harnessAhead.join(",") || "-"} | ${result.lost.join(" ") || "none"} | ${result.agreesAtEnd ? "yes" : "no"} | ${result.marks || "-"} | ${result.bytes.split(" ").slice(0, 2).join(" ") || "-"}${result.failed ? ` FAILED ${result.failed}` : ""} |`,
        );
    }
    totals.push(
        `| ${family} | ${cuts} | ${count.unconfirmed} | ${count.daemonAhead} | ${count.harnessAhead} | ${count.lost} | ${cuts - count.disagree} | ${count.failed} |`,
    );
}
console.log("\n### Totals");
console.log("");
console.log("| family | cuts | with the boundary moved on, unconfirmed | with the daemon ahead in some turn | with the harness ahead in some turn | with a lost message | in agreement at t6 | case failed |");
console.log("|---|---|---|---|---|---|---|---|");
for (const line of totals) console.log(line);
if (roleTotals[0] > 0)
    console.log(
        `\nRoles, over the cuts above: ${roleTotals[0]} requests with ${roleTotals[1]} numbered messages; ${roleTotals[2]} of them in another role than the session gives them; ${roleTotals[3]} messages with the marked tool output outside a tool's result.`,
    );

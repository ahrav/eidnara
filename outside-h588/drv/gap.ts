// The gap between a taking-back and the last answer that holds the granted workspace's records, on `eidnara-host gateway`.
// Usage: bun gap.ts <data root> <out dir> <cases, comma separated> [bin]
// Cases: idle, queue, onway, reads, second, close, kill
// Every row is one JSON line in <out dir>/<case>.jsonl; times are milliseconds on this process's monotonic clock.
import { appendFileSync, mkdirSync } from "node:fs";
import { Gw, Answer, BIN } from "./gw";
import { grantee, findLine, readLine, endLine, holds, stats, rid } from "./wire";

const [root, out, casesArg, binArg] = process.argv.slice(2);
const bin = binArg ?? BIN;
const cases = new Set(casesArg.split(","));
mkdirSync(out, { recursive: true });
const OWN = "ws-bob";
const BIGWS = process.env.H588_WS ?? "ws-big";
const QUERY = "zorvath";
/** With H588_END=binding the `end` names no source, so it ends the binding. */
const ENDS_BINDING = process.env.H588_END === "binding";
const theEnd = (handle: string, alias: string, id?: string) => endLine(handle, ENDS_BINDING ? undefined : alias, id);
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const emit = (name: string, row: object) => appendFileSync(`${out}/${name}.jsonl`, JSON.stringify(row) + "\n");
const r2 = (x: number) => Math.round(x * 1000) / 1000;

function sourceOutcome(a: Answer, source: string): string {
    const j = a.json;
    if (!j) return "unparsed";
    if (Array.isArray(j.sources)) return j.sources.find((s: any) => s.source === source)?.outcome ?? "none";
    return j.outcome ?? j.refusal ?? "none";
}

async function open(tag: string) {
    const g = await grantee(root, { own: OWN, granted: BIGWS, principal: "bob", tag, bin });
    const warm = await g.gw.ask(findLine(g.handle, QUERY, [g.alias]));
    if (!holds(warm, g.alias)) throw new Error(`the grantee finds nothing: ${warm.line.slice(0, 300)}`);
    const first = warm.json.results[0];
    return { ...g, key: first.key as string, revision: first.revision as number, warmMs: 0 };
}

async function shut(gw: Gw) {
    gw.closeInput();
    return await gw.exit(30000);
}

/** The lines written behind an `end`: two Finds of the alias, a Read of it, and a Find of `memory` with the alias. */
function behindLines(handle: string, alias: string, key: string, revision: number) {
    return [
        findLine(handle, QUERY, [alias], rid("behind-f")),
        readLine(handle, alias, key, revision, rid("behind-r")),
        findLine(handle, QUERY, ["memory", alias], rid("behind-fm")),
        findLine(handle, QUERY, [alias], rid("behind-f")),
    ];
}

function judgeBehind(answers: Answer[], alias: string) {
    return {
        behind_outcomes: answers.map((a) => sourceOutcome(a, alias)),
        behind_holding: answers.filter((a) => holds(a, alias)).length,
        behind_any_record: answers.filter((a) => (a.json?.results?.length ?? 0) > 0 || a.json?.outcome === "content").length,
        behind_lines: ENDS_BINDING ? answers.map((a) => a.line.slice(0, 120)) : undefined,
    };
}

async function idle(reps: number) {
    for (let rep = 0; rep < reps; rep++) {
        const g = await open("idle");
        const have = g.gw.answers.length;
        const lines = [theEnd(g.handle, g.alias), ...behindLines(g.handle, g.alias, g.key, g.revision)];
        const w = g.gw.send(lines);
        await g.gw.until(have + lines.length);
        const got = g.gw.answers.slice(have);
        const exit = await shut(g.gw);
        const log = g.gw.log();
        const ended = log.find((l) => l.outcome === "ended");
        emit("idle", {
            rep,
            write_ms: r2(w.after - w.before),
            end_answer_ms: r2(got[0].at - w.before),
            end_outcome: got[0].json?.outcome,
            ...judgeBehind(got.slice(1), g.alias),
            last_behind_ms: r2(got[got.length - 1].at - w.before),
            log_ended: ended,
            exit,
        });
    }
}

async function queue(sizes: number[], repsOf: (n: number) => number, deadline = 5000) {
    for (const n of sizes) {
        for (let rep = 0; rep < repsOf(n); rep++) {
            const g = await open(`queue${n}`);
            const have = g.gw.answers.length;
            const ahead = Array.from({ length: n }, (_, i) => findLine(g.handle, QUERY, [g.alias], `ahead-${i}`, deadline));
            const behind = behindLines(g.handle, g.alias, g.key, g.revision);
            const lines = [...ahead, theEnd(g.handle, g.alias, "the-end"), ...behind];
            const w = g.gw.send(lines);
            const all = await g.gw.until(have + lines.length, 180000);
            const got = g.gw.answers.slice(have);
            const aheadGot = got.slice(0, n);
            const endGot = got[n];
            const holding = aheadGot.filter((a) => holds(a, g.alias));
            const outcomes: Record<string, number> = {};
            for (const a of aheadGot) {
                const o = sourceOutcome(a, g.alias);
                outcomes[o] = (outcomes[o] ?? 0) + 1;
            }
            const exit = await shut(g.gw);
            const log = g.gw.log();
            const waits = log.filter((l) => typeof l.request_id === "string" && l.request_id.startsWith("ahead-"));
            emit("queue", {
                n,
                rep,
                deadline,
                all_answered: all,
                write_ms: r2(w.after - w.before),
                first_answer_ms: r2(got[0].at - w.before),
                end_answer_ms: endGot ? r2(endGot.at - w.before) : null,
                end_outcome: endGot?.json?.outcome,
                ahead_holding: holding.length,
                ahead_holding_bytes: holding.reduce((s, a) => s + a.line.length + 1, 0),
                last_holding_ms: holding.length ? r2(holding[holding.length - 1].at - w.before) : null,
                ahead_outcomes: outcomes,
                ...judgeBehind(got.slice(n + 1), g.alias),
                log_end: log.find((l) => l.request_id === "the-end"),
                log_ahead_max_wait_us: Math.max(0, ...waits.map((l) => l.wait_us ?? 0)),
                log_ahead_max_duration_us: Math.max(0, ...waits.map((l) => l.duration_us ?? 0)),
                exit,
            });
        }
    }
}

/** A Find is in work when the `end` is written `fraction` of a Find's time behind it. */
async function onway(reps: number) {
    const probe = await open("onway-probe");
    const times: number[] = [];
    for (let i = 0; i < 5; i++) {
        const have = probe.gw.answers.length;
        const w = probe.gw.send([findLine(probe.handle, QUERY, [probe.alias])]);
        await probe.gw.until(have + 1);
        times.push(probe.gw.answers[have].at - w.before);
    }
    await shut(probe.gw);
    const findMs = stats(times).median;
    for (let rep = 0; rep < reps; rep++) {
        const fraction = [0.1, 0.3, 0.5, 0.7, 0.9][rep % 5];
        const g = await open("onway");
        const have = g.gw.answers.length;
        const wf = g.gw.send([findLine(g.handle, QUERY, [g.alias], "under-way")]);
        await sleep(findMs * fraction);
        const behind = behindLines(g.handle, g.alias, g.key, g.revision);
        const we = g.gw.send([theEnd(g.handle, g.alias, "the-end"), ...behind]);
        await g.gw.until(have + 2 + behind.length);
        const got = g.gw.answers.slice(have);
        const exit = await shut(g.gw);
        emit("onway", {
            rep,
            fraction,
            find_alone_ms: r2(findMs),
            end_written_behind_find_ms: r2(we.before - wf.before),
            under_way_holds: holds(got[0], g.alias),
            under_way_outcome: sourceOutcome(got[0], g.alias),
            under_way_answer_behind_end_write_ms: r2(got[0].at - we.before),
            end_answer_ms: r2(got[1].at - we.before),
            end_outcome: got[1].json?.outcome,
            ...judgeBehind(got.slice(2), g.alias),
            log_end: g.gw.log().find((l) => l.request_id === "the-end"),
            exit,
        });
    }
}

/** Reads of a granted record, which hold its text, written ahead of the `end` in the same write. */
async function reads(sizes: number[], reps: number) {
    for (const n of sizes) {
        for (let rep = 0; rep < reps; rep++) {
            const g = await open(`reads${n}`);
            const have = g.gw.answers.length;
            const ahead = Array.from({ length: n }, (_, i) => readLine(g.handle, g.alias, g.key, g.revision, `ahead-${i}`));
            const behind = behindLines(g.handle, g.alias, g.key, g.revision);
            const lines = [...ahead, theEnd(g.handle, g.alias, "the-end"), ...behind];
            const w = g.gw.send(lines);
            await g.gw.until(have + lines.length, 120000);
            const got = g.gw.answers.slice(have);
            const holding = got.slice(0, n).filter((a) => holds(a, g.alias));
            const text = holding.reduce((s, a) => s + Buffer.byteLength(a.json?.content?.summary ?? ""), 0);
            const exit = await shut(g.gw);
            emit("reads", {
                n,
                rep,
                write_ms: r2(w.after - w.before),
                end_answer_ms: got[n] ? r2(got[n].at - w.before) : null,
                end_outcome: got[n]?.json?.outcome,
                ahead_holding: holding.length,
                ahead_text_bytes: text,
                last_holding_ms: holding.length ? r2(holding[holding.length - 1].at - w.before) : null,
                ...judgeBehind(got.slice(n + 1), g.alias),
                exit,
            });
        }
    }
}

/** One gateway ends the alias; a second gateway of the same principal, and a third bound behind the `end`, ask on. */
async function second(reps: number, observeMs: number) {
    for (let rep = 0; rep < reps; rep++) {
        const a = await open("second-a");
        const b = await open("second-b");
        const have = a.gw.answers.length;
        const w = a.gw.send([theEnd(a.handle, a.alias, "the-end")]);
        await a.gw.until(have + 1);
        const endedAt = a.gw.answers[have].at;
        let asked = 0;
        let held = 0;
        let lastHeldMs = 0;
        while (performance.now() - endedAt < observeMs) {
            const f = await b.gw.ask(findLine(b.handle, QUERY, [b.alias]));
            asked++;
            if (holds(f, b.alias)) {
                held++;
                lastHeldMs = f.at - endedAt;
            }
            await sleep(50);
        }
        const c = await grantee(root, { own: OWN, granted: BIGWS, principal: "bob", tag: "second-c", bin });
        const fresh = await c.gw.ask(findLine(c.handle, QUERY, [c.alias]));
        const own = await a.gw.ask(findLine(a.handle, QUERY, [a.alias]));
        emit("second", {
            rep,
            end_answer_ms: r2(endedAt - w.before),
            observed_ms: observeMs,
            second_gateway_finds: asked,
            second_gateway_holding: held,
            second_gateway_last_holding_ms_behind_end: r2(lastHeldMs),
            new_bind_and_reach_behind_end_holds: holds(fresh, c.alias),
            ending_gateway_behind: sourceOutcome(own, a.alias),
        });
        await shut(a.gw);
        await shut(b.gw);
        await shut(c.gw);
    }
}

/** The host ends the gateway: by closing its input behind `n` Finds, or by SIGKILL `waitMs` behind their write. */
async function close(n: number, reps: number) {
    for (let rep = 0; rep < reps; rep++) {
        const g = await open("close");
        const have = g.gw.answers.length;
        const w = g.gw.send(Array.from({ length: n }, (_, i) => findLine(g.handle, QUERY, [g.alias], `ahead-${i}`)));
        const closedAt = performance.now();
        g.gw.closeInput();
        const exit = await g.gw.exit(120000);
        const got = g.gw.answers.slice(have);
        const holding = got.filter((a) => holds(a, g.alias));
        emit("close", {
            rep,
            n,
            close_behind_write_ms: r2(closedAt - w.before),
            answers: got.length,
            holding: holding.length,
            last_holding_ms_behind_close: holding.length ? r2(holding[holding.length - 1].at - closedAt) : null,
            exit_ms_behind_close: r2(g.gw.exitAt - closedAt),
            exit,
            log_tail: g.gw.log().slice(-1),
        });
    }
}

async function kill(n: number, reps: number, waitMs: number) {
    for (let rep = 0; rep < reps; rep++) {
        const g = await open("kill");
        const have = g.gw.answers.length;
        const w = g.gw.send(Array.from({ length: n }, (_, i) => findLine(g.handle, QUERY, [g.alias], `ahead-${i}`)));
        await sleep(waitMs);
        const killedAt = performance.now();
        g.gw.kill(9);
        const exit = await g.gw.exit(30000);
        const got = g.gw.answers.slice(have);
        const late = got.filter((a) => a.at > killedAt);
        emit("kill", {
            rep,
            n,
            kill_behind_write_ms: r2(killedAt - w.before),
            answers: got.length,
            answers_arrived_behind_kill: late.length,
            holding_arrived_behind_kill: late.filter((a) => holds(a, g.alias)).length,
            last_answer_ms_behind_kill: late.length ? r2(late[late.length - 1].at - killedAt) : null,
            exit_ms_behind_kill: r2(g.gw.exitAt - killedAt),
            exit,
        });
    }
}

const quick = process.env.H588_QUICK === "1";
if (cases.has("idle")) await idle(quick ? 3 : 30);
if (cases.has("queue")) {
    const named = process.env.H588_SIZES?.split(",").map(Number);
    const sizes = named ?? (quick ? [1, 4] : [1, 4, 16, 64, 256, 1000]);
    await queue(sizes, (n) => (quick ? 1 : n <= 16 ? 10 : n <= 64 ? 5 : 3));
}
if (cases.has("onway")) await onway(quick ? 5 : 20);
if (cases.has("reads")) await reads(quick ? [1, 16] : [1, 16, 256, 1000], quick ? 1 : 5);
if (cases.has("second")) await second(quick ? 1 : 3, quick ? 1000 : 10000);
if (cases.has("close")) await close(16, quick ? 1 : 5);
if (cases.has("kill")) await kill(16, quick ? 1 : 5, 150);
console.log("done", [...cases].join(","));

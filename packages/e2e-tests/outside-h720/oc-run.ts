/**
 * Outside seat h720: two hands on one history in a real OpenCode. Each cell is one `opencode serve` with the built
 * plugin over a fixture daemon of its own and a scripted model: sixteen quiet turns, the answer of turn 16 says that the
 * window is nearly full, the pass of turn 17 chooses and (where the summarizer's call is not held) applies Eidnara's
 * fold, and the person's act falls at one of four moments.
 *
 * Run from packages/e2e-tests: bun outside-h720/oc-run.ts <out-dir> [name-filter] [jobs]
 */
import { appendFileSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { type Json, numberOf, numbersIn, type RequestView, requestView, spans, textOf } from "./lib";

const OUT = process.argv[2] as string;
const FILTER = process.argv[3] ? new RegExp(process.argv[3]) : undefined;
const JOBS = Number(process.argv[4] ?? 4);
const TOKENS = 300;
const QUIET = 1_000;
const FULL = 27_000;
mkdirSync(join(OUT, "oc"), { recursive: true });

interface Step {
    op: string;
    says?: number;
    /** undo: the number of the user's message that she goes back to; her newest where unset. */
    to?: number;
    agent?: string;
    /** mid-turn: what she does while the model answers: `undo` of the running prompt, `undo-deep`, `compact` or `fork`. */
    act?: string;
    count?: number;
}
interface Cell {
    name: string;
    steps: Step[];
}
const quiet = (count: number): Step => ({ op: "turns", count, says: QUIET });
const T = (says = QUIET): Step => ({ op: "turn", says });
const lead: Step[] = [quiet(15), T(FULL)];

const ACTS: Record<string, Step[]> = {
    "undo-last": [{ op: "undo" }],
    "undo-deep": [{ op: "undo", to: 11 }],
    "undo-redo": [{ op: "undo" }, { op: "redo" }],
    "undo-deep-redo": [{ op: "undo", to: 11 }, { op: "redo" }],
    fork: [{ op: "fork" }],
    compact: [{ op: "compact" }],
    agent: [{ op: "turn", says: QUIET, agent: "plan" }],
    second: [{ op: "second-turn", says: QUIET }],
    both: [{ op: "both-turn", says: QUIET }],
    abort: [{ op: "abort-turn" }],
    retry: [{ op: "retry-turn", says: QUIET }],
    "kill-restart": [{ op: "kill-turn" }],
};
function cell(moment: string, act: string): Cell {
    const a = ACTS[act] as Step[];
    const tail: Step[] = [T(), T(), { op: "restart" }, T()];
    if (moment === "M1") return { name: `oc-M1-${act}`, steps: [...lead, ...a, T(), { op: "settle" }, ...tail] };
    if (moment === "M2")
        return {
            name: `oc-M2-${act}`,
            steps: [...lead, { op: "block" }, T(FULL), { op: "blocked" }, ...a, T(FULL), { op: "release" }, { op: "settle" }, ...tail],
        };
    if (moment === "M3") return { name: `oc-M3-${act}`, steps: [...lead, T(), { op: "settle" }, ...a, ...tail] };
    return { name: `oc-M4-${act}`, steps: [...lead, T(), { op: "settle" }, T(), { op: "settle" }, ...a, ...tail] };
}
const CELLS: Cell[] = [
    { name: "oc-base", steps: [...lead, T(), { op: "settle" }, T(), T(), { op: "restart" }, T()] },
    ...Object.keys(ACTS).flatMap((act) => ["M1", "M2", "M3", "M4"].map((moment) => cell(moment, act))),
    // She undoes while the summary is written, the daemon is started anew, and she goes on.
    { name: "oc-K-daemon-restart-under-way-then-undo-deep", steps: [...lead, { op: "block" }, T(FULL), { op: "blocked" }, { op: "daemon-restart" }, { op: "undo", to: 11 }, T(FULL), { op: "settle" }, T(), T(), { op: "restart" }, T()] },
    { name: "oc-K-daemon-restart-after-fold-then-undo-deep", steps: [...lead, T(), { op: "settle" }, { op: "daemon-restart" }, { op: "undo", to: 11 }, T(), T(), { op: "restart" }, T()] },
    // OpenCode is killed behind the applied fold; she starts it again and undoes.
    { name: "oc-K-kill-opencode-after-fold-then-undo-deep", steps: [...lead, T(), { op: "settle" }, { op: "kill" }, { op: "undo", to: 11 }, T(), T(), { op: "restart" }, T()] },
    { name: "oc-K-kill-opencode-after-fold-then-undo-redo", steps: [...lead, T(), { op: "settle" }, { op: "kill" }, { op: "undo", to: 11 }, { op: "redo" }, T(), T(), { op: "restart" }, T()] },
    // Her own /compact in the state that an undo left, then redo.
    { name: "oc-X-undo-deep-compact-redo-after-fold", steps: [...lead, T(), { op: "settle" }, { op: "undo", to: 11 }, { op: "compact" }, { op: "redo" }, T(), T(), { op: "restart" }, T()] },
    { name: "oc-X-compact-then-undo-the-compaction-after-fold", steps: [...lead, T(), { op: "settle" }, { op: "compact" }, T(), { op: "undo", to: 33 }, T(), T(), { op: "restart" }, T()] },
    // Her act falls while the model answers: in the turn whose pass chooses and applies the fold, and one turn later.
    ...["undo", "undo-deep", "compact", "fork"].flatMap((act): Cell[] => [
        { name: `oc-A-${act}-in-the-applying-turn`, steps: [...lead, { op: "mid-turn", act }, T(), T(), { op: "restart" }, T()] },
        { name: `oc-A-${act}-in-the-turn-behind-the-fold`, steps: [...lead, T(), { op: "settle" }, { op: "mid-turn", act }, T(), T(), { op: "restart" }, T()] },
    ]),
];

interface Judged {
    step: number;
    kind: string;
    n: number | undefined;
    session: string;
    words: string;
    lost: number[];
    twice: number[];
    tookBack: number[];
    stray: number[];
    unknownRanges: string[];
    ok: boolean;
}

function wordsOf(view: RequestView): string {
    const parts: string[] = [];
    let run: number[] = [];
    const flush = () => {
        if (run.length) parts.push(spans(run).replaceAll(",", " "));
        run = [];
    };
    for (const item of view.shape) {
        const n = /^[uat](\d+)$/.exec(item)?.[1];
        if (n !== undefined) run.push(Number(n));
        else {
            flush();
            parts.push(item);
        }
    }
    flush();
    return `${view.count} messages: ${parts.join(" ")}${view.ranges.length ? ` | summaries ${view.ranges.join(",")}` : " | no summary"}${view.own?.length ? ` | a summary of OpenCode's own for ${view.own.join(",")}` : ""}`;
}

async function runCell(cell: Cell): Promise<string[]> {
    const record = join(OUT, "oc", `${cell.name}.events.jsonl`);
    rmSync(record, { force: true });
    const out = (event: Json) => appendFileSync(record, `${JSON.stringify({ at: Date.now(), ...event })}\n`);
    const h = await RustTestHarness.create({
        modelContextLimit: 30_000,
        eidnaraConfig: {
            history_summarizer: { model: "fixture/deterministic" },
            execute_threshold_percentage: 25,
            protected_tags: 1,
        },
    });
    const fill = h.ballast(TOKENS);
    const state = {
        step: 0,
        says: QUIET,
        next: 1,
        delayMs: 0,
        failFirst: false,
        seen: [] as { at: number; step: number; kind: string; view: RequestView; n: number | undefined; system: string }[],
    };
    h.mock.addMatcher((body) => {
        const system = JSON.stringify(body.system ?? "");
        const messages = (body.messages ?? []) as Json[];
        const isMain = system.includes("## Eidnara");
        const last = [...messages].reverse().find((message) => message.role === "user" && numbersIn(textOf(message)).length > 0);
        const n = last ? numbersIn(textOf(last)).at(-1) : undefined;
        state.seen.push({ at: Date.now(), step: state.step, kind: isMain ? "main" : "other", view: requestView(messages), n, system: system.slice(0, 160) });
        if (!isMain) return { text: "OpenCode's own summary of the conversation so far.", usage: { input_tokens: 500, output_tokens: 20 } };
        // OpenCode's own compaction hands the model what it summarizes in one message of the user's. The scripted model
        // answers with the mark and the numbers that it was given, so that a later request says what that summary stands for.
        const given = messages.length === 1 ? numbersIn(textOf(messages[0])) : [];
        if (given.length > 1 || (messages.length === 1 && /OWNSUMMARY/.test(textOf(messages[0])))) {
            const earlier = [...textOf(messages[0]).matchAll(/OWNSUMMARY (\d+)-(\d+)/g)].flatMap((match) => [Number(match[1]), Number(match[2])]);
            const all = [...given, ...earlier];
            // The request of OpenCode's own compaction is none of hers: it is written down and not judged.
            (state.seen.at(-1) as { kind: string }).kind = "compaction";
            return { text: `OWNSUMMARY ${Math.min(...all)}-${Math.max(...all)}`, usage: { input_tokens: 500, output_tokens: 20 } };
        }
        if (state.failFirst) {
            state.failFirst = false;
            return { error: { status: 529, type: "overloaded_error", message: "Overloaded" } };
        }
        return {
            text: `${fill} message ${(n ?? 0) + 1} body`,
            usage: { input_tokens: state.says, output_tokens: 20 },
            ...(state.delayMs ? { delayMs: state.delayMs } : {}),
        };
    });
    const sdk = await import("@opencode-ai/sdk");
    const lines: string[] = [];
    try {
        let sessionId = await h.createSession();
        /** Every look at OpenCode's own list of the session: the ids in order and the number of each message. */
        const looks: { at: number; session: string; ids: string[]; numbers: (number | undefined)[] }[] = [];
        const look = async (): Promise<{ ids: string[]; numbers: (number | undefined)[] }> => {
            const list = (await h.listMessages(sessionId)) as unknown as { info?: { id?: string }; parts?: unknown }[];
            const snapshot = {
                at: Date.now(),
                session: sessionId,
                ids: list.map((message) => String(message.info?.id)),
                numbers: list.map(
                    (message) => numbersIn(textOf({ content: (message.parts as Json[] | undefined)?.filter((part) => part.type === "text") }))[0],
                ),
            };
            looks.push(snapshot);
            return snapshot;
        };
        const segLooks: { at: number; segs: Json[] }[] = [];
        const daemon = async (): Promise<Json> => {
            const identity = { project_root: h.env.workdir, harness: "opencode", session: sessionId };
            try {
                const status = (await h.host.contextRequest(identity, {
                    method: "session.status",
                    session_id: sessionId,
                    include_history_segments_after_seq: -1,
                })) as Json;
                const segs = ((status.history_segments ?? []) as Json[]).map((row) => ({
                    seq: row.sequence,
                    a: row.start_message,
                    b: row.end_message,
                    from: String(row.start_message_id).replace(/#\d+$/, ""),
                    to: String(row.end_message_id).replace(/#\d+$/, ""),
                }));
                segLooks.push({ at: Date.now(), segs });
                const run = status.history_summarizer as Json | undefined;
                return { segs, counters: run?.counters, runAlive: run?.run_alive };
            } catch (error) {
                return { error: String(error).slice(0, 200) };
            }
        };
        const settle = async () => {
            for (const end = Date.now() + 30_000; await h.host.historySummarizerLive(); await Bun.sleep(10))
                if (Date.now() > end) throw new Error("a summary did not end");
        };
        let reverted: number | undefined;
        /** What she holds at each request: OpenCode's list ahead of the step, cut where an undo stands, and the new prompt. */
        const heldAt: Record<number, number[]> = {};
        const alsoAt: Record<number, number[]> = {};
        const heldNow = async (prompts: number[]): Promise<void> => {
            const before = await look();
            let numbers = before.numbers.flatMap((n) => (n === undefined ? [] : [n]));
            if (reverted !== undefined) numbers = numbers.slice(0, Math.max(0, numbers.indexOf(reverted)));
            heldAt[state.step] = [...numbers, ...prompts];
        };
        const prompt = async (n: number, options: { agent?: string } = {}) =>
            h.sendPrompt(sessionId, `${fill} message ${n} body`, options).catch((error) => out({ ev: "prompt-failed", step: state.step, n, error: String(error).slice(0, 300) }));
        const takeNumber = (): number => {
            const n = state.next;
            state.next += 2;
            return n;
        };
        const flat: Step[] = cell.steps.flatMap((step) =>
            step.op === "turns" ? Array.from({ length: step.count ?? 1 }, () => ({ op: "turn", says: step.says })) : [step],
        );
        for (state.step = 0; state.step < flat.length; state.step += 1) {
            const step = flat[state.step] as Step;
            if (step.op === "turn" || step.op === "second-turn" || step.op === "retry-turn") {
                state.says = step.says ?? QUIET;
                await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1")).catch(() => undefined);
                const n = takeNumber();
                await heldNow([n]);
                if (step.op === "retry-turn") state.failFirst = true;
                if (step.op === "second-turn") {
                    // A second client on the same server.
                    const second = sdk.createOpencodeClient({ baseUrl: h.opencode.url });
                    await second.session.prompt({
                        path: { id: sessionId },
                        body: { model: { providerID: "mock-anthropic", modelID: "mock-sonnet" }, parts: [{ type: "text", text: `${fill} message ${n} body` }] } as never,
                    });
                } else await prompt(n, step.agent ? { agent: step.agent } : {});
                reverted = undefined;
            } else if (step.op === "both-turn") {
                state.says = step.says ?? QUIET;
                const [n1, n2] = [takeNumber(), takeNumber()];
                await heldNow([n1]);
                // Two prompts at once: either can be served first, so the other one and both answers may stand in a request or not.
                alsoAt[state.step] = [n1, n1 + 1, n2, n2 + 1];
                const second = sdk.createOpencodeClient({ baseUrl: h.opencode.url });
                const other = second.session.prompt({
                    path: { id: sessionId },
                    body: { model: { providerID: "mock-anthropic", modelID: "mock-sonnet" }, parts: [{ type: "text", text: `${fill} message ${n2} body` }] } as never,
                });
                await Promise.all([prompt(n1), other.catch((error: unknown) => out({ ev: "second-failed", error: String(error).slice(0, 200) }))]);
                reverted = undefined;
            } else if (step.op === "abort-turn" || step.op === "kill-turn") {
                const n = takeNumber();
                await heldNow([n]);
                state.delayMs = 4_000;
                const before = state.seen.length;
                const running = h.client.session.prompt({
                    path: { id: sessionId },
                    body: { model: { providerID: "mock-anthropic", modelID: "mock-sonnet" }, parts: [{ type: "text", text: `${fill} message ${n} body` }] } as never,
                });
                for (const end = Date.now() + 20_000; state.seen.length === before && Date.now() < end; await Bun.sleep(10));
                state.delayMs = 0;
                if (step.op === "abort-turn") {
                    const aborted = await (h.client.session as unknown as { abort(args: Json): Promise<Json> }).abort({ path: { id: sessionId } });
                    out({ ev: "escape", step: state.step, answer: JSON.stringify(aborted.data ?? aborted.error).slice(0, 120) });
                    await Promise.race([running.catch(() => undefined), Bun.sleep(8_000)]);
                } else {
                    if (h.opencode.pid) process.kill(h.opencode.pid, "SIGKILL");
                    out({ ev: "killed", step: state.step, pid: h.opencode.pid });
                    await Promise.race([running.catch(() => undefined), Bun.sleep(3_000)]);
                    await h.restart();
                }
                reverted = undefined;
            } else if (step.op === "mid-turn") {
                state.says = QUIET;
                const n = takeNumber();
                await heldNow([n]);
                state.delayMs = 3_000;
                const before = state.seen.length;
                const running = h.client.session.prompt({
                    path: { id: sessionId },
                    body: { model: { providerID: "mock-anthropic", modelID: "mock-sonnet" }, parts: [{ type: "text", text: `${fill} message ${n} body` }] } as never,
                });
                for (const end = Date.now() + 20_000; state.seen.length === before && Date.now() < end; await Bun.sleep(10));
                state.delayMs = 0;
                const { ids, numbers } = await look();
                const api = h.client.session as unknown as Record<string, (args: Json) => Promise<{ data?: Json; error?: unknown }>>;
                let answer: { data?: Json; error?: unknown } = {};
                if (step.act === "undo" || step.act === "undo-deep") {
                    const target = step.act === "undo" ? n : 11;
                    answer = await (api.revert as (args: Json) => Promise<{ data?: Json; error?: unknown }>)({ path: { id: sessionId }, body: { messageID: ids[numbers.indexOf(target)] } });
                    if (!answer.error) reverted = target;
                    state.next = Math.max(state.next, 101) + (state.next > 101 ? 100 : 0);
                } else if (step.act === "compact")
                    answer = await (api.summarize as (args: Json) => Promise<{ data?: Json; error?: unknown }>)({ path: { id: sessionId }, body: { providerID: "mock-anthropic", modelID: "mock-sonnet" } });
                else if (step.act === "fork") {
                    answer = await (api.fork as (args: Json) => Promise<{ data?: Json; error?: unknown }>)({ path: { id: sessionId }, body: { messageID: ids[numbers.indexOf(n)] } });
                    out({ ev: "fork", step: state.step, from: sessionId, to: answer.data?.id });
                }
                out({ ev: "mid-turn", step: state.step, act: step.act, n, answer: JSON.stringify(answer.error ?? answer.data ?? null).slice(0, 240) });
                const ended = await Promise.race([running.then(() => "answered", (error: unknown) => `threw ${String(error).slice(0, 120)}`), Bun.sleep(12_000).then(() => "no end in 12 s")]);
                out({ ev: "mid-turn-end", step: state.step, ended });
                if (step.act === "fork" && typeof answer.data?.id === "string") {
                    // A last look at the session that she forked from, whose rows the requests above were read by.
                    await daemon();
                    sessionId = answer.data.id;
                    state.next = Math.max(state.next, 201);
                }
            } else if (step.op === "block") await h.host.blockNextBackendCall();
            else if (step.op === "blocked") {
                for (const end = Date.now() + 20_000; (await h.host.backendCounters()).blocked !== 1; await Bun.sleep(10))
                    if (Date.now() > end) {
                        out({ ev: "not-blocked", step: state.step });
                        break;
                    }
            } else if (step.op === "release") out({ ev: "released", answer: await h.host.releaseBlockedBackendCall() });
            else if (step.op === "settle") await settle();
            else if (step.op === "undo" || step.op === "redo") {
                const { ids, numbers } = await look();
                if (step.op === "undo") {
                    const users = numbers.filter((n): n is number => n !== undefined && n % 2 === 1);
                    const target = step.to ?? (users.at(-1) as number);
                    const id = ids[numbers.indexOf(target)] as string;
                    await h.revertMessage(sessionId, id).catch((error) => out({ ev: "undo-failed", error: String(error).slice(0, 200) }));
                    reverted = target;
                    // Her next prompt takes a number of its own, so that nothing is told twice by the rig.
                    state.next = Math.max(state.next, 101) + (state.next > 101 ? 100 : 0);
                    out({ ev: "undo", step: state.step, to: target, id });
                } else {
                    const redo = await (h.client.session as unknown as { unrevert(args: Json): Promise<Json> }).unrevert({ path: { id: sessionId } });
                    reverted = undefined;
                    out({ ev: "redo", step: state.step, answer: JSON.stringify(redo.error ?? "ok").slice(0, 160) });
                }
            } else if (step.op === "fork") {
                const { ids, numbers } = await look();
                const users = numbers.filter((n): n is number => n !== undefined && n % 2 === 1);
                const at = ids[numbers.indexOf(users.at(-1) as number)] as string;
                const forked = await (h.client.session as unknown as { fork(args: Json): Promise<{ data?: { id?: string }; error?: unknown }> }).fork({ path: { id: sessionId }, body: { messageID: at } });
                out({ ev: "fork", step: state.step, from: sessionId, to: forked.data?.id, at: users.at(-1), error: forked.error });
                if (forked.data?.id) sessionId = forked.data.id;
                state.next = Math.max(state.next, 201);
            } else if (step.op === "compact") {
                const answer = await (h.client.session as unknown as { summarize(args: Json): Promise<Json> }).summarize({
                    path: { id: sessionId },
                    body: { providerID: "mock-anthropic", modelID: "mock-sonnet" },
                });
                out({ ev: "compact", step: state.step, answer: JSON.stringify(answer.data ?? answer.error).slice(0, 200) });
            } else if (step.op === "restart") await h.restart();
            else if (step.op === "kill") {
                if (h.opencode.pid) process.kill(h.opencode.pid, "SIGKILL");
                out({ ev: "killed", step: state.step, pid: h.opencode.pid });
                await Bun.sleep(200);
                await h.restart();
            } else if (step.op === "daemon-restart") {
                await h.host.restartHost();
                await awaitStore(h.host, h.env.workdir);
            } else throw new Error(`no step ${step.op}`);
            const after = await look();
            out({ ev: "step", step: state.step, op: step.op, session: sessionId, daemon: await daemon(), list: spans(after.numbers.flatMap((n) => (n === undefined ? [] : [n]))), count: after.ids.length });
        }
        // The judgement.
        const segFor = (range: string, at: number): Json | undefined => {
            const [a, b] = range.split("-").map(Number);
            const after = segLooks.find((seen) => seen.at >= at)?.segs.find((seg) => seg.a === a && seg.b === b);
            return after ?? [...segLooks].reverse().flatMap((seen) => seen.segs).find((seg) => seg.a === a && seg.b === b);
        };
        const standsFor = (seg: Json): number[] | undefined => {
            const holding = [...looks].reverse().find((seen) => seen.ids.includes(String(seg.to)));
            if (!holding) return undefined;
            const start = Math.max(0, holding.ids.indexOf(String(seg.from)));
            return holding.numbers.slice(start, holding.ids.indexOf(String(seg.to)) + 1).flatMap((n) => (n === undefined ? [] : [n]));
        };
        const rows: Judged[] = [];
        for (const seen of state.seen) {
            out({ ev: "request", step: seen.step, kind: seen.kind, n: seen.n, view: seen.view, system: seen.kind === "main" ? undefined : seen.system, held: heldAt[seen.step] });
            const held = heldAt[seen.step];
            if (seen.kind !== "main" || !held) {
                if (seen.kind !== "main" && seen.view.count > 1) lines.push(`- step ${seen.step} (a request of OpenCode's own, ${seen.system.slice(0, 60)}): ${wordsOf(seen.view)}`);
                continue;
            }
            const heldSet = new Set(held);
            const under = new Set<number>();
            const unknownRanges: string[] = [];
            for (const range of new Set(seen.view.ranges)) {
                const seg = segFor(range, seen.at);
                const numbers = seg ? standsFor(seg) : undefined;
                if (!numbers) unknownRanges.push(range);
                else for (const n of numbers) under.add(n);
            }
            for (const range of seen.view.own ?? []) {
                const [a = 0, b = -1] = range.split("-").map(Number);
                for (let n = a; n <= b; n += 1) under.add(n);
            }
            const raw = new Set(seen.view.raw);
            const also = new Set(alsoAt[seen.step] ?? []);
            const lost = held.filter((n) => !raw.has(n) && !under.has(n) && !also.has(n));
            const twice = [...new Set([...held.filter((n) => raw.has(n) && under.has(n)), ...seen.view.raw.filter((n, at) => seen.view.raw.indexOf(n) !== at)])];
            const tookBack = [...under].filter((n) => !heldSet.has(n)).sort((x, y) => x - y);
            const stray = seen.view.raw.filter((n) => !heldSet.has(n) && !also.has(n));
            rows.push({ step: seen.step, kind: seen.kind, n: seen.n, session: "", words: wordsOf(seen.view), lost, twice, tookBack, stray, unknownRanges, ok: !lost.length && !twice.length && !tookBack.length && !stray.length && !unknownRanges.length });
        }
        const bad = rows.filter((row) => !row.ok);
        lines.unshift(`## ${cell.name}: ${bad.length === 0 ? "held" : `NOT held in ${bad.length} of ${rows.length} requests`}`);
        for (const row of rows.slice(-9))
            lines.push(`- step ${row.step} prompt ${row.n}: ${row.ok ? "ok" : "NOT"} · ${row.words}${row.lost.length ? ` · lost ${spans(row.lost)}` : ""}${row.twice.length ? ` · twice ${spans(row.twice)}` : ""}${row.tookBack.length ? ` · a summary stands for taken-back ${spans(row.tookBack)}` : ""}${row.stray.length ? ` · holds taken-back ${spans(row.stray)}` : ""}${row.unknownRanges.length ? ` · ranges with no row ${row.unknownRanges.join(",")}` : ""}`);
        writeFileSync(join(OUT, "oc", `${cell.name}.judged.json`), JSON.stringify({ name: cell.name, steps: flat.map((step) => step.op), rows, runs: (await h.host.backendCounters().catch(() => undefined))?.started }));
    } catch (error) {
        lines.unshift(`## ${cell.name}: BROKEN ${String((error as Error)?.stack ?? error).slice(0, 500)}`);
    } finally {
        await h.dispose().catch(() => undefined);
    }
    return lines;
}

const wanted = CELLS.filter((cell) => !FILTER || FILTER.test(cell.name));
console.log(`${wanted.length} cells, ${JOBS} at once`);
const all: string[][] = [];
let next = 0;
await Promise.all(
    Array.from({ length: JOBS }, async () => {
        for (;;) {
            const at = next;
            next += 1;
            const cell = wanted[at];
            if (!cell) return;
            const began = Date.now();
            const lines = await runCell(cell).catch((error) => [`## ${cell.name}: BROKEN ${String(error).slice(0, 300)}`]);
            all[at] = lines;
            console.log(`${lines[0]} (${Date.now() - began} ms)`);
        }
    }),
);
writeFileSync(join(OUT, `oc-judged${FILTER ? "-part" : ""}.md`), `${all.flat().join("\n")}\n`);
process.exit(0);
export { textOf };

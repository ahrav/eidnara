// Seat h237 (outside, explore, system): the generator. It builds one project by the product's own roads alone:
// typed sentences that memory capture reads behind a scripted model, the memory tool, the mark command, the erase
// command, folds, the review switch for one day, a restart at each day's end. No row is written by hand.
//
//   H237_ROOT=<new root> H237_INST=<install> H237_PROJECT=aged|fresh [H237_SEED=237] [H237_DAYS=10] [H237_SESSIONS=30]
//   bun age.ts        (from packages/e2e-tests, with the environment of env.sh; run.sh does both)
//
// It writes <root>/out/ledger.json: the plan, every step with what it answered, and every text that was typed or
// written, in order (the texts of the keyword control).
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { askReport, extractionLog, filler, finished, remark, report, typed } from "./grammar";
import { freshOps, makePlan, type Op } from "./plan";
import { calls, cli, figures, host, note, openOc, openPi, OUT, PROJECT, record, reviews, rows, type Session, sessionDrained, settings, shutdown, startDaemon, stopDaemon } from "./rig";

const KIND = process.env.H237_PROJECT === "fresh" ? "fresh" : "aged";
const SEED = Number(process.env.H237_SEED ?? "237");
const DAYS = KIND === "fresh" ? 1 : Number(process.env.H237_DAYS ?? "10");
const PER_DAY = KIND === "fresh" ? 4 : Number(process.env.H237_SESSIONS ?? "30");
const REVIEW_DAY = Number(process.env.H237_REVIEW_DAY ?? "8");
const REBUILD_DAY = Number(process.env.H237_REBUILD_DAY ?? "5");
const plan = makePlan(SEED, Number(process.env.H237_SCALE ?? "1"));
const ops = KIND === "fresh" ? freshOps(plan) : plan.ops;
const texts: { n: number; session: number; who: string; text: string }[] = [];
const steps: Record<string, unknown>[] = [];
/** The newest object id of each agent note, by subject, and of each retired fact by its number. */
const noteId = new Map<string, string>();
const retiredId = new Map<number, string>();
const said = (session: number, who: string, text: string): void => {
    texts.push({ n: texts.length, session, who, text });
};
const objectId = (text: string | undefined): string => /"objectId":"(mem_[0-9a-f]{32})"/.exec(text ?? "")?.[1] ?? "";
const idOf = async (token: string): Promise<string> => (await rows()).find((row) => row.id.startsWith("mem_") && row.text.includes(token))?.id ?? "";

async function type(session: Session, index: number, text: string): Promise<number> {
    said(index, "user", text);
    await session.prompt(text);
    return sessionDrained(session.id);
}
async function step(session: Session, index: number, op: Op): Promise<void> {
    const out: Record<string, unknown> = { session: index, harness: session.kind, ...op };
    try {
        if (op.current !== undefined) {
            const fact = plan.current[op.current] as (typeof plan.current)[number];
            const value = op.value as string;
            if (op.act === "remark") out.waiting = await type(session, index, remark(fact.subject, value));
            else if (op.act === "report") {
                out.waiting = await type(session, index, askReport(fact.subject, value));
                said(index, "assistant", report(fact.subject, value));
            } else if (op.act === "agent_note" || fact.kind === "note") {
                // The agent's note: written by the memory tool, corrected by its `revise`; a contradicting note is a new one.
                const content = typed("note", fact.subject, value, false);
                const known = op.act === "agent_note" ? undefined : noteId.get(fact.subject);
                const input = known ? { action: "revise", objectId: known, content, category: "CONFIG_VALUES" } : { action: "create", content, category: "CONFIG_VALUES" };
                said(index, "agent", content);
                const answer = await session.tool("eidnara_memory", input);
                out.answer = answer?.text.slice(0, 200);
                if (op.act !== "agent_note") noteId.set(fact.subject, objectId(answer?.text));
                await sessionDrained(session.id);
            } else out.waiting = await type(session, index, typed(fact.kind, fact.subject, value, op.act === "change"));
        } else {
            const fact = plan.retired[op.retired as number] as (typeof plan.retired)[number];
            if (op.act === "retired_state") {
                if (fact.how === "archive") {
                    const content = typed("note", fact.subject, fact.value, false);
                    said(index, "agent", content);
                    const answer = await session.tool("eidnara_memory", { action: "create", content, category: "CONFIG_VALUES" });
                    retiredId.set(fact.j, objectId(answer?.text));
                } else if (fact.how === "expire") {
                    const antiMemory = { trigger: `touching the ${fact.subject}`, rejectedStrategy: `using the value ${fact.value}`, rejectionReason: "it failed in a trial", expiresAt: Date.now() + 60_000 };
                    said(index, "agent", `Rejected approach for the ${fact.subject}: using the value ${fact.value}.`);
                    const answer = await session.tool("eidnara_memory", { action: "create", category: "REJECTED_APPROACH", antiMemory });
                    retiredId.set(fact.j, objectId(answer?.text));
                } else {
                    const kind = fact.how === "done" ? "todo" : fact.how === "erase" ? "decision" : "rule";
                    out.waiting = await type(session, index, typed(kind, fact.subject, fact.value, false));
                    if (fact.how !== "done") retiredId.set(fact.j, await idOf(fact.value));
                }
                out.object = retiredId.get(fact.j);
            } else {
                const id = retiredId.get(fact.j) ?? "";
                out.object = id;
                if (fact.how === "done") out.waiting = await type(session, index, finished(fact.subject));
                else if (fact.how === "archive") out.answer = (await session.tool("eidnara_memory", { action: "archive", objectId: id, reason: "retired" }))?.text.slice(0, 200);
                else if (fact.how === "erase") {
                    for (let attempt = 1; attempt <= 8; attempt += 1) {
                        const ran = host("workspace", "erase-record", "--workspace", "any", "--directory", PROJECT, "--key", id, "--operator", "h237");
                        out.answer = `attempt ${attempt}: exit ${ran.status} ${ran.out.trim()}`;
                        if (ran.status === 0) break;
                        await Bun.sleep(1_500);
                    }
                } else out.answer = (await session.command("eidnara-memory-mark", `${fact.how} ${id} --yes`)).slice(0, 200);
            }
        }
    } catch (error) {
        out.failed = String(error).slice(0, 400);
        note(`step failed in session ${index}: ${out.failed}`);
    }
    steps.push(out);
    record("steps.jsonl", out);
}

const t0 = performance.now();
const total = DAYS * PER_DAY;
const marks: Record<string, unknown>[] = [];
const mark = (label: string, extra: Record<string, unknown> = {}): void => {
    const f = figures();
    const row = { label, at: new Date().toISOString(), elapsed_s: Math.round((performance.now() - t0) / 1000), files: f.files, bytes: f.bytes, byDir: f.byDir, tables: f.tables, calls: { ...calls }, ...extra };
    marks.push(row);
    record("figures.jsonl", row);
};
try {
    note(`project ${KIND}; seed ${SEED}; ${ops.length} steps over ${total} sessions in ${DAYS} days; current facts ${plan.current.length}; retired ${plan.retired.length}; contradictions ${plan.current.reduce((sum, fact) => sum + fact.contradictions.length, 0)}`);
    let next = 0;
    for (let day = 1; day <= DAYS; day += 1) {
        settings.reviewer = KIND === "aged" && day === REVIEW_DAY;
        await startDaemon(`day ${day}`);
        const dayStart = performance.now();
        for (let s = 0; s < PER_DAY; s += 1) {
            const index = (day - 1) * PER_DAY + s;
            const until = Math.round(((index + 1) * ops.length) / total);
            const mine = ops.slice(next, until);
            next = until;
            const session = await (index % 6 === 5 ? openOc() : openPi(0));
            try {
                // One session in fifteen is long enough to be folded.
                if (KIND === "aged" && index % 15 === 7)
                    for (let turn = 1; turn <= 60; turn += 1) await session.prompt(`Turn ${turn} of session ${index}: log the readings. ${filler(index * 1009 + turn, 380)}`);
                else await session.prompt(`Session ${index}: log the readings. ${filler(index * 1009, 120)}`);
                for (const op of mine) await step(session, index, op);
                const left = await sessionDrained(session.id);
                if (left !== 0) note(`session ${index} ends with ${left} messages waiting`);
            } finally {
                await session.quit().catch((error: unknown) => note(`quit of session ${index}: ${String(error).slice(0, 200)}`));
            }
        }
        const extra: Record<string, unknown> = { day_ms: Math.round(performance.now() - dayStart) };
        if (KIND === "aged" && day === REBUILD_DAY) {
            const rebuild = host("search", "rebuild");
            const status = host("search", "status");
            extra.search_rebuild = `exit ${rebuild.status}: ${rebuild.out.trim()} ${rebuild.err.trim()}`;
            extra.search_status = `exit ${status.status}: ${status.out.trim()}`;
            note(`day ${day}: search rebuild ${extra.search_rebuild}; status ${extra.search_status}`);
        }
        extra.status = cli("daemon", "status").out;
        mark(`end of day ${day}`, extra);
        note(`day ${day} done in ${extra.day_ms} ms; steps so far ${steps.length}; unjoined corrections ${extractionLog.unjoined.length}; joined ${extractionLog.joined}; session reviews ${reviews.length}`);
        stopDaemon(`day ${day}`);
    }
    writeFileSync(
        join(OUT, "ledger.json"),
        JSON.stringify({ kind: KIND, seed: SEED, days: DAYS, sessions: total, built_s: Math.round((performance.now() - t0) / 1000), plan, steps, texts, extraction: extractionLog, reviews, marks }, null, 1),
    );
    note(`ledger written: ${steps.length} steps, ${texts.length} texts, ${Math.round((performance.now() - t0) / 1000)} s`);
} catch (error) {
    note(`the generator ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
    stopDaemon("early end");
} finally {
    await shutdown();
}
process.exit(process.exitCode ?? 0);

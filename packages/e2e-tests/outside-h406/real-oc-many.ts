/**
 * Outside seat h406 (explore, system; O5.3): more sessions in one real OpenCode server than the pass client retains
 * outputs for (64). `H406_SESSIONS` fresh sessions get one prompt each, then each a second one. Behind them the
 * daemon's ledger of this branch says for every session whether its second request named its first answer, by the
 * tip's member (`previous_output_revision`) and by this branch's (`applied_output_revision`).
 *
 * `H406_SCRATCH=<dir> TMPDIR=<dir>/t H406_SESSIONS=70 bun outside-h406/real-oc-many.ts`. No part of a tree that lands.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RustTestHarness } from "../src/rust-harness";
import { passLines } from "./ledger";

type Json = Record<string, unknown>;
const SCRATCH = process.env.H406_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H406_SCRATCH names the seat's scratch directory");
const OUT = process.env.H406_OUT ?? join(SCRATCH, "out");
const SESSIONS = Number(process.env.H406_SESSIONS ?? 70);
const NAME = process.env.H406_NAME ?? `real-oc-many-${SESSIONS}`;

mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const record: Json = { cell: NAME, sessions: SESSIONS };
let h: RustTestHarness | undefined;
try {
    h = await RustTestHarness.create({
        modelContextLimit: 200_000,
        mockDefault: { text: "ok", usage: { input_tokens: 1_000, output_tokens: 10 } },
    });
    const harness = h;
    const ids: string[] = [];
    for (let k = 1; k <= SESSIONS; k += 1) ids.push(await harness.createSession());
    for (const round of [1, 2]) for (const id of ids) await harness.sendPrompt(id, `Turn ${round}.`, { timeoutMs: 120_000 });
    await Bun.sleep(1_500);
    const counts = { sessions: 0, followed: 0, named_by_previous: 0, named_by_applied: 0, answers: 0 };
    const project = harness.env.workdir;
    for (const id of ids) {
        const status = await harness.host.contextRequest({ project_root: project, harness: "opencode", session: id }, { method: "session.status", session_id: id });
        const ledger = status.edit_confirmation as Json | undefined;
        if (!ledger) continue;
        counts.sessions += 1;
        counts.answers += Number(ledger.answers ?? 0);
        counts.followed += Number(ledger.followed ?? 0);
        counts.named_by_previous += Number(ledger.named_by_previous ?? 0);
        counts.named_by_applied += Number(ledger.confirmed ?? 0);
    }
    const passes = passLines(readFileSync(harness.logPath, "utf8"));
    record.counts = counts;
    record.passes = { lines: passes.length, applied: passes.filter((pass) => pass.applied).length };
    record.provider_requests = harness.mock.requests().length;
} catch (error) {
    record.failure = { message: (error as Error).message.slice(0, 2000), stack: (error as Error).stack?.slice(0, 1500) };
    console.error(`${NAME} failed: ${(error as Error).message.slice(0, 600)}`);
} finally {
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await h?.dispose().catch((error) => console.error(`dispose: ${(error as Error).message.slice(0, 300)}`));
}
console.log(`${NAME} done: ${JSON.stringify(record.counts ?? record.failure)} passes=${JSON.stringify(record.passes)}`);
process.exit(0);

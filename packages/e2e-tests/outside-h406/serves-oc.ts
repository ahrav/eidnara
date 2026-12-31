/**
 * Outside seat h406 (explore, system; O5.3): the serve count of `serves.ts`, in OpenCode. One verified project memory
 * and thirty more are seeded as `tests/rust-native-delivery.test.ts` seeds one; then real OpenCode sessions run
 * (`opencode serve`, the repository's plugin, the mock provider), each a fresh session of the project: two with a
 * window that holds everything, then, behind a restart with a window of `H406_SCAN_WINDOW` tokens, one for each size
 * of a first prompt in `H406_SCAN_BYTES`. Behind each session the record holds, for every request of a turn that the
 * model got, whether it held the memory block, and what `review.use_outcome` answers for the memory.
 *
 * `H406_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h406/serves-oc.ts`; `H406_SERVE_AT_CONFIRMATION` as in `serves.ts`.
 * No part of a tree that lands; it asserts nothing about the product.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { memoryId } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";
import { ledgerLines } from "./ledger";

type Json = Record<string, unknown>;
const SCRATCH = process.env.H406_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H406_SCRATCH names the seat's scratch directory");
const OUT = process.env.H406_OUT ?? join(SCRATCH, "out");
const NAME = process.env.H406_NAME ?? "serves-oc";
const EXTRA = Number(process.env.H406_EXTRA_MEMORIES ?? 30);
const SCAN_WINDOW = Number(process.env.H406_SCAN_WINDOW ?? 20_000);
const SCAN = (process.env.H406_SCAN_BYTES ?? "20000,30000,40000,50000").split(",").filter(Boolean).map(Number);
const AT_CONFIRMATION = process.env.H406_SERVE_AT_CONFIRMATION ?? "";
const MEMORY = { category: "PROJECT_RULES", text: "H406-SERVED Run the linter before every commit." };
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(6);

mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const record: Json = { cell: NAME, serve_at_confirmation: AT_CONFIRMATION, sessions: [] as unknown[] };
const sessions = record.sessions as Json[];
let h: RustTestHarness | undefined;
try {
    h = await RustTestHarness.createWithHost({ modelContextLimit: 200_000 }, async (env) =>
        HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: process.env.H406_FIXTURE_BIN ?? (await buildDirectHostFixture()),
            daemonConfig: { memory: { auto_capture: false } },
            ...(AT_CONFIRMATION ? { daemonEnv: { EIDNARA_H406_SERVE_AT_CONFIRMATION: AT_CONFIRMATION } } : {}),
        }),
    );
    const harness = h;
    const created = await runScriptedToolCall(harness, await harness.createSession(), {
        tool: "eidnara_memory",
        input: { action: "create", content: MEMORY.text, category: MEMORY.category },
        prompt: "Record this workspace convention as project memory.",
    });
    const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created.resultText)?.[1];
    if (!anchor) throw new Error(`memory create returned no object: ${created.resultText}`);
    const id = memoryId("h406-served-oc");
    record.memory = { id, anchor, admitted: await harness.host.memorySeed(anchor, id, MEMORY.category, MEMORY.text) };
    for (let n = 1; n <= EXTRA; n += 1)
        await harness.host.memorySeed(anchor, memoryId(`h406-extra-oc-${n}`), MEMORY.category, `H406-EXTRA-${n} ${"Keep the changelog in step with each release of the package. ".repeat(5)}`);
    const project = harness.env.workdir;
    const review = { project_root: project, harness: "opencode", session: "h406-review" };
    const counts = async (): Promise<unknown> => {
        try {
            return await harness.host.contextRequest(review, { session_id: review.session, project_root: project, method: "review.use_outcome", object_id: id });
        } catch (error) {
            return { error: (error as Error).message.slice(0, 200) };
        }
    };
    record.counts_before = await counts();

    // `counted` is what the mock provider says it counted for each request: about the size of the session's first prompt.
    const run = async (name: string, prompts: string[], counted = 1_000): Promise<void> => {
        harness.resetMock();
        harness.mock.setDefault({ text: "ok", usage: { input_tokens: counted, output_tokens: 10, cache_creation_input_tokens: 0 } });
        const session = await harness.createSession();
        const logBefore = readFileSync(harness.logPath, "utf8").length;
        for (const prompt of prompts) await harness.sendPrompt(session, prompt, { timeoutMs: 120_000 });
        await Bun.sleep(1_500);
        const requests = harness.mainRequests().map((request) => {
            const text = JSON.stringify((request.body as Json).messages ?? []);
            return { bytes: text.length, has_block: text.includes("<project-memory>"), has_memory: text.includes("H406-SERVED") };
        });
        const status = await harness.host.contextRequest({ project_root: project, harness: "opencode", session }, { method: "session.status", session_id: session });
        const log = readFileSync(harness.logPath, "utf8").slice(logBefore);
        sessions.push({
            name,
            session,
            prompts: prompts.length,
            requests,
            pass_lines: log.split("\n").filter((line) => line.includes("rust pass: ")).map((line) => /decision=\S+|applied=\S+|admission=\S+/g.exec(line)?.[0] && (line.match(/decision=\S+|applied=\S+|admission=\S+/g) ?? []).join(" ")),
            declined: log.split("\n").filter((line) => /pass declined|do not fit/.test(line)).map((line) => line.slice(0, 260)),
            edit_confirmation: status.edit_confirmation ?? null,
            ledger: ledgerLines(harness.host.hostLog(), session).map((line) => `${line.answer} ${line.action} applied_named=${line.applied_named} previous_named=${line.previous_named} ${line.verdict}`),
            use_outcome: await counts(),
        });
    };

    const prompts = [`Turn one. ${FILL}`, `Turn two. ${FILL}`];
    await run("applied", prompts);
    await run("single", [prompts[0] ?? "Turn one."]);
    await harness.restart({ modelContextLimit: SCAN_WINDOW });
    for (const bytes of SCAN)
        await run(`scan-${SCAN_WINDOW}-${bytes}`, [`Turn one. ${"x".repeat(Math.max(0, bytes - 10))}`, "Go on."], Math.ceil(bytes / 3.5));
} catch (error) {
    record.failure = { message: (error as Error).message.slice(0, 2000), stack: (error as Error).stack?.slice(0, 1500) };
    console.error(`${NAME} failed: ${(error as Error).message.slice(0, 600)}`);
} finally {
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await h?.dispose().catch((error) => console.error(`dispose: ${(error as Error).message.slice(0, 300)}`));
}
for (const session of sessions)
    console.log(
        `${String(session.name)}: requests=${JSON.stringify((session.requests as Json[]).map((request) => (request.has_block ? "block" : "no-block")))} served_sessions=${JSON.stringify((session.use_outcome as Json).served_sessions ?? session.use_outcome)} acked=${JSON.stringify((session.edit_confirmation as Json | null)?.acked ?? null)} declined=${(session.declined as string[]).length}`,
    );
if (record.failure) console.log(JSON.stringify(record.failure).slice(0, 1200));
process.exit(0);

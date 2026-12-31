/**
 * Outside seat h406 (explore, system; O5.3): what the daemon's count of serves says of a session whose answers
 * were not applied. One verified project memory is seeded; then real Pi sessions run in this process (Pi's agent
 * session with the repository's plugin as its extension and a faux provider, as `tests/pi-rust-delivery.test.ts`
 * runs them), each a fresh session of the same project:
 *
 *  - `applied`: a window that holds everything; the request holds the memory block.
 *  - `window-<n>`: a model window of n tokens, for which the plugin declines what Eidnara adds and Pi sends its own
 *    array.
 *  - `undone`: a second extension behind the plugin puts Pi's own messages back, so the plugin has applied and the
 *    model gets none of it.
 *
 * Behind each session the record holds, for every request the model got, whether it held the memory block and the
 * memory's text; the notices the person got; the ledger of this branch for the session; and what
 * `review.use_outcome` answers for the memory (`served_sessions`, the "Unretired serves" of `eidnara review`).
 *
 * `H406_SCRATCH=<dir> bun outside-h406/serves.ts`. No part of a tree that lands; it asserts nothing about the product.
 */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createdId } from "../src/memory-tool-results";
import { awaitStore, callTool, memoryId, pluginModules, userConfig } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { ledgerLines } from "./ledger";

type Json = Record<string, unknown>;
const SCRATCH = process.env.H406_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H406_SCRATCH names the seat's scratch directory");
const OUT = process.env.H406_OUT ?? join(SCRATCH, "out");
const NAME = process.env.H406_NAME ?? "serves";
const WINDOWS = (process.env.H406_WINDOWS ?? "8000").split(",").filter(Boolean).map(Number);
const MEMORY = { category: "PROJECT_RULES", text: "H406-SERVED Run the linter before every commit." };
/** More verified memories beside the one that is counted, so that what Eidnara adds to a request is longer. */
const EXTRA = Number(process.env.H406_EXTRA_MEMORIES ?? 0);
/** A model window, and sizes in bytes of a first prompt: one session each, for a request that the plugin declines. */
const SCAN_WINDOW = Number(process.env.H406_SCAN_WINDOW ?? 20_000);
const SCAN = (process.env.H406_SCAN_BYTES ?? "").split(",").filter(Boolean).map(Number);
/** Starts the daemon with the switch by which a serve waits for a request that names an answer which carried it. */
const AT_CONFIRMATION = process.env.H406_SERVE_AT_CONFIRMATION ?? "";
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(6);

const root = join(SCRATCH, "d", NAME);
rmSync(root, { recursive: true, force: true });
const dataDir = join(root, "data");
const project = join(root, "project");
const configHome = join(root, "config");
mkdirSync(dataDir, { recursive: true, mode: 0o700 });
mkdirSync(project, { recursive: true });
mkdirSync(OUT, { recursive: true });

const record: Json = { cell: NAME, sessions: [] as unknown[] };
const sessions = record.sessions as unknown[];
let stack: HermeticHostStack | undefined;
const savedConfigHome = process.env.XDG_CONFIG_HOME;
try {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: process.env.H406_FIXTURE_BIN ?? (await buildDirectHostFixture()),
        startTimeoutMs: 120_000,
        ...(AT_CONFIRMATION ? { daemonEnv: { EIDNARA_H406_SERVE_AT_CONFIRMATION: AT_CONFIRMATION } } : {}),
    });
    record.serve_at_confirmation = AT_CONFIRMATION;
    const host = stack;
    userConfig(configHome, host.connectionFile);
    process.env.XDG_CONFIG_HOME = configHome;
    const { agent, extension } = await pluginModules();
    const notices: string[] = [];
    const open = (options: Json) => {
        extension.__test.clearPiEidnaraActive();
        return agent.createTestAgentSession({
            cwd: project,
            extensionFactories: [extension.default],
            contextWindow: 1_000_000,
            ui: { notify: (text: unknown) => void notices.push(String(text)) },
            ...options,
        });
    };
    await awaitStore(host, project);
    const anchor = createdId(await callTool(open, "eidnara_memory", { action: "create", content: MEMORY.text, category: MEMORY.category }));
    const id = memoryId("h406-served");
    const admitted = await host.memorySeed(anchor, id, MEMORY.category, MEMORY.text);
    record.memory = { id, anchor, admitted };
    for (let n = 1; n <= EXTRA; n += 1)
        await host.memorySeed(anchor, memoryId(`h406-extra-${n}`), MEMORY.category, `H406-EXTRA-${n} ${"Keep the changelog in step with each release of the package. ".repeat(5)}`);
    record.extra_memories = EXTRA;
    const review = { project_root: project, harness: "pi", session: "h406-review" };
    const counts = async (): Promise<unknown> => {
        try {
            return await host.contextRequest(review, { session_id: review.session, project_root: project, method: "review.use_outcome", object_id: id });
        } catch (error) {
            return { error: (error as Error).message.slice(0, 200) };
        }
    };
    record.counts_before = await counts();
    notices.length = 0;

    const run = async (name: string, options: Json, prompts: string[]): Promise<void> => {
        const h = await open(options);
        let sessionId = "";
        let status: Json = {};
        try {
            for (const prompt of prompts) await h.session.prompt(prompt);
            sessionId = String((h.sessionManager as { getSessionId?: () => string }).getSessionId?.() ?? "");
            if (sessionId)
                status = await host.contextRequest({ project_root: project, harness: "pi", session: sessionId }, { method: "session.status", session_id: sessionId });
        } finally {
            await h.dispose();
        }
        // The serve is written behind the pass; its job has a quarter of a second.
        await Bun.sleep(1_000);
        const requests = (h.requests as { messages: unknown[] }[]).map((request) => {
            const text = JSON.stringify(request.messages);
            return { messages: request.messages.length, bytes: text.length, has_block: text.includes("<project-memory>"), has_memory: text.includes("H406-SERVED") };
        });
        sessions.push({
            name,
            session: sessionId,
            prompts: prompts.length,
            requests,
            notices: notices.splice(0).map((notice) => notice.slice(0, 220)),
            edit_confirmation: status.edit_confirmation ?? null,
            ledger: sessionId ? ledgerLines(host.hostLog(), sessionId).map((line) => `${line.answer} ${line.action} applied_named=${line.applied_named} previous_named=${line.previous_named} ${line.verdict}`) : [],
            use_outcome: await counts(),
        });
    };

    const prompts = [`Turn one. ${FILL}`, `Turn two. ${FILL}`];
    await run("applied", {}, prompts);
    await run("applied-three", {}, [...prompts, `Turn three. ${FILL}`]);
    await run("single", {}, [prompts[0] ?? "Turn one."]);
    for (const window of WINDOWS) await run(`window-${window}`, { contextWindow: window }, prompts);
    // A second extension, registered behind the plugin: its handler runs on the plugin's array and puts Pi's own back.
    const undo = (pi: { on: (event: string, handler: (event: unknown, ctx: { sessionManager: { buildSessionProjection: () => { messages: unknown[] } } }) => unknown) => void }) => {
        pi.on("context", (_event, ctx) => ({ messages: ctx.sessionManager.buildSessionProjection().messages.filter((message) => (message as Json).role !== "system") }));
    };
    await run("undone", { extensionFactories: [extension.default, undo] }, prompts);
    for (const bytes of SCAN)
        await run(`scan-${SCAN_WINDOW}-${bytes}`, { contextWindow: SCAN_WINDOW }, [`Turn one. ${"x".repeat(Math.max(0, bytes - 10))}`, "Go on."]);
} catch (error) {
    record.failure = { message: (error as Error).message, stack: (error as Error).stack };
    console.error(`${NAME} failed: ${(error as Error).message}`);
} finally {
    if (savedConfigHome === undefined) delete process.env.XDG_CONFIG_HOME;
    else process.env.XDG_CONFIG_HOME = savedConfigHome;
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await stack?.stop().catch(() => undefined);
    rmSync(root, { recursive: true, force: true });
}
for (const session of sessions as Json[])
    console.log(
        `${String(session.name)}: requests=${JSON.stringify((session.requests as Json[]).map((request) => `${request.has_block ? "block" : "no-block"}/${request.has_memory ? "text" : "no-text"}`))} use_outcome=${JSON.stringify(session.use_outcome)} ledger=${JSON.stringify(session.edit_confirmation)} notices=${(session.notices as string[]).length}`,
    );
if (record.failure) console.log(JSON.stringify(record.failure).slice(0, 1500));
process.exit(0);

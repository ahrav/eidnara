import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

/**
 * An outside seat's probe (h107, attack, faults): a Pi session that outlives its daemon.
 *
 * The daemon is ended with SIGKILL behind one turn, stays away for the next, and is started again
 * under the same data root. The user types one statement in each of three turns: ahead of the end,
 * while no daemon runs, and behind the return. Each corrects the one before it.
 *
 * Each statement is queued once, which holds: an offer the daemon did not take leaves the session's
 * stored leaf where it was, so the next checkpoint offers the entry again, and the daemon keeps one
 * row for a message. The order does not hold: the statement typed behind the return goes out at its
 * submit, alone, and the one typed while no daemon ran follows at that turn's end. The daemon reads
 * its queue in the order of the rows (`created_at_ms`, the enqueue time, then `rowid`), so the
 * earlier statement is extracted behind the later one, and where the model names the stored rule it
 * contradicts as replaced, the next session is given the rule the user had corrected.
 */

const piPrereqs = detectPiPrereqs();
const rustPrereqs = detectRustModePrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

/** The model of the Pi harness's mock provider, which the daemon names as the capture's. */
const MODEL_REF = "anthropic/claude-haiku-4-5";
const BEFORE = "Use port 4000 for the staging server.";
const WHILE_AWAY = "Use port 4321 for the staging server, not 4000.";
const BEHIND = "Use port 5000 for the staging server, not 4321.";

interface Source {
    text: string;
    /** Whether the daemon still owes the source an extraction. */
    open: boolean;
}

/** The user's capture sources the daemon queued, for `sessionId` or for every session, in the queue's order. */
function typedRows(dataDir: string, sessionId: string | null): Source[] {
    for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
        if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
        const db = new Database(join(dataDir, name), { readonly: true });
        try {
            const table = db
                .query(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                )
                .get();
            if (!table) continue;
            return db
                .query<{ text: string; open: number }, [string | null]>(
                    "SELECT text, commit_seq IS NULL AND abandoned_at_ms IS NULL AS open FROM memory_capture_jobs WHERE (?1 IS NULL OR session_id = ?1) AND role = 'user' ORDER BY created_at_ms, rowid",
                )
                .all(sessionId)
                .map((row) => ({ text: row.text, open: row.open === 1 }));
        } finally {
            db.close();
        }
    }
    return [];
}

/**
 * The extraction a model gives for the capture prompt: each of the user's port statements is a
 * rule, and it names a stored port rule as the one it replaces, as a model does for a message that
 * contradicts a stored statement.
 */
function extraction(prompt: string): string {
    const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages?: Array<{ id: string; role: string; text: string }>;
        existing_memories?: Array<{ id: string; content: string }>;
    };
    const stored = (parsed.existing_memories ?? []).find((memory) =>
        memory.content.includes("for the staging server"),
    );
    const decisions = (parsed.messages ?? []).map((source) => {
        const rule = source.role === "user" && source.text.startsWith("Use port ");
        const memory = { category: "PROJECT_RULES", content: source.text, quote: source.text };
        const replaces = stored ? { replaces: stored.id } : {};
        return {
            message_id: source.id,
            memories: rule ? [{ ...memory, speaker: "user", ...replaces }] : [],
        };
    });
    return JSON.stringify({ version: 1, decisions });
}

function textOf(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as Array<{ type?: string; text?: string }>)
        .map((part) => (part.type === "text" ? (part.text ?? "") : ""))
        .join("");
}

/** The last user message of a capture request, and nothing for any other request of the mock. */
function capturePrompt(body: Record<string, unknown>): string | undefined {
    const messages = (body.messages ?? []) as Array<{ role: string; content: unknown }>;
    const last = textOf(messages.filter((message) => message.role === "user").at(-1)?.content);
    const system = JSON.stringify(body.system ?? "");
    return system.includes("Extract durable project memory") && last.includes('"existing_memories"')
        ? last
        : undefined;
}

interface Run {
    stack: HermeticHostStack;
    env: PiIsolatedEnv;
    hostRoot: string;
    dataDir: string;
    h: PiTestHarness;
}

/** A Pi process of `env` on the daemon; with `extracts`, the mock answers a capture prompt with [`extraction`]. */
async function pi(env: PiIsolatedEnv, stack: HermeticHostStack, extracts: boolean) {
    const h = await PiTestHarness.create({
        env,
        eidnaraConfig: {
            host: { connection_file: stack.connectionFile },
            ...(extracts ? { history_summarizer: { model: MODEL_REF } } : {}),
            memory: {
                enabled: true,
                auto_capture: true,
                auto_search: { enabled: false },
                git_commit_indexing: { enabled: false },
            },
        },
        // Without the matcher below this answer forms no extraction, so each queued row keeps its text.
        mockDefault: {
            text: "Noted.",
            usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
        },
    });
    if (extracts) {
        h.mock.addMatcher((body) => {
            const prompt = capturePrompt(body);
            if (prompt === undefined) return null;
            const usage = { input_tokens: 50, output_tokens: 50, cache_creation_input_tokens: 0 };
            return { text: extraction(prompt), usage };
        });
    }
    return h;
}

/** A daemon under a data root of its own and a Pi process on it. */
async function open(extracts: boolean): Promise<Run> {
    const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-restart-host-")));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir, { recursive: true });
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonConfig: {
            history_summarizer: { module_model: extracts ? MODEL_REF : "fixture/deterministic" },
            memory: { auto_capture: true },
        },
    });
    const env = createPiIsolatedEnv();
    await awaitStore(stack, env.workdir);
    return { stack, env, hostRoot, dataDir, h: await pi(env, stack, extracts) };
}

async function close(run: Run): Promise<void> {
    await run.h.dispose().catch(() => undefined);
    await run.stack.stop().catch(() => undefined);
    rmSync(run.env.baseDir, { recursive: true, force: true });
    rmSync(run.hostRoot, { recursive: true, force: true });
}

/**
 * Types the three statements, a turn each, and answers the session's id. With `away`, the daemon is
 * ended behind the first turn and started again behind the second. The first statement's source is
 * queued, and with `extracts` stored, before the second is typed.
 */
async function typeThree(run: Run, away: boolean, extracts: boolean): Promise<string> {
    const sessionId = (await run.h.getState()).sessionId;
    if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
    await run.h.sendPrompt(BEFORE, { timeoutMs: 120_000 });
    await waitFor(
        "the first statement's source",
        () => {
            const first = typedRows(run.dataDir, sessionId)[0];
            return first && !(extracts && first.open) ? true : undefined;
        },
        60_000,
        () => JSON.stringify(typedRows(run.dataDir, sessionId)),
    );
    if (away) await run.stack.crashHost();
    await run.h.sendPrompt(WHILE_AWAY, { timeoutMs: 120_000 });
    if (away) {
        await run.stack.restartHost();
        await awaitStore(run.stack, run.env.workdir);
    }
    await run.h.sendPrompt(BEHIND, { timeoutMs: 120_000 });
    return sessionId;
}

/**
 * The `<project-memory>` block of the first model request of a later Pi session of the project,
 * once the three statements are extracted. A source whose extraction the daemon refused waits for
 * a later drain, which a further turn brings.
 */
async function laterSessionBlock(away: boolean): Promise<string> {
    const run = await open(true);
    try {
        const sessionId = await typeThree(run, away, true);
        const rows = () => typedRows(run.dataDir, sessionId);
        for (let turn = 0; ; turn += 1) {
            await Bun.sleep(3_000);
            const typed = rows().slice(0, 3);
            if (typed.length === 3 && typed.every((row) => !row.open)) break;
            if (turn === 6) throw new Error(`sources stay open: ${JSON.stringify(rows())}`);
            await run.h.sendPrompt("Thanks.", { timeoutMs: 120_000 });
        }
        await run.h.dispose();
        run.h = await pi(run.env, run.stack, true);
        await run.h.sendPrompt("Which port does the staging server use?", { timeoutMs: 120_000 });
        const asked = run.h.mock
            .requests()
            .find((request) => capturePrompt(request.body) === undefined);
        const sent = JSON.stringify(asked?.body ?? {});
        return /<project-memory>[\s\S]*?<\/project-memory>/.exec(sent)?.[0] ?? sent;
    } finally {
        await close(run);
    }
}

describe.skipIf(!prereqs.ok)("a Pi session whose daemon ends and comes back", () => {
    /** The user's rows once the three statements are queued, in the queue's order. */
    async function queued(): Promise<string[]> {
        const run = await open(false);
        try {
            const sessionId = await typeThree(run, true, false);
            const texts = () => typedRows(run.dataDir, sessionId).map((row) => row.text);
            return await waitFor(
                "the rows of the statements typed while no daemon ran and behind its return",
                () =>
                    texts().includes(WHILE_AWAY) && texts().includes(BEHIND) ? texts() : undefined,
                60_000,
                () => JSON.stringify(texts()),
            );
        } finally {
            await close(run);
        }
    }

    // Holds today: nothing typed is lost, and nothing is queued twice.
    it("queues each typed statement once, the one typed while no daemon ran among them", async () => {
        expect([...(await queued())].sort()).toEqual([BEFORE, WHILE_AWAY, BEHIND].sort());
    }, 600_000);

    // Fails today: the statement typed behind the daemon's return stands ahead of the one typed
    // while it was away, so the daemon extracts the correction first and the corrected rule second.
    it("queues the statements in the order the user typed them", async () => {
        expect(await queued()).toEqual([BEFORE, WHILE_AWAY, BEHIND]);
    }, 600_000);

    // The control: with the daemon up throughout, the next session is given the user's last word.
    it("gives the next session the last statement where the daemon ran throughout", async () => {
        const block = await laterSessionBlock(false);
        expect(block).toContain(`User stated: ${BEHIND}`);
        expect(block).not.toContain(WHILE_AWAY);
    }, 600_000);

    // Fails today: the next session is given the port the user corrected, and not the last one.
    it("gives the next session the last statement where the daemon was away for the second", async () => {
        const block = await laterSessionBlock(true);
        expect(block).toContain(`User stated: ${BEHIND}`);
        expect(block).not.toContain(WHILE_AWAY);
    }, 600_000);

    // Fails today: a statement the daemon did not take is offered again by its own session alone,
    // at a later checkpoint of the same process or once the user resumes that session. A session
    // that ends while the daemon is away leaves the statement in Pi's session file, and no later
    // session of the project offers it.
    it("queues a statement typed while no daemon ran where its session ended before the daemon was back", async () => {
        const run = await open(false);
        const asked = "Which port does the staging server use?";
        try {
            await run.h.sendPrompt(BEFORE, { timeoutMs: 120_000 });
            await run.stack.crashHost();
            await run.h.sendPrompt(WHILE_AWAY, { timeoutMs: 120_000 });
            // The user quits Pi, the daemon comes back, and the user opens the project again.
            await run.h.dispose();
            await run.stack.restartHost();
            await awaitStore(run.stack, run.env.workdir);
            run.h = await pi(run.env, run.stack, false);
            await run.h.sendPrompt(asked, { timeoutMs: 120_000 });
            const texts = () => typedRows(run.dataDir, null).map((row) => row.text);
            await waitFor(
                "the later session's own source",
                () => (texts().includes(asked) ? true : undefined),
                60_000,
                () => JSON.stringify(texts()),
            );
            // A later offer would come with the later session's checkpoint, which has run by now.
            await Bun.sleep(3_000);
            expect([...texts()].sort()).toEqual([BEFORE, WHILE_AWAY, asked].sort());
        } finally {
            await close(run);
        }
    }, 600_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi daemon-restart prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});

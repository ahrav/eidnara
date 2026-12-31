import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { faultControl } from "../src/fault-control";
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
 * Each statement is queued once: an offer the daemon did not take leaves the session's stored leaf
 * where it was, so a later offer holds the entry again, and the daemon keeps one row for a message.
 * The queue holds them in typed order: the offer at the third submit sends the statement typed while
 * no daemon ran ahead of the new one. The daemon reads its queue in the order of the rows
 * (`created_at_ms`, the enqueue time, then `rowid`), so with the third statement ahead of the second
 * the earlier one would be extracted last where no source waits for a retry, and where the model
 * names the stored rule it contradicts as replaced, the next session would be given the rule the
 * user had corrected.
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

/**
 * Added to the time the daemon was away, outlasts the connection backoff that the turn typed
 * meanwhile armed in the extension: 1,000 ms at the first failed dial (`CONNECT_BACKOFF_INITIAL_MS`
 * in `packages/opencode-plugin/src/hooks/context/module-transport.ts`) and doubled at each later
 * one, which waits for the pause before it, so the last is at most 1,000 ms longer than the dials
 * took. Without the wait, on a host whose fixture returns inside the backoff, both of
 * the third turn's offers fall inside it too, and the test types no fourth turn that would send them.
 */
const PAST_CONNECT_BACKOFF_MS = 1_500;

interface Source {
    text: string;
    /** Whether the daemon still owes the source an extraction. */
    open: boolean;
}

/** The user's capture sources the daemon queued for `sessionId`, in the queue's order. */
function typedRows(dataDir: string, sessionId: string): Source[] {
    // The store is open: `awaitStore` ran ahead of each read.
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        return db
            .query<{ text: string; open: number }, [string]>(
                "SELECT text, commit_seq IS NULL AND abandoned_at_ms IS NULL AS open FROM memory_capture_jobs WHERE session_id = ? AND role = 'user' ORDER BY created_at_ms, rowid",
            )
            .all(sessionId)
            .map((row) => ({ text: row.text, open: row.open === 1 }));
    } finally {
        db.close();
    }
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
    // The harness's sweep of fixtures that an ended run left reads the roots of this prefix.
    const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-pi-restart-")));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir, { recursive: true });
    const fixtureBin = await buildDirectHostFixture();
    const env = createPiIsolatedEnv();
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 120_000,
        daemonConfig: {
            history_summarizer: { module_model: extracts ? MODEL_REF : "fixture/deterministic" },
            memory: { auto_capture: true },
        },
    }).catch((error) => {
        rmSync(env.baseDir, { recursive: true, force: true });
        throw error;
    });
    const run = { stack, env, hostRoot, dataDir };
    try {
        await awaitStore(stack, env.workdir);
        return { ...run, h: await pi(env, stack, extracts) };
    } catch (error) {
        await close(run);
        throw error;
    }
}

/**
 * Ends what `run` holds. A process that does not stop is logged and not thrown, since the error
 * would stand in place of the test's own. A daemon that did not stop keeps its root, whose record
 * of it the sweep reads.
 */
async function close(run: Omit<Run, "h"> & Partial<Pick<Run, "h">>): Promise<void> {
    await run.h?.dispose().catch((error) => console.error("Pi did not stop:", error));
    try {
        await run.stack.stop();
        rmSync(run.hostRoot, { recursive: true, force: true });
    } catch (error) {
        console.error(`the daemon of ${run.hostRoot} did not stop:`, error);
    }
    rmSync(run.env.baseDir, { recursive: true, force: true });
}

/** The daemon's process as each of the three statements was typed; `undefined` where none ran. */
type Daemons = [number | undefined, number | undefined, number | undefined];

/** The fault itself: no daemon ran as the second statement was typed, and the third met another process than the first. */
function expectAway([before, meanwhile, behind]: Daemons): void {
    expect(before).toBeNumber();
    expect(meanwhile).toBeUndefined();
    expect(behind).toBeNumber();
    expect(behind).not.toBe(before);
}

/**
 * Types the three statements, a turn each, and answers the session's id with the daemon's process at each
 * statement. With `away`, the daemon is
 * ended behind the first turn and started again behind the second. The first statement's source is
 * queued, and with `extracts` stored, before the second is typed.
 */
async function typeThree(
    run: Run,
    away: boolean,
    extracts: boolean,
): Promise<{ sessionId: string; daemons: Daemons }> {
    const sessionId = (await run.h.getState()).sessionId;
    if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
    const before = run.stack.hostPid();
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
    const left = Date.now();
    if (away) await run.stack.crashHost();
    // The control of the stale update types two messages that correct nothing in the corrections' place.
    const [second, third] = faultControl("no-correction")
        ? ["Thanks, that works.", "Thanks again, that is all."]
        : [WHILE_AWAY, BEHIND];
    const meanwhile = run.stack.hostPid();
    await run.h.sendPrompt(second, { timeoutMs: 120_000 });
    if (away) {
        await run.stack.restartHost();
        await awaitStore(run.stack, run.env.workdir);
        await Bun.sleep(Date.now() - left + PAST_CONNECT_BACKOFF_MS);
    }
    const behind = run.stack.hostPid();
    await run.h.sendPrompt(third, { timeoutMs: 120_000 });
    return { sessionId, daemons: [before, meanwhile, behind] };
}

/**
 * The `<project-memory>` block of the first model request of a later Pi session of the project,
 * once the three statements are extracted. A source whose extraction the daemon refused waits for
 * a later drain, which a further turn brings. Beside it, the daemon's process at each statement.
 */
async function laterSessionBlock(away: boolean): Promise<{ block: string; daemons: Daemons }> {
    const run = await open(true);
    try {
        const { sessionId, daemons } = await typeThree(run, away, true);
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
        const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(sent)?.[0];
        if (block === undefined) throw new Error(`no project-memory block in: ${sent}`);
        return { block, daemons };
    } finally {
        await close(run);
    }
}

describe.skipIf(!prereqs.ok)("a Pi session whose daemon ends and comes back", () => {
    /** The user's rows once the three statements are queued, in the queue's order, and the daemon's process at each. */
    async function queued(): Promise<{ texts: string[]; daemons: Daemons }> {
        const run = await open(false);
        try {
            // The control of the crash leaves the daemon running throughout.
            const away = !faultControl("daemon-away-queued");
            const { sessionId, daemons } = await typeThree(run, away, false);
            const texts = () => typedRows(run.dataDir, sessionId).map((row) => row.text);
            const queued = await waitFor(
                "the rows of the statements typed while no daemon ran and behind its return",
                () =>
                    texts().includes(WHILE_AWAY) && texts().includes(BEHIND) ? texts() : undefined,
                60_000,
                () => JSON.stringify(texts()),
            );
            return { texts: queued, daemons };
        } finally {
            await close(run);
        }
    }

    // Nothing typed is lost, and nothing is queued twice.
    it("queues each typed statement once, the one typed while no daemon ran among them", async () => {
        const { texts, daemons } = await queued();
        expect([...texts].sort()).toEqual([BEFORE, WHILE_AWAY, BEHIND].sort());
        expectAway(daemons);
    }, 600_000);

    // With the statement typed behind the daemon's return ahead of the one typed while it was away,
    // the daemon would extract the correction first and the corrected rule second.
    it("queues the statements in the order the user typed them", async () => {
        const { texts, daemons } = await queued();
        expect(texts).toEqual([BEFORE, WHILE_AWAY, BEHIND]);
        expectAway(daemons);
    }, 600_000);

    // The control: with the daemon up throughout, the next session is given the user's last word.
    it("gives the next session the last statement where the daemon ran throughout", async () => {
        const { block } = await laterSessionBlock(false);
        expect(block).toContain(`User stated: ${BEHIND}`);
        expect(block).not.toContain(WHILE_AWAY);
    }, 600_000);

    // The next session is given the last port, and not the one the user corrected.
    it("gives the next session the last statement where the daemon was away for the second", async () => {
        // The control of the crash leaves the daemon running throughout.
        const { block, daemons } = await laterSessionBlock(!faultControl("daemon-away-block"));
        expect(block).toContain(`User stated: ${BEHIND}`);
        expect(block).not.toContain(WHILE_AWAY);
        expectAway(daemons);
    }, 600_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi daemon-restart prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});

/**
 * Outside seat h233: one road in a Pi session, then a later Pi session of the same project.
 *
 *   TMPDIR=<scratch> EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<release fixture> \
 *     bun outside-h233/roads-pi.ts <road> <out-dir>
 */

import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    admissions,
    commits,
    capturePrompt,
    flatten,
    type Io,
    install,
    MEMORY_CONFIG,
    memoryBlock,
    newScript,
    type RunRecord,
    RULE_FILE,
    roadNamed,
    SENTENCES,
    storedRows,
    type ToolKind,
    tokenOf,
    tokensIn,
    toolResult,
    USAGE,
} from "./roads-lib";

const MODEL_REF = "anthropic/claude-haiku-4-5";
const road = roadNamed(process.argv[2] ?? "");
const outDir = process.argv[3] ?? ".";
const started = new Date().toISOString();
const notes: string[] = [];

const pages = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    fetch(request) {
        const token = new URL(request.url).pathname.slice(1);
        const index = SENTENCES.findIndex((_, at) => tokenOf(at) === token);
        return index < 0
            ? new Response("not found\n", { status: 404 })
            : new Response(`${SENTENCES[index]}\n`, { headers: { "content-type": "text/plain" } });
    },
});

function call(kind: ToolKind, token: string, content?: string) {
    switch (kind) {
        case "shell":
            return { tool: "bash", input: { command: `cat notes/${token}.txt` } };
        case "read":
            return { tool: "read", input: { path: `notes/${token}.txt` } };
        case "search":
            return { tool: "bash", input: { command: `grep -rn ${token} notes` } };
        case "fetch":
            return { tool: "bash", input: { command: `curl -s http://127.0.0.1:${pages.port}/${token}` } };
        case "memory":
            return {
                tool: "eidnara_memory",
                input: { action: "create", content, category: "PROJECT_RULES" },
            };
    }
}

const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h233-pi-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true });
const env = createPiIsolatedEnv();
mkdirSync(join(env.workdir, "notes"), { recursive: true });
SENTENCES.forEach((sentence, index) =>
    writeFileSync(join(env.workdir, "notes", `${tokenOf(index)}.txt`), `${sentence}\n`),
);
if (road.ruleFile) writeFileSync(join(env.workdir, "AGENTS.md"), RULE_FILE);

const fixture = await buildDirectHostFixture();
const stack = await HermeticHostStack.start({
    dataDir,
    fixtureBin: fixture,
    startTimeoutMs: 120_000,
    daemonConfig: {
        history_summarizer: { module_model: MODEL_REF },
        memory: { auto_capture: true },
    },
});
const script = newScript(road.speaker, road.namesDuplicates === true);

interface Session {
    mock: MockProvider;
    rpc: PiRpcClient;
    id: string;
}

async function open(): Promise<Session> {
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    mock.setDefault({ text: "Noted.", usage: USAGE });
    install(mock, script);
    const rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        eidnaraConfig: {
            host: { connection_file: stack.connectionFile },
            history_summarizer: { model: MODEL_REF },
            memory: MEMORY_CONFIG,
        },
    });
    await rpc.start();
    const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
    if (typeof data?.sessionId !== "string") throw new Error("Pi began no session");
    return { mock, rpc, id: data.sessionId };
}

async function close(session: Session): Promise<void> {
    await session.rpc.shutdown().catch(() => undefined);
    await session.mock.stop();
}

async function prompt(session: Session, text: string): Promise<void> {
    const end = session.rpc.waitForEvent((event) => event.type === "agent_end", {
        timeoutMs: 180_000,
        label: "agent_end",
    });
    const response = await session.rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000 });
    if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
    await end;
}

/** The rows of the capture queue that still wait, for any session. */
function waiting(): number {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        const row = db
            .query<{ n: number }, []>(
                "SELECT count(*) AS n FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL",
            )
            .get();
        return row?.n ?? 0;
    } finally {
        db.close();
    }
}

const commit = spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout.trim();
let first: Session | undefined;
let later: Session | undefined;
const record: RunRecord = {
    harness: "pi",
    road: road.name,
    says: road.says,
    speaker: road.speaker,
    commit,
    fixture,
    started,
    ended: "",
    toolBrought: {},
    toolSaid: {},
    offered: script.offered,
    extractions: script.answers,
    captureStatus: undefined,
    rows: [],
    block: "",
    outsideBlock: [],
    search: {},
    admissions: [],
    commits: [],
    list: "",
    notes,
};

try {
    await awaitStore(stack, env.workdir);
    first = await open();
    const session = first;
    const stored = async () =>
        storedRows(
            await stack.contextRequest(
                { project_root: env.workdir, harness: "pi", session: session.id },
                {
                    method: "kernel.read",
                    session_id: session.id,
                    project_root: env.workdir,
                    surface: "explicit_search",
                    gated: false,
                },
            ),
        );
    const io: Io = {
        script,
        prompt: (text) => prompt(session, text),
        call,
        idOf: async (token) =>
            (await stored()).find(
                (row) =>
                    row.object.domain_id === "memory" &&
                    String(row.decision?.payload?.summary ?? "").includes(token),
            )?.object.object_id as string | undefined,
    };
    const acts = [road.act, ...(road.then ? [road.then] : [])];
    for (const [phase, act] of acts.entries()) {
        if (phase === 1) script.speaker = road.thenSpeaker ?? road.speaker;
        for (let index = 0; index < SENTENCES.length; index += 1) {
            const ids = await act(io, index);
            for (const id of ids) {
                const result = toolResult(session.mock.requests(), id);
                record.toolBrought[tokenOf(index)] =
                    result !== undefined && result.includes(SENTENCES[index] as string);
                if (result === undefined) notes.push(`no tool_result for ${id}`);
                else record.toolSaid[tokenOf(index)] = result.slice(0, 400);
            }
        }
        // A source whose extraction the daemon refused waits for a later drain, which a further turn brings.
        for (let turn = 0; ; turn += 1) {
            await Bun.sleep(3_000);
            const open = waiting();
            if (open === 0) break;
            if (turn === 8) {
                notes.push(`${open} capture rows still wait behind ${turn} further turns`);
                break;
            }
            await prompt(session, "Thanks.");
        }
    }
    record.admissions = admissions(dataDir);
    record.commits = commits(dataDir);
    const identity = { project_root: env.workdir, harness: "pi", session: session.id };
    record.captureStatus = await stack.contextRequest(identity, {
        method: "memory.capture.status",
        session_id: session.id,
    });
    record.rows = storedRows(
        await stack.contextRequest(identity, {
            method: "kernel.read",
            session_id: session.id,
            project_root: env.workdir,
            surface: "explicit_search",
            gated: false,
        }),
    );
    await close(session);
    first = undefined;

    later = await open();
    const next = later;
    await prompt(next, "What is left to do here?");
    const asked = next.mock
        .requests()
        .find((request) => capturePrompt(request.body) === undefined && Array.isArray(request.body.tools));
    record.block = memoryBlock(asked?.body);
    record.outsideBlock = tokensIn(flatten(asked?.body).replace(record.block, ""));
    for (let index = 0; index < SENTENCES.length; index += 1) {
        const token = tokenOf(index);
        const id = `toolu_h233_find_${token}`;
        script.pending = { tool: "eidnara_search", input: { query: token }, id };
        await prompt(next, "Please look that up.");
        record.search[token] = toolResult(next.mock.requests(), id) ?? "(no result)";
    }
    const listed: string[] = [];
    for (let index = 0; index < SENTENCES.length; index += 1) {
        const shown = next.rpc
            .waitForEvent(
                (event) => event.type === "extension_ui_request" && flatten(event).includes("Eidnara Memory"),
                { timeoutMs: 20_000, label: "the list" },
            )
            .then((event) => flatten(event))
            .catch(() => "(no answer)");
        await next.rpc.sendCommand(
            "prompt",
            { message: `/eidnara-memory-mark list ${tokenOf(index)}` },
            { timeoutMs: 60_000 },
        );
        listed.push(await shown);
    }
    record.list = listed.join("\n---\n");
} catch (error) {
    notes.push(`FAILED: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`);
    notes.push(`host log: ${stack.hostLog().slice(-3_000)}`);
    notes.push(`pi stderr: ${(first ?? later)?.rpc.getStderr().slice(-3_000)}`);
} finally {
    record.ended = new Date().toISOString();
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `pi-${road.name}.json`), `${JSON.stringify(record, null, 1)}\n`);
    if (first) await close(first);
    if (later) await close(later);
    await stack.stop().catch((error) => console.error("the daemon did not stop:", error));
    pages.stop(true);

    rmSync(hostRoot, { recursive: true, force: true });
    rmSync(env.baseDir, { recursive: true, force: true });
}
console.log(
    `pi ${road.name}: ${record.rows.length} rows, block ${record.block.length} bytes, ${notes.length} notes`,
);
process.exit(notes.some((note) => note.startsWith("FAILED")) ? 1 : 0);

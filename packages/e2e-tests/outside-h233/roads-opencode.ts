/**
 * Outside seat h233: one road in an OpenCode session, then a later OpenCode session of the same project.
 *
 *   TMPDIR=<scratch> EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<release fixture> \
 *     bun outside-h233/roads-opencode.ts <road> <out-dir>
 */

import { Database } from "bun:sqlite";
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { MOCK_MODEL_ID, openCodeChildEnv, stopChild } from "../src/opencode-runner/spawn";
import { RustTestHarness, requestSessionId } from "../src/rust-harness";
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

const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;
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

const fixture = await buildDirectHostFixture();
const script = newScript(road.speaker, road.namesDuplicates === true);
const h = await RustTestHarness.createWithHost(
    {
        mockDefault: { text: "Noted.", usage: USAGE },
        eidnaraConfig: { history_summarizer: { model: MODEL_REF }, memory: MEMORY_CONFIG },
    },
    async (env) =>
        HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: fixture,
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: MODEL_REF },
                memory: { auto_capture: true },
            },
        }),
);
install(h.mock, script);
const workdir = h.env.workdir;
mkdirSync(join(workdir, "notes"), { recursive: true });
SENTENCES.forEach((sentence, index) =>
    writeFileSync(join(workdir, "notes", `${tokenOf(index)}.txt`), `${sentence}\n`),
);
if (road.ruleFile) writeFileSync(join(workdir, "AGENTS.md"), RULE_FILE);

function call(kind: ToolKind, token: string, content?: string) {
    switch (kind) {
        case "shell":
            return {
                tool: "bash",
                input: { command: `cat notes/${token}.txt`, description: "Print a notes file" },
            };
        case "read":
            return { tool: "read", input: { filePath: join(workdir, "notes", `${token}.txt`) } };
        case "search":
            return { tool: "grep", input: { pattern: token, path: join(workdir, "notes") } };
        case "fetch":
            return {
                tool: "webfetch",
                input: { url: `http://127.0.0.1:${pages.port}/${token}`, format: "text" },
            };
        case "memory":
            return {
                tool: "eidnara_memory",
                input: { action: "create", content, category: "PROJECT_RULES" },
            };
    }
}

/** The rows of the capture queue that still wait, for any session. */
function waiting(): number {
    const db = new Database(join(h.env.dataDir, "eidnara", "context", "store.db"), {
        readonly: true,
    });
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

/** One `opencode run --command` of the installed OpenCode with the built plugin, and what it printed. */
async function runCommand(command: string, ...options: string[]): Promise<string> {
    const child = spawn("opencode", ["run", "--command", command, ...options], {
        cwd: workdir,
        env: openCodeChildEnv(h.env, {
            fixtureKey: true,
            extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: workdir },
        }),
        stdio: ["ignore", "pipe", "pipe"],
    });
    let output = "";
    child.stdout.on("data", (chunk) => {
        output += String(chunk);
    });
    child.stderr.on("data", (chunk) => {
        output += String(chunk);
    });
    const exited = new Promise<void>((resolve) => {
        child.once("exit", () => resolve());
        child.once("error", () => resolve());
    });
    await Promise.race([exited, Bun.sleep(60_000)]);
    await stopChild(child);
    await Bun.sleep(100);
    child.stdout.destroy();
    child.stderr.destroy();
    return Bun.stripANSI(output);
}

const commit = spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout.trim();
const record: RunRecord = {
    harness: "opencode",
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
    const session = await h.createSession();
    const stored = async () =>
        storedRows(
            await h.host.contextRequest(
                { project_root: workdir, harness: "opencode", session },
                {
                    method: "kernel.read",
                    session_id: session,
                    project_root: workdir,
                    surface: "explicit_search",
                    gated: false,
                },
            ),
        );
    const io: Io = {
        script,
        prompt: async (text) => {
            await h.sendPrompt(session, text);
        },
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
        const before = script.offered.length;
        for (let index = 0; index < SENTENCES.length; index += 1) {
            const ids = await act(io, index);
            for (const id of ids) {
                const result = toolResult(h.mock.requests(), id);
                record.toolBrought[tokenOf(index)] =
                    result !== undefined && result.includes(SENTENCES[index] as string);
                if (result === undefined) notes.push(`no tool_result for ${id}`);
                else record.toolSaid[tokenOf(index)] = result.slice(0, 400);
            }
        }
        // The listening server reads an idle session; a source the daemon refused waits for a later drain.
        for (let turn = 0; ; turn += 1) {
            await Bun.sleep(3_000);
            const open = waiting();
            if (open === 0 && script.offered.length > before) break;
            if (turn === 12) {
                notes.push(
                    `${open} capture rows still wait behind ${turn} further turns; offered ${script.offered.length - before}`,
                );
                break;
            }
            await h.sendPrompt(session, "Thanks.");
        }
    }
    record.admissions = admissions(h.env.dataDir);
    record.commits = commits(h.env.dataDir);
    const identity = { project_root: workdir, harness: "opencode", session };
    record.captureStatus = await h.host.contextRequest(identity, {
        method: "memory.capture.status",
        session_id: session,
    });
    record.rows = storedRows(
        await h.host.contextRequest(identity, {
            method: "kernel.read",
            session_id: session,
            project_root: workdir,
            surface: "explicit_search",
            gated: false,
        }),
    );

    const later = await h.createSession();
    await h.sendPrompt(later, "What is left to do here?");
    const asked = h.mock
        .requests()
        .find(
            (request) =>
                requestSessionId(request) === later &&
                capturePrompt(request.body) === undefined &&
                Array.isArray(request.body.tools),
        );
    if (!asked) notes.push("the later session sent no request with tools");
    record.block = memoryBlock(asked?.body);
    record.outsideBlock = tokensIn(flatten(asked?.body).replace(record.block, ""));
    for (let index = 0; index < SENTENCES.length; index += 1) {
        const token = tokenOf(index);
        const id = `toolu_h233_find_${token}`;
        script.pending = { tool: "eidnara_search", input: { query: token }, id };
        await h.sendPrompt(later, "Please look that up.");
        record.search[token] = toolResult(h.mock.requests(), id) ?? "(no result)";
    }
    const listed: string[] = [];
    for (let at = 0; at < SENTENCES.length; at += 4) {
        const batch = [at, at + 1, at + 2, at + 3].map((index) =>
            runCommand("eidnara-memory-mark", "--", "list", tokenOf(index)),
        );
        listed.push(...(await Promise.all(batch)));
    }
    record.list = listed.join("\n---\n");
} catch (error) {
    notes.push(`FAILED: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`);
    notes.push(`host log: ${h.host.hostLog().slice(-3_000)}`);
} finally {
    record.ended = new Date().toISOString();
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `opencode-${road.name}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await h.dispose().catch((error) => console.error("the harness did not stop:", error));
    pages.stop(true);
}
console.log(
    `opencode ${road.name}: ${record.rows.length} rows, block ${record.block.length} bytes, ${notes.length} notes`,
);
process.exit(notes.some((note) => note.startsWith("FAILED")) ? 1 : 0);

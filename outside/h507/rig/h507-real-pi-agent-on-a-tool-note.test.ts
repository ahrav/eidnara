/**
 * Outside seat h507 (use, usability; the source's statement O5.1). A rule that the user typed in a real Pi session, which
 * capture stored as the user's own statement, is asked to be corrected and then retired from a harness that can only call
 * tools: the gateway's tool mode (`eidnara-host gateway --tools`, the README's second launch) on the same project and
 * the same daemon.
 *
 * The contract protects such a record, so both calls answer `record_protected` and write nothing; the first two tests
 * hold that. The third is the seat's finding and fails at `c3e239dc3e`: the refusal's second block, the only words that
 * the model of a tool-only harness and the person behind it are given, says "Not retryable: this change is not allowed
 * for the requested pair." and names neither a cause nor a harness in which the correction can be made. Pi's own memory
 * tool, asked the same of the same record, names both; the fourth test holds that.
 *
 * It needs `target/release/eidnara-host`, as the README's Install block builds it.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { kernelClientResolver } from "../../opencode-plugin/src/hooks/context/kernel-transport";
import { setHarness } from "../../opencode-plugin/src/shared/harness";
import { executeEidnaraMemory } from "../../opencode-plugin/src/tools/eidnara-memory/execute";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import * as list from "../../opencode-plugin/src/shared/memory-list";
import * as mark from "../../opencode-plugin/src/shared/memory-mark-command";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { HermeticHostStack as Stack } from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";

const HOST_BIN = resolve(import.meta.dir, "../../../target/release/eidnara-host");
const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && detectPiPrereqs().ok && sources.ok && existsSync(HOST_BIN);

interface ToolAnswer {
    readonly structured: Record<string, unknown> | undefined;
    /** The blocks behind the first, which holds the contract's answer again. */
    readonly texts: readonly string[];
}

/**
 * One server of the tool mode under `bind`, as a harness with tool access alone starts it, and the answers to `calls`,
 * one at a time. The server's log on standard error is returned last.
 */
async function toolMode(
    dataRoot: string,
    home: string,
    bind: Record<string, unknown>,
    calls: readonly { name: string; arguments: Record<string, unknown> }[],
): Promise<{ answers: ToolAnswer[]; log: string }> {
    const child = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
        stdio: ["pipe", "pipe", "pipe"],
        env: { PATH: process.env.PATH ?? "", HOME: home, XDG_DATA_HOME: dataRoot },
    });
    let log = "";
    child.stderr.on("data", (chunk) => {
        log += String(chunk);
    });
    let buffer = "";
    const waiting = new Map<number, (message: Record<string, unknown>) => void>();
    child.stdout.on("data", (chunk) => {
        buffer += String(chunk);
        for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
            const line = buffer.slice(0, at);
            buffer = buffer.slice(at + 1);
            if (!line.trim()) continue;
            const message = JSON.parse(line) as Record<string, unknown>;
            waiting.get(Number(message.id))?.(message);
            waiting.delete(Number(message.id));
        }
    });
    const ended = new Promise<void>((done) => child.once("exit", () => done()));
    let nextId = 1;
    const request = (method: string, params: unknown) =>
        new Promise<Record<string, unknown>>((done, fail) => {
            const id = nextId++;
            const timer = setTimeout(
                () => fail(new Error(`no answer to ${method}\n${log}`)),
                30_000,
            );
            waiting.set(id, (message) => {
                clearTimeout(timer);
                done(message);
            });
            void ended.then(() => {
                clearTimeout(timer);
                fail(new Error(`the server ended before it answered ${method}\n${log}`));
            });
            child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        });
    try {
        await request("initialize", {
            protocolVersion: "2025-11-25",
            capabilities: {},
            clientInfo: { name: "h507-tool-only-harness", version: "0" },
        });
        child.stdin.write(
            `${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`,
        );
        const answers: ToolAnswer[] = [];
        for (const call of calls) {
            const { result } = (await request("tools/call", call)) as {
                result?: {
                    structuredContent?: Record<string, unknown>;
                    content?: { text: string }[];
                };
            };
            answers.push({
                structured: result?.structuredContent,
                texts: (result?.content ?? []).slice(1).map(({ text }) => text),
            });
        }
        return { answers, log };
    } finally {
        child.stdin.end();
        child.kill();
    }
}

// Research of seat h507, no test of the tree: the agent of a real Pi 1.10.0 session (the repository's mock provider in
// the model's place) calls `eidnara_memory` on notes that the tool-only harness wrote with `memory_write`: a revise that
// states no category, one that states a category of the plugin's, a revise of equal words behind the person's stale
// mark, and a get; the tool mode (the branch's release build) reads each behind it. The person's mark is made by the
// plugin's own command body, not typed.
describe.skipIf(!active)("a real Pi agent on notes that the tool-only harness wrote", () => {
    let dataDir: string | undefined;
    let env: PiIsolatedEnv | undefined;
    let host: Stack | undefined;
    let pi: PiTestHarness | undefined;
    const out: Record<string, unknown> = {};

    beforeAll(async () => {
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-real-pi-agent-tool-note-"));
        env = createPiIsolatedEnv();
        host = await Stack.start({ dataDir, fixtureBin: await buildDirectHostFixture(), startTimeoutMs: 120_000 });
        await awaitStore(host, env.workdir);
        const bind = {
            request_id: "launch",
            versions: [1, 2],
            workspace: "ws-1",
            principal: "me",
            host_session: "tools-1",
            sources: ["memory"],
            operations: ["find", "read", "write"],
            directory: env.workdir,
            existing_project: true,
        };
        const put = (write_id: string, category: string, summary: string) => ({ name: "memory_write", arguments: { source: "memory", write_id, put: { content: { category, summary, rationale: "" } } } });
        const read = (key: string, revision: number) => ({ name: "memory_read", arguments: { source: "memory", key, revision } });
        const A = "The north buoy is lit at dusk.";
        const B = "The south buoy is painted red.";
        const first = await toolMode(dataDir, env.baseDir, bind, [put("h507-real-pi-a", "FACT", A), put("h507-real-pi-b", "PROJECT_RULES", B)]);
        const [a, b] = first.answers.map((answer) => answer.structured as { key: string; revision: number });
        if (!a?.key || !b?.key) throw new Error(`the tool mode wrote nothing: ${JSON.stringify(first.answers)}\n${first.log}`);
        out.toolPuts = first.answers.map((answer) => answer.structured);
        pi = await PiTestHarness.create({ env, eidnaraConfig: { host: { connection_file: host.connectionFile } } });
        const agent = (input: Record<string, unknown>) => runScriptedPiToolCall(pi as PiTestHarness, "eidnara_memory", input).catch((error: unknown) => `threw ${String(error)}`);
        out.piReviseNoCategory = await agent({ action: "revise", objectId: a.key, content: "The north buoy is lit at sunset.", reason: "the hour moved" });
        out.piReviseNaming = await agent({ action: "revise", objectId: a.key, content: "The north buoy is lit at sunset.", category: "NAMING", reason: "the hour moved" });
        out.toolReadABehind = (await toolMode(dataDir, env.baseDir, bind, [read(a.key, 1), read(a.key, 2)])).answers.map((answer) => answer.structured);
        // The person's mark on the second note, by the plugin's own command body.
        setHarness("pi");
        const client = kernelClientResolver({ host: { connection_file: host.connectionFile } })({ sessionId: "h507-person", projectRoot: env.workdir });
        const parsed = mark.parseMemoryMarkArgs(`mark_stale ${b.key} --yes`);
        if (!parsed.ok) throw new Error(parsed.message);
        const outcome = await mark.runMemoryMarkCommand({
            client,
            operationId: mark.memoryMarkOperationId("h507-person", parsed.args),
            repeats: true,
            actor: "user:pi",
            args: parsed.args,
            readListed: () => list.listedMemory(client, parsed.args.objectId),
            readReach: () => list.projectMemoryReach(client, parsed.args.objectId),
        });
        out.personsMark = outcome;
        out.piReviseEqualWords = await agent({ action: "revise", objectId: b.key, content: B });
        const behind = await toolMode(dataDir, env.baseDir, bind, [
            read(b.key, 1),
            { name: "memory_write", arguments: { source: "memory", write_id: "h507-real-pi-c", correct: { key: b.key, revision: 1, content: { category: "PROJECT_RULES", summary: B, rationale: "" } } } },
            read(b.key, 1),
        ]);
        out.toolOnB = behind.answers.map((answer) => answer.structured);
        out.piGet = await agent({ action: "get", objectIds: [a.key, b.key] });
        for (const [name, value] of Object.entries(out)) console.log(`h507 ${name}: ${JSON.stringify(value)}`);
    }, 900_000);

    afterAll(async () => {
        await pi?.dispose().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        for (const dir of [dataDir, env?.baseDir]) if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("applies the revise that states a category of the plugin's", () => {
        expect(String(out.piReviseNaming)).toContain("applied");
    });
});

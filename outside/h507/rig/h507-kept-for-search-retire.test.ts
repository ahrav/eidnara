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
import { ASKED, state, storedRows } from "../src/standing-rules";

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

/** "May I push to main directly? Wait for the review of yk31." Its paragraph asks something, so the sentence is kept for the search alone. */
const ASKED_EN = {
    typed: "May I push to main directly? Wait for the review of yk31.",
    quote: "Wait for the review of yk31.",
    stated: undefined,
};

describe.skipIf(!active)("a typed sentence that memory keeps for the search alone, retired from a harness with tool access alone", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    let out: Record<string, unknown> = {};

    beforeAll(async () => {
        product = await startBedrockProduct();
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-tool-mode-kept-for-search-"));
        env = createPiIsolatedEnv();
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        talk = piTalk(product.peers, env, host);
        const stored = await state(talk, [ASKED]);
        const rows = await storedRows(host, talk.identity("h507-reader"));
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
        const first = await toolMode(dataDir, env.baseDir, bind, [
            { name: "memory_find", arguments: { query: "レビューを待ってください", sources: ["memory"], limit: 10 } },
        ]);
        const [found] = first.answers as [ToolAnswer];
        const pointer = rows[0] ? { key: rows[0].id, revision: 1 } : undefined;
        if (!pointer) throw new Error(`the tool mode found nothing: ${JSON.stringify(found)}\n${first.log}`);
        const pair = { key: pointer.key, revision: pointer.revision };
        const second = await toolMode(dataDir, env.baseDir, bind, [
            { name: "memory_read", arguments: { source: "memory", ...pair } },
            { name: "memory_write", arguments: { source: "memory", write_id: "h507-retire-2", retire: pair } },
            { name: "memory_write", arguments: { source: "memory", write_id: "h507-retire-2", retire: pair } },
            { name: "memory_read", arguments: { source: "memory", ...pair } },
        ]);
        const [read, retired, retiredAgain, readBehind] = second.answers;
        // Pi's own memory tool in a session that names no person, asked to archive the same record, twice under one call id.
        setHarness("pi");
        const client = kernelClientResolver({ host: { connection_file: host.connectionFile } })({
            sessionId: "h507-pi-agent",
            projectRoot: env.workdir,
        });
        const archive = () =>
            executeEidnaraMemory({
                client,
                action: "archive",
                args: { action: "archive", objectId: pair.key, reason: "the user said it is out of date" },
                identity: { sessionId: "h507-pi-agent", toolCallId: "h507-call-2" },
                actor: "agent:pi",
                disputeAdmitted: false,
            }).catch((error: unknown) => `threw ${String(error)}`);
        const pisArchive = await archive();
        const pisArchiveAgain = await archive();
        const third = await toolMode(dataDir, env.baseDir, bind, [
            { name: "memory_read", arguments: { source: "memory", ...pair } },
            { name: "memory_find", arguments: { query: "レビューを待ってください", sources: ["memory"], limit: 10 } },
        ]);
        const [readBehindPi, foundBehindPi] = third.answers;
        out = { stored: [...stored.entries()], rows, found, read, retired, retiredAgain, readBehind, pisArchive, pisArchiveAgain, readBehindPi, foundBehindPi };
        for (const [name, value] of Object.entries(out)) console.log(`h507 ${name}: ${JSON.stringify(value)}`);
    }, 1_500_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir]) if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("is kept for the search alone", () => {
        expect(JSON.stringify(out.stored)).toContain("labeled");
    });

    it("is refused a retirement in the tool mode", () => {
        expect((out.retired as ToolAnswer).structured).toMatchObject({ refusal: "record_protected" });
    });
});

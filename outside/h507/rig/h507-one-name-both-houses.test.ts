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
import { configurePrincipal } from "../../opencode-plugin/src/hooks/context/module-transport";
import { ASKED, RULE, state, storedRows } from "../src/standing-rules";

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

// Research of seat h507 for the lead's question of 07:01 UTC on 1 January, no test of the tree: under one name in both
// houses (`principal` "alice" in Pi's configuration and in the tool mode's launch), a sentence that capture keeps for
// that person alone: is it archived by Pi's agent and refused to the tool mode's `retire`? Two sentences of the
// repository's own rules: ASKED, which capture keeps for the search alone, and RULE, the user's own statement.
describe.skipIf(!active)("one name in both houses: a captured sentence kept for that person alone", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    const out: Record<string, unknown> = {};

    beforeAll(async () => {
        product = await startBedrockProduct();
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-one-name-both-houses-"));
        env = createPiIsolatedEnv();
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        talk = piTalk(product.peers, env, host, { principal: "alice" });
        out.stored = [...(await state(talk, [ASKED, RULE])).entries()];
        const rows = await storedRows(host, talk.identity("h507-reader"));
        out.rows = rows;
        const bind = (principal: string) => ({
            request_id: "launch",
            versions: [1, 2],
            workspace: "ws-1",
            principal,
            host_session: "tools-1",
            sources: ["memory"],
            operations: ["find", "read", "write"],
            directory: env?.workdir,
            existing_project: true,
        });
        const read = (key: string) => ({ name: "memory_read", arguments: { source: "memory", key, revision: 1 } });
        const retire = (key: string, write_id: string) => ({ name: "memory_write", arguments: { source: "memory", write_id, retire: { key, revision: 1 } } });
        // Pi's own memory tool in a session under the same name, in the agent's place: the plugin's tool body.
        setHarness("pi");
        configurePrincipal({ name: "alice", file: "/rig/eidnara.jsonc", readAtMs: Date.now() });
        const client = kernelClientResolver({ host: { connection_file: host.connectionFile } })({
            sessionId: "h507-pi-agent",
            projectRoot: env.workdir,
        });
        const archive = (objectId: string, toolCallId: string) =>
            executeEidnaraMemory({
                client,
                action: "archive",
                args: { action: "archive", objectId, reason: "the user said it is out of date" },
                identity: { sessionId: "h507-pi-agent", toolCallId },
                actor: "agent:pi",
                disputeAdmitted: false,
            }).catch((error: unknown) => `threw ${String(error)}`);
        for (const [at, row] of rows.entries()) {
            const name = row.visibility === "labeled" ? "keptForSearch" : "ownStatement";
            const asAlice = await toolMode(dataDir, env.baseDir, bind("alice"), [
                read(row.id),
                retire(row.id, `h507-one-name-${at}`),
                retire(row.id, `h507-one-name-${at}`),
                read(row.id),
            ]);
            const asAnother = await toolMode(dataDir, env.baseDir, bind("me"), [read(row.id)]);
            const pisArchive = await archive(row.id, `h507-call-${at}`);
            const pisArchiveAgain = await archive(row.id, `h507-call-${at}`);
            const behind = await toolMode(dataDir, env.baseDir, bind("alice"), [read(row.id)]);
            out[name] = {
                row,
                toolReadAsAlice: asAlice.answers[0],
                toolRetireAsAlice: asAlice.answers[1],
                toolRetireAgainAsAlice: asAlice.answers[2],
                toolReadBehindTheRetire: asAlice.answers[3],
                toolReadAsAnotherName: asAnother.answers[0],
                pisArchive,
                pisArchiveAgain,
                toolReadBehindPisArchive: behind.answers[0],
            };
        }
        for (const [name, value] of Object.entries(out)) console.log(`h507 ${name}: ${JSON.stringify(value)}`);
    }, 1_500_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir]) if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("holds two captured sentences", () => {
        expect((out.rows as unknown[]).length).toBe(2);
    });
});

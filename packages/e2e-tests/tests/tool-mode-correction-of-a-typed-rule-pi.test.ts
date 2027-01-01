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
import { RULE, shownAs, state } from "../src/standing-rules";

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

describe.skipIf(!active)(
    "a rule that the user typed in Pi, corrected from a harness with tool access alone",
    () => {
        let product: BedrockProduct | undefined;
        let env: PiIsolatedEnv | undefined;
        let dataDir: string | undefined;
        let host: HermeticHostStack | undefined;
        let talk: ReturnType<typeof piTalk> | undefined;
        let found: ToolAnswer;
        let read: ToolAnswer;
        let corrected: ToolAnswer;
        let retired: ToolAnswer;
        let readBehind: ToolAnswer;
        let pis: string;

        beforeAll(async () => {
            product = await startBedrockProduct();
            dataDir = mkdtempSync(join(tmpdir(), "eidnara-tool-mode-typed-rule-"));
            env = createPiIsolatedEnv();
            host = await product.startHost(dataDir, await buildDirectHostFixture());
            talk = piTalk(product.peers, env, host);
            const stored = await state(talk, [RULE]);
            // The rule is memory's as the user's own statement before the tool-only harness asks for it.
            expect(stored.get(shownAs(RULE))).toBe("visible");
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
                {
                    name: "memory_find",
                    arguments: { query: "zq17", sources: ["memory"], limit: 10 },
                },
            ]);
            [found] = first.answers as [ToolAnswer];
            const [pointer] = (found.structured?.results ?? []) as {
                key: string;
                revision: number;
            }[];
            if (!pointer)
                throw new Error(
                    `the tool mode found no rule: ${JSON.stringify(found)}\n${first.log}`,
                );
            const pair = { key: pointer.key, revision: pointer.revision };
            const content = {
                category: "PROJECT_RULES",
                summary: "Name every temporary file with the prefix zq18.",
                rationale: "the user said so in this session",
            };
            const second = await toolMode(dataDir, env.baseDir, bind, [
                { name: "memory_read", arguments: { source: "memory", ...pair } },
                {
                    name: "memory_write",
                    arguments: {
                        source: "memory",
                        write_id: "h507-correct-1",
                        correct: { ...pair, content },
                    },
                },
                {
                    name: "memory_write",
                    arguments: { source: "memory", write_id: "h507-retire-1", retire: pair },
                },
                { name: "memory_read", arguments: { source: "memory", ...pair } },
            ]);
            [read, corrected, retired, readBehind] = second.answers as [
                ToolAnswer,
                ToolAnswer,
                ToolAnswer,
                ToolAnswer,
            ];
            // Pi's own memory tool, asked for the same correction of the same record: the plugin's tool body over its own client.
            setHarness("pi");
            const client = kernelClientResolver({ host: { connection_file: host.connectionFile } })(
                {
                    sessionId: "h507-pi-agent",
                    projectRoot: env.workdir,
                },
            );
            pis = await executeEidnaraMemory({
                client,
                action: "revise",
                args: {
                    action: "revise",
                    objectId: pair.key,
                    content: content.summary,
                    reason: content.rationale,
                },
                identity: { sessionId: "h507-pi-agent", toolCallId: "h507-call-1" },
                actor: "agent:pi",
                disputeAdmitted: false,
            }).catch((error: unknown) => `threw ${String(error)}`);
            for (const [name, value] of Object.entries({
                found,
                read,
                corrected,
                retired,
                readBehind,
                pis,
            }))
                console.log(`h507 ${name}: ${JSON.stringify(value)}`);
        }, 1_500_000);

        afterAll(async () => {
            await talk?.close().catch(() => undefined);
            await host?.stop().catch(() => undefined);
            await product?.stop();
            for (const dir of [dataDir, env?.baseDir])
                if (dir) rmSync(dir, { recursive: true, force: true });
        });

        it("is found and read by the tool-only harness as the user's rule", () => {
            expect(read.structured?.outcome).toBe("content");
            expect(JSON.stringify(read.structured?.content)).toContain(RULE.quote);
        });

        it("is refused a correction and a retirement there, and stands as it was", () => {
            expect(corrected.structured).toMatchObject({ refusal: "record_protected" });
            expect(retired.structured).toMatchObject({ refusal: "record_protected" });
            expect(JSON.stringify(readBehind.structured?.content)).toContain(RULE.quote);
        });

        // Fails at `c3e239dc3e`: the block reads "Not retryable: this change is not allowed for the requested pair."
        it("is told there where the rule can be corrected", () => {
            for (const { texts } of [corrected, retired])
                expect(texts.join(" ")).toMatch(/Pi|OpenCode/);
        });

        it("is told so by Pi's own memory tool, which names the user's statement and the ways on", () => {
            expect(pis).toContain("the user's own statement");
            expect(pis).toContain("mark_stale");
        });
    },
);

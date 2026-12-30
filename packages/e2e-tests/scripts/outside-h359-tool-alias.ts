#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. One retrieval over more than the project's and the person's own scope, as a person with the
 * tool mode can ask for it: a launch of version 2 that lists an alias beside `memory`, and one Find over both.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-tool-alias.ts
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { stopChild } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-tool-alias.md");
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");

async function main(): Promise<void> {
    const product = await startBedrockProduct();
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359t-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    await awaitStore(host, project);
    const lines: string[] = [`# h359 tool alias, ${new Date().toISOString()}`, ""];
    try {
        const bind = {
            request_id: "launch",
            versions: [1, 2],
            workspace: "ws-1",
            principal: "aun",
            host_session: "tools-1",
            sources: ["memory", "team"],
            operations: ["find", "read", "reach"],
            directory: project,
            existing_project: true,
        };
        const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
            env: { XDG_DATA_HOME: dataDir },
            stdio: ["pipe", "pipe", "pipe"],
            timeout: 60_000,
            killSignal: "SIGKILL",
        });
        let log = "";
        server.stderr.on("data", (chunk: Buffer) => {
            log = `${log}${chunk}`.slice(-4_000);
        });
        server.stdin.on("error", () => undefined);
        await once(server, "spawn");
        lines.push(`launch: gateway --tools '${JSON.stringify(bind)}'`);
        try {
            const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
            let id = 0;
            const send = async (method: string, params: object): Promise<string> => {
                id += 1;
                server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
                const { value: line } = await replies.next();
                return String(line).slice(0, 6_000);
            };
            const listed = JSON.parse(await send("tools/list", {}));
            lines.push(
                `tools/list names: ${JSON.stringify((listed.result?.tools ?? []).map((tool: { name: string }) => tool.name))}`,
            );
            for (const sources of [["memory", "team"], ["team"]]) {
                const reply = JSON.parse(
                    await send("tools/call", {
                        name: "memory_find",
                        arguments: { query: "prefix", sources, limit: 8 },
                    }),
                );
                lines.push(
                    `memory_find ${JSON.stringify({ sources })} -> ${JSON.stringify(reply.result?.structuredContent ?? reply)}`,
                );
                for (const block of (reply.result?.content ?? []).slice(1))
                    lines.push(`  further text block: ${String(block.text).slice(0, 600)}`);
            }
        } finally {
            await stopChild(server);
        }
        lines.push(`the launch's log on standard error: ${log.trim().slice(0, 1_500)}`);
    } finally {
        writeFileSync(OUT, `${lines.join("\n")}\n`);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);

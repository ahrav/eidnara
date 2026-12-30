#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. What the store and the surfaces do with a rule of the project's that names its author: two
 * records put through the gateway's seeding mode with `"author":"aun"` and no `own`, one of source kind `user` and one
 * of `assistant`, then read as bex in Pi and through the tool mode. No harness command writes such a record.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-seeded-author.ts
 */

import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { stopChild } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor } from "../src/standing-rules";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-seeded-author.md");
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

type PiTalk = ReturnType<typeof piTalk>;

async function shown(
    talk: PiTalk,
    line: string,
    quietMs = 1_500,
    firstMs = 20_000,
): Promise<string> {
    const got: string[] = [];
    let last = 0;
    const stop = talk.client().onEvent((event) => {
        if (event.type !== "extension_ui_request" || event.method !== "notify") return;
        got.push(String(event.message ?? ""));
        last = Date.now();
    });
    const began = Date.now();
    void talk
        .client()
        .sendCommand("prompt", { message: line })
        .catch(() => undefined);
    while (Date.now() - began < firstMs) {
        await Bun.sleep(100);
        if (got.length > 0 && Date.now() - last > quietMs) break;
    }
    stop();
    return got.join("\n---\n") || "(nothing was shown)";
}

async function main(): Promise<void> {
    writeFileSync(OUT, `# h359 seeded author, Pi, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359a-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    await awaitStore(host, project);
    try {
        section("the two seeding statements");
        mkdirSync(join(dataDir, "eidnara"), { recursive: true });
        writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
        for (const [name, kind, summary] of [
            ["h359-user", "user", "User stated: Name every scratch branch with the prefix vorl17."],
            [
                "h359-assistant",
                "assistant",
                "Run the migration check named plath55 before each release.",
            ],
        ] as const) {
            const statement = {
                workspace: "ws-1",
                directory: project,
                existing_project: true,
                author: "aun",
                write: {
                    put: {
                        name,
                        memory: {
                            category: "PROJECT_RULES",
                            summary,
                            rationale: "",
                            source_kind: kind,
                            lineage: "h359_seed",
                        },
                    },
                },
            };
            const seeded = spawnSync(HOST_BIN, ["gateway", "--seed", JSON.stringify(statement)], {
                env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "" },
                encoding: "utf8",
                timeout: 60_000,
            });
            verbatim(
                `gateway --seed '${JSON.stringify(statement)}'`,
                `status ${seeded.status}\n${seeded.stdout}${seeded.stderr}`.slice(0, 3_000),
            );
        }

        section("read as bex, in Pi");
        const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
        noteFixtureRoot(env.baseDir);
        const bex = piTalk(product.peers, env, host, {
            ...(PI_CLI === null ? {} : { command: PI_CLI }),
            principal: "bex",
        });
        await bex.open();
        const question = "What is left to do here? (seeded)";
        await bex.prompt(question);
        const [request] = requestsFor(bex.peer, question);
        verbatim(
            "the <project-memory> block of the first request",
            request ? memoryBlock(request) || "(no block)" : "(no request)",
        );
        const list = await shown(bex, "/eidnara-memory-mark list");
        verbatim("/eidnara-memory-mark list", list);
        for (const [, id] of list.matchAll(/^- (\S+)$/gm))
            verbatim(
                `/eidnara-memory-mark show ${id}`,
                await shown(bex, `/eidnara-memory-mark show ${id}`),
            );
        await bex.close();

        section("read as bex, through the tool mode");
        const bind = {
            request_id: "launch",
            versions: [1, 2],
            workspace: "ws-1",
            principal: "bex",
            host_session: "tools-1",
            sources: ["memory"],
            operations: ["find", "read"],
            directory: project,
            existing_project: true,
        };
        const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
            env: { XDG_DATA_HOME: dataDir },
            stdio: ["pipe", "pipe", "pipe"],
            timeout: 60_000,
            killSignal: "SIGKILL",
        });
        server.stdin.on("error", () => undefined);
        server.stderr.resume();
        await once(server, "spawn");
        try {
            const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
            let id = 0;
            const call = async (name: string, args: object) => {
                id += 1;
                server.stdin.write(
                    `${JSON.stringify({ jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: args } })}\n`,
                );
                const { value: line } = await replies.next();
                return (
                    (line && JSON.parse(line))?.result?.structuredContent ?? {
                        undecoded: String(line).slice(0, 400),
                    }
                );
            };
            const found = await call("memory_find", {
                query: "prefix migration",
                sources: ["memory"],
                limit: 8,
            });
            const lines = [`memory_find -> ${JSON.stringify(found)}`];
            for (const { source, key, revision } of found.results ?? [])
                lines.push(
                    `memory_read ${key}@${revision} -> ${JSON.stringify(await call("memory_read", { source, key, revision }))}`,
                );
            verbatim("tool mode, versions [1,2], principal bex", lines.join("\n"));
        } finally {
            await stopChild(server);
        }
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);

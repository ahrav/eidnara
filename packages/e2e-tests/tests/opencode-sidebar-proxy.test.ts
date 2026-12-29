import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { rpcPortFilePath } from "@eidnara/opencode/shared/rpc-utils";
import { pinnedOpencodeOnPath } from "../src/bedrock-peer/harness-runtime";

const opencode = pinnedOpencodeOnPath();
const CLIENT = join(import.meta.dir, "../../opencode-plugin/src/shared/rpc-client.ts");
const DIRECTORY = "/workspace/project";

describe.skipIf(!opencode.ok)("the TUI part of the plugin behind a proxy", () => {
    it("finds the plugin's server on this machine in the Bun that OpenCode embeds", async () => {
        if (!opencode.ok) throw new Error(opencode.reason);
        const storage = mkdtempSync(join(tmpdir(), "eidnara-sidebar-proxy-"));
        const ours = Bun.serve({
            hostname: "127.0.0.1",
            port: 0,
            fetch: () => Response.json({ pid: process.pid }),
        });
        let proxied = 0;
        const proxy = Bun.serve({
            hostname: "127.0.0.1",
            port: 0,
            fetch() {
                proxied += 1;
                return new Response("the proxy", { status: 502 });
            },
        });
        try {
            const portFile = rpcPortFilePath(storage, DIRECTORY);
            mkdirSync(dirname(portFile), { recursive: true });
            const record = { port: ours.port, pid: process.pid, started_at: Date.now() };
            writeFileSync(portFile, JSON.stringify(record));
            const script = `
                const { EidnaraRpcClient } = await import(${JSON.stringify(CLIENT)});
                const plain = await fetch("http://127.0.0.1:${ours.port}/health");
                const client = new EidnaraRpcClient(${JSON.stringify(storage)}, "${DIRECTORY}", { retryDelayMs: 0 });
                console.log(JSON.stringify({ plain: plain.status, found: await client.isAvailable() }));`;
            const child = Bun.spawn([opencode.binary, "-e", script], {
                // A dotenv file of the working directory could set NO_PROXY.
                cwd: storage,
                env: {
                    BUN_BE_BUN: "1",
                    HOME: storage,
                    HTTP_PROXY: `http://127.0.0.1:${proxy.port}`,
                    PATH: process.env.PATH ?? "",
                },
                stdout: "pipe",
                stderr: "inherit",
            });
            const output = await new Response(child.stdout).text();
            // The plain request shows that this Bun sends loopback to the proxy when nothing tells it otherwise.
            expect(JSON.parse(output)).toEqual({ plain: 502, found: true });
            expect(proxied).toBe(1);
        } finally {
            ours.stop(true);
            proxy.stop(true);
            rmSync(storage, { recursive: true, force: true });
        }
    }, 60_000);
});

describe.skipIf(opencode.ok)("the TUI part behind a proxy, skip visibility", () => {
    it("prints why it was skipped", () => {
        const reason = opencode.ok ? "" : opencode.reason;
        console.log(`[sidebar-proxy] SKIPPED: ${reason}`);
        expect(reason).not.toBe("");
    });
});

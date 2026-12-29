/**
 * Pi ends at its start where two extensions bring a tool of one name while they load. Another extension with a `todowrite`
 * of its own stands beside Eidnara here, in Pi's own process, as the user starts it. No daemon runs, since none has a part
 * in what Pi registers.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_MOCK_RESPONSE } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, detectPiPrereqs, PI_CLI } from "../src/pi-runner/spawn";

const prereqs = detectPiPrereqs();
if (!prereqs.ok) console.log(`[pi-e2e] SKIPPED: ${prereqs.skipReason ?? "unknown reason"}`);

const THEIRS = `export default (pi) =>
    pi.registerTool({
        name: "todowrite",
        label: "todo",
        description: "The list of the other extension.",
        parameters: { type: "object", properties: {} },
        execute: async () => ({ content: [], details: {} }),
    });
`;

describe.skipIf(!prereqs.ok)("Eidnara beside another extension that has a todowrite", () => {
    for (const [name, order, enabled, says, notices] of [
        ["loaded behind it", "theirs first", true, "other extension", 1],
        ["loaded ahead of it", "ours first", true, "other extension", 1],
        ["with its own list turned off", "theirs first", false, "other extension", 0],
        ["and no such extension", "ours alone", true, "session task list", 0],
        ["and no such extension, turned off", "ours alone", false, undefined, 0],
    ] as const) {
        it(`${name}: Pi starts, and each session has one todowrite at most`, async () => {
            const env = createPiIsolatedEnv();
            const other = join(env.baseDir, "other");
            mkdirSync(other);
            const manifest = { name: "other", type: "module", pi: { extensions: ["./index.js"] } };
            writeFileSync(join(other, "package.json"), JSON.stringify(manifest));
            writeFileSync(join(other, "index.js"), THEIRS);
            const packages = {
                "theirs first": [other, env.pluginDir],
                "ours first": [env.pluginDir, other],
                "ours alone": [env.pluginDir],
            }[order];
            const mock = new MockProvider();
            const { baseURL } = await mock.start();
            mock.setDefault(DEFAULT_MOCK_RESPONSE);
            const rpc = new PiRpcClient({
                env,
                mockProviderURL: baseURL,
                command: PI_CLI ?? undefined,
                eidnaraConfig: {
                    host: { connection_file: join(env.baseDir, "no-daemon.json") },
                    todowrite: { enabled },
                },
                piSettingsExtra: { packages },
            });
            const told: string[] = [];
            rpc.onEvent((event) => {
                const text = event.method === "notify" ? String(event.message) : "";
                if (text.includes("todowrite")) told.push(text);
            });
            /** What the todowrite tools of the next request say of themselves. */
            const listed = async (): Promise<string[]> => {
                const end = rpc.waitForEvent((event) => event.type === "agent_end", {
                    timeoutMs: 60_000,
                    label: "agent_end",
                });
                requireSuccessfulResponse(await rpc.sendCommand("prompt", { message: "hello" }));
                await end;
                const { tools = [] } = (mock.lastRequest()?.body ?? {}) as {
                    tools?: { name: string; description: string }[];
                };
                expect(tools.map((tool) => tool.name)).toContain("eidnara_search");
                return tools
                    .filter((tool) => tool.name === "todowrite")
                    .map((tool) => tool.description);
            };
            const expected = says === undefined ? [] : [expect.stringContaining(says)];
            try {
                await rpc.start();
                expect(await listed()).toEqual(expected);
                // A new session has the extensions loaded anew in the same process.
                requireSuccessfulResponse(await rpc.sendCommand("new_session"));
                expect(await listed()).toEqual(expected);
                expect(told).toHaveLength(notices);
                if (notices > 0) expect(told[0]).toContain('"todowrite": { "enabled": false }');
                expect(rpc.getStderr()).not.toContain("conflicts with");
            } finally {
                await rpc.shutdown().catch(() => undefined);
                await mock.stop();
                rmSync(env.baseDir, { recursive: true, force: true });
            }
        }, 180_000);
    }
});

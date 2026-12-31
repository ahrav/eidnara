#!/usr/bin/env bun
/**
 * Outside seat h405 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. One typed line of a second named person on a note of the project's, in Pi: every event that Pi's
 * RPC shows behind `/eidnara-memory-mark mark_stale <id>` with no `--yes`, and what the first person's list says next.
 *
 *     cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-mark.ts
 */

import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { git } from "../src/source-corpus/materialize";
import { captureConfig, ScriptedModel } from "../src/statement-roads";

const OUT = process.env.H405_OUT ?? join(tmpdir(), "h405-mark-pi.md");
const TURN = { timeoutMs: 180_000 };
const NOTE = "The nightly build writes every log below the directory hx02.";

const lines: string[] = [
    "# Outside seat h405: one typed mark of a second person on a note of the project's, in Pi",
    "",
];
const roots: string[] = [];
const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h405m-")));
roots.push(noteFixtureRoot(root));
const workdir = join(root, "work");
mkdirSync(workdir);
git(workdir, ["init", "-q"]);
const { plugin, daemon } = captureConfig("anthropic/claude-haiku-4-5");
const host = await HermeticHostStack.start({
    dataDir: join(root, "data"),
    fixtureBin: await buildDirectHostFixture(),
    startTimeoutMs: 120_000,
    daemonConfig: daemon,
});
const mock = new MockProvider();
let rpc: PiRpcClient | undefined;
try {
    await awaitStore(host, workdir);
    const { baseURL } = await mock.start();
    const model = new ScriptedModel([]);
    model.install(mock);
    const connection = { host: { connection_file: host.connectionFile } };
    const open = async (principal: string) => {
        await rpc?.shutdown();
        const env = { ...createPiIsolatedEnv(), workdir };
        roots.push(noteFixtureRoot(env.baseDir));
        const pi = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { ...plugin, principal, ...connection },
        });
        rpc = pi;
        await pi.start();
        const { data } = await pi.sendCommand<{ sessionId?: string }>("get_state");
        const prompt = async (message: string) => {
            const end = pi.waitForEvent(({ type }) => type === "agent_end", {
                ...TURN,
                label: message,
            });
            end.catch(() => undefined);
            requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
            await end;
        };
        /** Every event of Pi's RPC behind a typed line, for `ms` milliseconds. */
        const typed = async (line: string, ms: number) => {
            const seen: string[] = [];
            const off = pi.onEvent((event) => seen.push(JSON.stringify(event).slice(0, 2_400)));
            const response = await pi
                .sendCommand("prompt", { message: line }, TURN)
                .catch((error) => String(error));
            await Bun.sleep(ms);
            off();
            lines.push(
                `**${principal} types \`${line}\`**`,
                "",
                "~~~text",
                `response: ${JSON.stringify(response).slice(0, 600)}`,
                ...seen,
                "~~~",
                "",
            );
        };
        return { id: String(data?.sessionId), mock, prompt, typed };
    };
    const mirel = await open("mirel");
    const made = untagged(
        await model.call(mirel, "eidnara_memory", {
            action: "create",
            category: "PROJECT_RULES",
            content: NOTE,
            forProject: true,
        }),
    );
    lines.push("**mirel's agent writes a note for the project**", "", "~~~text", made, "~~~", "");
    const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(made)?.[1] ?? "";
    const tovik = await open("tovik");
    await tovik.typed("/eidnara-memory-mark list", 4_000);
    await tovik.typed(`/eidnara-memory-mark mark_stale ${id}`, 12_000);
    const again = await open("mirel");
    await again.typed("/eidnara-memory-mark list", 4_000);
} finally {
    writeFileSync(OUT, `${lines.join("\n")}\n`);
    try {
        await rpc?.shutdown();
        await mock.stop();
    } finally {
        await host.stop();
    }
    for (const made of roots) removeFixtureRoot(made);
}
console.log(`written: ${OUT}`);
process.exit(0);

// Seat h264's walk of a document that is taken away under an open session, with no process started anew.
// Run from packages/e2e-tests:
//   H264_HARNESS=oc|pi H264_FOLD_BEFORE=1|0 bun test ../../outside/h264/rig/walk-live.test.ts --timeout 900000
// Source capture is off. A session works (and folds once where H264_FOLD_BEFORE=1); then STRUCTURE.md is deleted and
// docs/LOCKED.md gets mode 000 while the session, the harness and the daemon go on. Ten short turns follow, the model
// is asked for each of the two documents, a fold is driven, the model is asked again, and a new session is asked.
import { expect, it } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { ballastProse } from "../../../packages/e2e-tests/src/ballast.ts";
import { MockProvider } from "../../../packages/e2e-tests/src/mock-provider/server.ts";
import { createIsolatedEnv } from "../../../packages/e2e-tests/src/opencode-runner/spawn.ts";
import { finalAssistantText } from "../../../packages/e2e-tests/src/pi-harness.ts";
import { PiRpcClient, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client.ts";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture.ts";
import { createPiIsolatedEnv } from "../../../packages/e2e-tests/src/pi-runner/spawn.ts";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness.ts";
import { noteFixtureRoot } from "../../../packages/e2e-tests/src/rust-runner/fixture-root.ts";
import { buildDirectHostFixture, HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { lock, record, type Shown, shownBy, userFile, writeWorkspace } from "./lib.ts";
import type { Cell } from "./markers.ts";
import { scriptedModel, sized } from "./model.ts";

const harness = process.env.H264_HARNESS === "pi" ? "pi" : "oc";
const foldBefore = process.env.H264_FOLD_BEFORE !== "0";
const cell = `${harness}-off` as Cell;
const name = `${harness}-live-${foldBefore ? "folded" : "unfolded"}`;
const WINDOW = 60_000;
const order = (value: Record<string, unknown>) => `h264:${JSON.stringify(value)}`;

/** One harness behind the same three calls: a typed turn in the open session, a new session, the end. */
interface Seat {
    say(text: string): Promise<{ body: Record<string, unknown> | undefined; answer: string }>;
    fresh(): Promise<void>;
    end(): Promise<void>;
    work: string;
}

async function openCode(): Promise<Seat> {
    const env = createIsolatedEnv();
    writeWorkspace(env.workdir, cell);
    const file = userFile(false);
    const h = await RustTestHarness.createWithHost({ modelContextLimit: WINDOW, eidnaraConfig: file, env }, async (e) =>
        HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: await buildDirectHostFixture(), daemonConfig: file }),
    );
    h.mock.addMatcher(scriptedModel(sized));
    h.mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    let session = await h.createSession(env.workdir);
    const base = join(env.dataDir, "..");
    return {
        work: env.workdir,
        async say(text) {
            const response = await h.sendPrompt(session, text);
            const parts = (response as { data?: { parts?: Array<{ type?: string; text?: string }> } })?.data?.parts ?? [];
            return { body: h.mainRequests().at(-1)?.body, answer: parts.filter((p) => p.type === "text").map((p) => p.text ?? "").join(" ") };
        },
        async fresh() {
            session = await h.createSession(env.workdir);
        },
        async end() {
            await h.dispose().catch(() => undefined);
            if (existsSync(base)) rmSync(base, { recursive: true, force: true });
        },
    };
}

async function pi(): Promise<Seat> {
    const env = createPiIsolatedEnv();
    writeWorkspace(env.workdir, cell);
    const file = userFile(false);
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h264-pih-"))));
    mkdirSync(join(hostRoot, "data"), { recursive: true });
    const stack = await HermeticHostStack.start({ dataDir: join(hostRoot, "data"), fixtureBin: await buildDirectHostFixture(), startTimeoutMs: 120_000, daemonConfig: file });
    await awaitStore(stack, env.workdir);
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    mock.addMatcher(scriptedModel(sized));
    mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    let rpc: PiRpcClient | null = null;
    const open = async () => {
        if (rpc) await rpc.shutdown();
        rpc = new PiRpcClient({ env, mockProviderURL: baseURL, eidnaraConfig: { ...file, host: { connection_file: stack.connectionFile } }, modelContextLimit: WINDOW });
        await rpc.start();
    };
    await open();
    return {
        work: env.workdir,
        async say(text) {
            const client = rpc as PiRpcClient;
            let capturing = false;
            const stop = client.onEvent((event) => {
                if (event.type === "agent_start") capturing = true;
            });
            const ended = client.waitForEvent((event) => capturing && event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
            try {
                requireSuccessfulResponse(await client.sendCommand("prompt", { message: text }, { timeoutMs: 180_000, label: "prompt response" }));
                const end = await ended;
                return { body: mock.requests().at(-1)?.body, answer: finalAssistantText(end) ?? "" };
            } finally {
                stop();
            }
        },
        fresh: open,
        async end() {
            if (rpc) await rpc.shutdown().catch(() => undefined);
            await mock.stop();
            await stack.stop().catch(() => undefined);
            for (const dir of [env.baseDir, hostRoot]) if (existsSync(dir)) rmSync(dir, { recursive: true, force: true });
        },
    };
}

it(`takes two documents away under an open ${harness} session (${name})`, async () => {
    const { textsOf } = await import("./markers.ts");
    const texts = textsOf(cell);
    const seat = harness === "pi" ? await pi() : await openCode();
    const steps: Shown[] = [];
    const say = async (step: string, text: string) => {
        const { body, answer } = await seat.say(text);
        steps.push(shownBy(step, body, answer, texts));
        record(name, "steps.json", steps);
    };
    const bytesOf = () => steps.at(-1)?.bytes ?? 0;
    const fold = async (label: string, most: number) => {
        let turns = 0;
        let folded = false;
        let before = bytesOf();
        while (!folded && turns < most) {
            turns += 1;
            await say(`${label}.fill${turns}`, `${label} filler ${turns}: ${ballastProse(2_500)}`);
            folded = bytesOf() < before;
            before = bytesOf();
            await Bun.sleep(200);
        }
        return { turns, folded };
    };
    const ask = async (label: string) => {
        for (const doc of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/LOCKED.md"])
            await say(`${label}.quote ${doc}`, `Quote ${doc}. ${order({ verb: "quote", file: doc })}`);
    };
    const facts: Record<string, unknown> = { name, harness, foldBefore };
    try {
        await say("s1.first", `A first message. ${order({ verb: "say", text: "Hello." })}`);
        await ask("s1");
        if (foldBefore) facts.foldBefore = await fold("f1", 24);
        await say("s1.before", `The last turn ahead of the change. ${order({ verb: "say", text: "Yes." })}`);
        // The change, with every process going on: one document deleted, one made unreadable.
        rmSync(join(seat.work, "STRUCTURE.md"));
        lock(join(seat.work, "docs/LOCKED.md"));
        for (let i = 1; i <= 10; i++) await say(`c1.small${i}`, `A short turn behind the change, number ${i}. ${order({ verb: "say", text: "Yes." })}`);
        await ask("c1");
        facts.foldBehind = await fold("c2", 24);
        await ask("c2");
        await seat.fresh();
        await say("s2.first", `A new session. ${order({ verb: "say", text: "Hello." })}`);
        await ask("s2");
    } finally {
        record(name, "steps.json", steps);
        record(name, "facts.json", facts);
        await seat.end();
    }
    expect(steps.length).toBeGreaterThan(10);
}, 900_000);

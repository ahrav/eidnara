// Seat h264's walk of one Pi cell. Run from packages/e2e-tests:
//   H264_CELL=pi-off bun test ../../outside/h264/rig/walk-pi.test.ts --timeout 900000
// The same phases as walk-oc.test.ts, with Pi's RPC process behind the mock provider. A second session is a new
// Pi process with no session file; the first session goes on by its file. Pi has no delete of a session.
import { expect, it } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { MockProvider } from "../../../packages/e2e-tests/src/mock-provider/server.ts";
import { finalAssistantText } from "../../../packages/e2e-tests/src/pi-harness.ts";
import { PiRpcClient, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client.ts";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture.ts";
import { createPiIsolatedEnv } from "../../../packages/e2e-tests/src/pi-runner/spawn.ts";
import { noteFixtureRoot } from "../../../packages/e2e-tests/src/rust-runner/fixture-root.ts";
import { buildDirectHostFixture, HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast.ts";
import { appendRequests, DOCS_AFTER, lock, record, type Shown, shownBy, snapshot, userFile, writeWorkspace } from "./lib.ts";
import type { Cell } from "./markers.ts";
import { scriptedModel, sized } from "./model.ts";

const cell = (process.env.H264_CELL ?? "pi-off") as Cell;
const capture = cell.endsWith("-on");
const variant = process.env.H264_VARIANT ?? "";
const name = variant ? `${cell}-${variant}` : cell;
const WINDOW = 60_000;

it(`walks the Pi cell ${name}`, async () => {
    const env = createPiIsolatedEnv();
    const texts = writeWorkspace(env.workdir, cell);
    const by = (road: string) => texts.find((t) => t.road === road)!;
    const file = userFile(capture);
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h264-pih-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir, { recursive: true });
    const stack = await HermeticHostStack.start({ dataDir, fixtureBin: await buildDirectHostFixture(), startTimeoutMs: 120_000, daemonConfig: file });
    await awaitStore(stack, env.workdir);
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    const install = () => {
        mock.addMatcher(scriptedModel(sized));
        mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    };
    install();
    let rpc: PiRpcClient | null = null;
    const open = async (sessionFile?: string) => {
        if (rpc) await rpc.shutdown();
        rpc = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { ...file, host: { connection_file: stack.connectionFile } },
            modelContextLimit: WINDOW,
            ...(sessionFile ? { sessionFile } : {}),
        });
        await rpc.start();
    };
    const steps: Shown[] = [];
    const state = async () => requireSuccessfulResponse(await rpc!.sendCommand<{ sessionId?: string; sessionFile?: string }>("get_state"));
    const say = async (step: string, text: string, note?: string) => {
        const client = rpc!;
        let capturing = false;
        const stop = client.onEvent((event) => {
            if (event.type === "agent_start") capturing = true;
        });
        const ended = client.waitForEvent((event) => capturing && event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
        try {
            requireSuccessfulResponse(await client.sendCommand("prompt", { message: text }, { timeoutMs: 180_000, label: "prompt response" }));
            const end = await ended;
            const main = mock.requests().filter((request) => JSON.stringify(request.body.system ?? "").includes("Eidnara"));
            steps.push(shownBy(step, (main.at(-1) ?? mock.requests().at(-1))?.body, finalAssistantText(end) ?? "", texts, note));
            record(name, "steps.json", steps);
        } catch (error) {
            void ended.catch(() => undefined);
            throw new Error(`${String(error)}\n--- pi stderr ---\n${client.getStderr().slice(-3000)}`);
        } finally {
            stop();
        }
    };
    const flush = (phase: string) => {
        appendRequests(name, phase, mock.requests());
        mock.reset();
        install();
    };
    const order = (value: Record<string, unknown>) => `h264:${JSON.stringify(value)}`;
    const m0Bytes = () => JSON.stringify((mock.requests().at(-1)?.body.messages ?? [])[0] ?? "").length;
    /** A fold shows in the first message: it grows by the summary while the request shrinks. */
    const fold = async (label: string, most: number) => {
        let turns = 0;
        let folded = false;
        let before = Buffer.byteLength(JSON.stringify(mock.requests().at(-1)?.body.messages ?? []));
        while (!folded && turns < most) {
            turns += 1;
            await say(`${label}.fill${turns}`, `${label} filler ${turns}: ${ballastProse(2_500)}`);
            const now = Buffer.byteLength(JSON.stringify(mock.requests().at(-1)?.body.messages ?? []));
            folded = now < before;
            before = now;
            await Bun.sleep(200);
        }
        for (let i = 1; i <= 2; i++) await say(`${label}.after${i}`, `${label} behind the fold ${i}: ${ballastProse(300)}`);
        return { turns, folded, m0Bytes: m0Bytes() };
    };
    const facts: Record<string, unknown> = { cell, variant, capture, base: env.baseDir, hostRoot, work: env.workdir, window: WINDOW };
    const snap = (label: string) => {
        snapshot(name, `${label}/pi`, env.baseDir);
        snapshot(name, `${label}/host`, hostRoot);
    };
    try {
        // S1: the roads.
        await open();
        const typed = by("typed-block");
        await say(
            "s1.typed-block+pasted-path",
            `Keep this block in mind, I paste it whole:\n${typed.body}\nAnd look at ${join(env.workdir, "notes/pasted.md")} some time.\n${order({ verb: "say", text: "Noted." })}`,
        );
        const s1File = (await state()).sessionFile;
        facts.s1File = s1File;
        await say("s1.quote-doc-A", `What does the architecture document say? ${order({ verb: "quote", file: "ARCHITECTURE.md" })}`);
        await say("s1.named-file", `Read the named file and tell me its quoted line. ${order({ verb: "callq", tool: "read", input: { path: "notes/named.md" } })}`);
        await say("s1.transient-tool", `Print the transient file. ${order({ verb: "call", tool: "bash", input: { command: "cat secret/transient.txt" } })}`);
        await say("s1.attached-file", `Here is a file for you: @notes/attached.md ${order({ verb: "say", text: "Seen." })}`);
        await stack.settledSourceCapture();
        await say("s1.close", `That is all for now. ${order({ verb: "say", text: "Good." })}`);
        flush("s1");
        facts.fold1 = await fold("f1", 24);
        flush("f1");
        await stack.restartHost();
        await say("r.after-restart", `The daemon was started again. ${order({ verb: "say", text: "Still here." })}`);
        await open();
        await say("s2.first", `A second session begins. ${order({ verb: "say", text: "Hello again." })}`);
        facts.s2File = (await state()).sessionFile;
        await stack.settledSourceCapture();
        await say("s2.close", `Close the second session. ${order({ verb: "say", text: "Closed." })}`);
        await stack.settledSourceCapture();
        facts.descriptors1 = await stack.liveSourceDescriptors();
        facts.counters1 = await stack.settledSourceCapture();
        flush("r+s2");
        await rpc!.shutdown();
        rpc = null;
        await stack.terminateHost();
        snap("snap1");
        await stack.restartHost();

        // The change: capture off (but in the variant `keep`), GUIDE off the list, STRUCTURE deleted, LOCKED unreadable.
        if (variant !== "keep") (file.source_capture as { enabled: boolean }).enabled = false;
        (file.project_docs as { files: string[] }).files = [...DOCS_AFTER];
        rmSync(join(env.workdir, "STRUCTURE.md"));
        lock(join(env.workdir, "docs/LOCKED.md"));
        await stack.restartHost();
        await open(s1File);
        await say("c1.s1-after-change", `The first session goes on behind the change. ${order({ verb: "say", text: "Going on." })}`);
        // The variant `stale`: forty short turns behind the change, to count how long the stored copy is shown.
        if (variant === "stale")
            for (let i = 1; i <= 40; i++) await say(`c1.small${i}`, `A short turn, number ${i}. ${order({ verb: "say", text: "Yes." })}`);
        for (const doc of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"])
            await say(`c1.s1-quote ${doc}`, `Quote ${doc} once more. ${order({ verb: "quote", file: doc })}`);
        facts.fold2 = await fold("c2", 6);
        for (const doc of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"])
            await say(`c2.s1-quote ${doc}`, `Behind the second fold, quote ${doc}. ${order({ verb: "quote", file: doc })}`);
        flush("c1+c2");
        await open();
        for (const doc of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"])
            await say(`c3.s3-quote ${doc}`, `In this new session, quote ${doc}. ${order({ verb: "quote", file: doc })}`);
        facts.s3File = (await state()).sessionFile;
        for (const road of ["doc-default-A", "doc-default-B", "doc-listed-G", "doc-listed-L", "named-file", "transient-tool", "typed-block"]) {
            await say(`c4.s3-search ${road}`, `Search memory for a word. ${order({ verb: "call", tool: "eidnara_search", input: { query: by(road).k } })}`);
            const results = mock
                .requests()
                .flatMap((request) => (request.body.messages ?? []) as Array<{ content?: unknown }>)
                .flatMap((message) => (Array.isArray(message.content) ? (message.content as Array<{ type?: string; content?: unknown }>) : []))
                .filter((block) => block.type === "tool_result")
                .map((block) => JSON.stringify(block.content));
            const last = results.at(-1) ?? "";
            steps.push({ ...shownBy(`c4.s3-search-result ${road}`, { messages: [{}, { content: last }] }, last, texts), note: `result bytes ${last.length}` });
        }
        await stack.settledSourceCapture();
        await say("c4.s3-close", `Close the third session. ${order({ verb: "say", text: "Closed." })}`);
        await stack.settledSourceCapture();
        facts.descriptors2 = await stack.liveSourceDescriptors();
        facts.counters2 = await stack.settledSourceCapture();
        flush("c3+c4");
        await rpc!.shutdown();
        rpc = null;
        await stack.terminateHost();
        snap("snap2");
        facts.hostLogTail = stack.hostLog().slice(-4_000);
    } finally {
        record(name, "steps.json", steps);
        record(name, "facts.json", facts);
        record(name, "texts.json", texts.map(({ body: _body, ...rest }) => rest));
        if (rpc) await (rpc as PiRpcClient).shutdown().catch(() => undefined);
        await mock.stop();
        await stack.stop().catch((error) => record(name, "stop-error.json", String(error)));
        for (const dir of [env.baseDir, hostRoot]) if (existsSync(dir) && process.env.H264_KEEP !== "1") rmSync(dir, { recursive: true, force: true });
    }
    expect(steps.length).toBeGreaterThan(10);
}, 900_000);

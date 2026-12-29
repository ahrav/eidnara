// Seat h264's walk of one OpenCode cell. Run from packages/e2e-tests:
//   H264_CELL=oc-off bun test ../../outside/h264/rig/walk-oc.test.ts --timeout 900000
// Phases: S1 (the roads), F1 (a fold), R (a daemon restart), S2 (a second session), snapshot 1, the change of
// permissions (capture off, GUIDE off the list, STRUCTURE deleted, LOCKED unreadable), C1..C4, snapshot 2, the delete
// of session S1, snapshot 3.
import { expect, it } from "bun:test";
import { existsSync, rmSync } from "node:fs";
import { join } from "node:path";

import { createIsolatedEnv, MOCK_MODEL_ID } from "../../../packages/e2e-tests/src/opencode-runner/spawn.ts";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness.ts";
import { buildDirectHostFixture, HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { appendRequests, DOCS_AFTER, lock, record, type Shown, shownBy, snapshot, userFile, writeWorkspace } from "./lib.ts";
import type { Cell } from "./markers.ts";
import { scriptedModel, sized } from "./model.ts";

const cell = (process.env.H264_CELL ?? "oc-off") as Cell;
const capture = cell.endsWith("-on");
/** `keep`: capture stays on at the change, so that the list, the delete and the lock change alone. */
const variant = process.env.H264_VARIANT ?? "";
const name = variant ? `${cell}-${variant}` : cell;
const WINDOW = 60_000;

it(`walks the OpenCode cell ${cell}`, async () => {
    const env = createIsolatedEnv();
    const texts = writeWorkspace(env.workdir, cell);
    const by = (road: string) => texts.find((t) => t.road === road)!;
    const file = userFile(capture);
    const h = await RustTestHarness.createWithHost({ modelContextLimit: WINDOW, eidnaraConfig: file, env }, async (e) =>
        HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: await buildDirectHostFixture(), daemonConfig: file }),
    );
    const base = join(env.dataDir, "..");
    const steps: Shown[] = [];
    const install = () => {
        h.mock.addMatcher(scriptedModel(sized));
        h.mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    };
    const flush = (phase: string) => {
        appendRequests(name, phase, h.mock.requests());
        h.mock.reset();
        install();
    };
    const answerOf = (response: unknown): string => {
        const parts = (response as { data?: { parts?: Array<{ type?: string; text?: string }> } })?.data?.parts ?? [];
        return parts.filter((part) => part.type === "text").map((part) => part.text ?? "").join(" ");
    };
    const say = async (session: string, step: string, text: string, note?: string) => {
        const response = await h.sendPrompt(session, text);
        steps.push(shownBy(step, h.mainRequests().at(-1)?.body, answerOf(response), texts, note));
        record(name, "steps.json", steps);
        return response;
    };
    const order = (value: Record<string, unknown>) => `h264:${JSON.stringify(value)}`;
    const hardPasses = () => h.readRustPasses().filter((pass) => pass.decision.toUpperCase() === "HARD").length;
    const fold = async (session: string, label: string, most: number) => {
        const before = hardPasses();
        let turns = 0;
        while (hardPasses() === before && turns < most) {
            turns += 1;
            await say(session, `${label}.fill${turns}`, `${label} filler ${turns}: ${h.ballast(2_500)}`);
            await Bun.sleep(200);
        }
        for (let i = 1; i <= 2; i++) await say(session, `${label}.after${i}`, `${label} behind the fold ${i}: ${h.ballast(300)}`);
        return { turns, folded: hardPasses() > before };
    };
    const facts: Record<string, unknown> = { cell, variant, capture, base, work: env.workdir, window: WINDOW };
    try {
        install();
        // S1: the roads.
        const s1 = await h.createSession(env.workdir);
        facts.s1 = s1;
        const typed = by("typed-block");
        await say(
            s1,
            "s1.typed-block+pasted-path",
            `Keep this block in mind, I paste it whole:\n${typed.body}\nAnd look at ${join(env.workdir, "notes/pasted.md")} some time.\n${order({ verb: "say", text: "Noted." })}`,
        );
        await say(s1, "s1.quote-doc-A", `What does the architecture document say? ${order({ verb: "quote", file: "ARCHITECTURE.md" })}`);
        await say(
            s1,
            "s1.named-file",
            `Read the named file and tell me its quoted line. ${order({ verb: "callq", tool: "read", input: { filePath: join(env.workdir, "notes/named.md") } })}`,
        );
        await say(
            s1,
            "s1.transient-tool",
            `Print the transient file. ${order({ verb: "call", tool: "bash", input: { command: "cat secret/transient.txt", description: "Print the file" } })}`,
        );
        const attached = await (
            h.client as unknown as {
                session: { prompt(o: unknown): Promise<unknown> };
            }
        ).session.prompt({
            path: { id: s1 },
            body: {
                model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID },
                parts: [
                    { type: "text", text: `Here is a file for you. ${order({ verb: "say", text: "Seen." })}` },
                    { type: "file", mime: "text/plain", filename: "attached.md", url: `file://${join(env.workdir, "notes/attached.md")}` },
                ],
            },
        });
        steps.push(shownBy("s1.attached-file", h.mainRequests().at(-1)?.body, answerOf(attached), texts));
        await h.host.settledSourceCapture();
        await say(s1, "s1.close", `That is all for now. ${order({ verb: "say", text: "Good." })}`);
        flush("s1");
        // F1: a fold; R: a restart of the daemon under the open session; S2: a second session.
        facts.fold1 = await fold(s1, "f1", 24);
        flush("f1");
        await h.host.restartHost();
        await say(s1, "r.after-restart", `The daemon was started again. ${order({ verb: "say", text: "Still here." })}`);
        const s2 = await h.createSession(env.workdir);
        facts.s2 = s2;
        await say(s2, "s2.first", `A second session begins. ${order({ verb: "say", text: "Hello again." })}`);
        await h.host.settledSourceCapture();
        await say(s2, "s2.close", `Close the second session. ${order({ verb: "say", text: "Closed." })}`);
        await h.host.settledSourceCapture();
        facts.descriptors1 = await h.host.liveSourceDescriptors();
        facts.counters1 = await h.host.settledSourceCapture();
        flush("r+s2");
        await h.host.terminateHost();
        snapshot(name, "snap1", base);
        await h.host.restartHost();

        // The change: capture off, GUIDE off the list, STRUCTURE deleted, LOCKED unreadable; both processes start anew.
        const source = file.source_capture as { enabled: boolean };
        if (variant !== "keep") source.enabled = false;
        (file.project_docs as { files: string[] }).files = [...DOCS_AFTER];
        rmSync(join(env.workdir, "STRUCTURE.md"));
        lock(join(env.workdir, "docs/LOCKED.md"));
        await h.host.restartHost();
        await h.restart({ eidnaraConfig: file, modelContextLimit: WINDOW });
        install();
        await say(s1, "c1.s1-after-change", `The first session goes on behind the change. ${order({ verb: "say", text: "Going on." })}`);
        for (const name of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"])
            await say(s1, `c1.s1-quote ${name}`, `Quote ${name} once more. ${order({ verb: "quote", file: name })}`);
        facts.fold2 = await fold(s1, "c2", Number(process.env.H264_C2_FILLS ?? 6));
        // Where no fold came: wait, and try again, to tell a rest of some seconds from a session that folds no more.
        if (!(facts.fold2 as { folded: boolean }).folded && process.env.H264_C2_WAIT_MS) {
            await Bun.sleep(Number(process.env.H264_C2_WAIT_MS));
            facts.fold2late = await fold(s1, "c2late", 8);
        }
        for (const name of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"])
            await say(s1, `c2.s1-quote ${name}`, `Behind the second fold, quote ${name}. ${order({ verb: "quote", file: name })}`);
        flush("c1+c2");
        const s3 = await h.createSession(env.workdir);
        facts.s3 = s3;
        for (const name of ["ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md", "docs/LOCKED.md"])
            await say(s3, `c3.s3-quote ${name}`, `In this new session, quote ${name}. ${order({ verb: "quote", file: name })}`);
        for (const road of ["doc-default-A", "doc-default-B", "doc-listed-G", "doc-listed-L", "named-file", "transient-tool", "typed-block"]) {
            await say(
                s3,
                `c4.s3-search ${road}`,
                `Search memory for a word. ${order({ verb: "call", tool: "eidnara_search", input: { query: by(road).k } })}`,
            );
            const results = h.mock
                .requests()
                .flatMap((request) => (request.body.messages ?? []) as Array<{ content?: unknown }>)
                .flatMap((message) => (Array.isArray(message.content) ? (message.content as Array<{ type?: string; content?: unknown }>) : []))
                .filter((block) => block.type === "tool_result")
                .map((block) => JSON.stringify(block.content));
            const last = results.at(-1) ?? "";
            steps.push({ ...shownBy(`c4.s3-search-result ${road}`, { messages: [{}, { content: last }] }, last, texts), note: `result bytes ${last.length}` });
        }
        await h.host.settledSourceCapture();
        await say(s3, "c4.s3-close", `Close the third session. ${order({ verb: "say", text: "Closed." })}`);
        await h.host.settledSourceCapture();
        facts.descriptors2 = await h.host.liveSourceDescriptors();
        facts.counters2 = await h.host.settledSourceCapture();
        flush("c3+c4");
        record(name, "steps.json", steps);
        await h.host.terminateHost();
        snapshot(name, "snap2", base);
        await h.host.restartHost();

        // The delete of a source: session S1 is deleted in OpenCode.
        const deleted = await (h.client as unknown as { session: { delete(o: unknown): Promise<unknown> } }).session.delete({ path: { id: s1 } });
        facts.deleted = JSON.stringify(deleted).slice(0, 200);
        await Bun.sleep(5_000);
        await say(s3, "d.s3-after-delete", `The first session is deleted. ${order({ verb: "say", text: "I see." })}`);
        await Bun.sleep(3_000);
        await h.host.settledSourceCapture();
        facts.descriptors3 = await h.host.liveSourceDescriptors();
        flush("d");
        await h.host.terminateHost();
        snapshot(name, "snap3", base);
        facts.hostLogTail = h.host.hostLog().slice(-4_000);
        facts.passes = h.readRustPasses().map((pass) => pass.decision);
    } finally {
        record(name, "steps.json", steps);
        record(name, "facts.json", facts);
        record(name, "texts.json", texts.map(({ body: _body, ...rest }) => rest));
        await h.dispose().catch((error) => record(name, "dispose-error.json", String(error)));
        if (existsSync(base) && process.env.H264_KEEP !== "1") rmSync(base, { recursive: true, force: true });
    }
    expect(steps.length).toBeGreaterThan(10);
}, 900_000);

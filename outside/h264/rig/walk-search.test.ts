// Seat h264's walk of the search projection. Run from packages/e2e-tests:
//   H264_PAYLOAD=<built payload dir> bun test ../../outside/h264/rig/walk-search.test.ts --timeout 1500000
// One OpenCode cell over the fixture with the production query route (the payload's embedding lane), source capture
// on and four listed documents. Snapshot 1 once the projection is at the kernel's tip; then capture is turned off,
// GUIDE leaves the list, STRUCTURE is deleted, LOCKED gets mode 000, both processes start anew, a second session
// runs, snapshot 2; then `search.lifecycle.rebuild`, and snapshot 3 once the rebuilt projection is at the tip.
import { expect, it } from "bun:test";
import { existsSync, rmSync } from "node:fs";
import { join } from "node:path";

import { createIsolatedEnv } from "../../../packages/e2e-tests/src/opencode-runner/spawn.ts";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness.ts";
import { buildDirectHostFixture, HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture.ts";
import { searchLifecycleStatus, waitForSearchAdmitted, waitForSearchCaughtUp } from "../../../packages/e2e-tests/src/rust-runner/payload-host.ts";
import { appendRequests, DOCS_AFTER, lock, record, type Shown, shownBy, snapshot, userFile, writeWorkspace } from "./lib.ts";
import { scriptedModel, sized } from "./model.ts";

const cell = "oc-on";
/** `keep`: capture stays on at the change, so that the list, the delete and the lock change alone. */
const variant = process.env.H264_VARIANT ?? "";
const name = variant ? `oc-on-search-${variant}` : "oc-on-search";
const PAYLOAD = process.env.H264_PAYLOAD ?? "/data/tsw/checkout/packages/host-linux-x64-gnu";
const WAIT = 600_000;

it("walks the search projection over captured documents", async () => {
    const env = createIsolatedEnv();
    const texts = writeWorkspace(env.workdir, cell);
    const by = (road: string) => texts.find((t) => t.road === road)!;
    const file = userFile(true);
    const h = await RustTestHarness.createWithHost({ modelContextLimit: 1_000_000, eidnaraConfig: file, env }, async (e) =>
        HermeticHostStack.start({
            dataDir: e.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            daemonConfig: file,
            startTimeoutMs: 180_000,
            productionSearchManifest: join(PAYLOAD, "payload-manifest.json"),
        }),
    );
    const base = join(env.dataDir, "..");
    const steps: Shown[] = [];
    const facts: Record<string, unknown> = { name, base, work: env.workdir };
    const install = () => {
        h.mock.addMatcher(scriptedModel(sized));
        h.mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    };
    const answerOf = (response: unknown): string => {
        const parts = (response as { data?: { parts?: Array<{ type?: string; text?: string }> } })?.data?.parts ?? [];
        return parts.filter((part) => part.type === "text").map((part) => part.text ?? "").join(" ");
    };
    const say = async (session: string, step: string, text: string) => {
        const response = await h.sendPrompt(session, text);
        steps.push(shownBy(step, h.mainRequests().at(-1)?.body, answerOf(response), texts));
        record(name, "steps.json", steps);
    };
    const order = (value: Record<string, unknown>) => `h264:${JSON.stringify(value)}`;
    const lastResult = (): string =>
        h.mock
            .requests()
            .flatMap((request) => (request.body.messages ?? []) as Array<{ content?: unknown }>)
            .flatMap((message) => (Array.isArray(message.content) ? (message.content as Array<{ type?: string; content?: unknown }>) : []))
            .filter((block) => block.type === "tool_result")
            .map((block) => JSON.stringify(block.content))
            .at(-1) ?? "";
    const searches = async (session: string, label: string) => {
        for (const road of ["doc-default-A", "doc-default-B", "doc-listed-G", "doc-listed-L", "named-file", "typed-block"]) {
            await say(session, `${label}.search ${road}`, `Search for a word. ${order({ verb: "call", tool: "eidnara_search", input: { query: by(road).k } })}`);
            const last = lastResult();
            steps.push({ ...shownBy(`${label}.search-result ${road}`, { messages: [{}, { content: last }] }, last.slice(0, 600), texts), note: `result bytes ${last.length}` });
        }
        record(name, "steps.json", steps);
    };
    const caughtUp = async (session: string, label: string) => {
        await h.host.settledSourceCapture();
        const status = await waitForSearchCaughtUp(h.host, env.workdir, session, WAIT);
        facts[label] = status;
        record(name, "facts.json", facts);
        return status;
    };
    try {
        install();
        const s1 = await h.createSession(env.workdir);
        await say(s1, "s1.typed-block", `Keep this block in mind, I paste it whole:\n${by("typed-block").body}\n${order({ verb: "say", text: "Noted." })}`);
        await say(s1, "s1.quote-doc-A", `What does the architecture document say? ${order({ verb: "quote", file: "ARCHITECTURE.md" })}`);
        await say(s1, "s1.named-file", `Read the named file. ${order({ verb: "callq", tool: "read", input: { filePath: join(env.workdir, "notes/named.md") } })}`);
        await say(s1, "s1.transient-tool", `Print the transient file. ${order({ verb: "call", tool: "bash", input: { command: "cat secret/transient.txt", description: "Print the file" } })}`);
        await h.host.settledSourceCapture();
        await say(s1, "s1.close", `That is all. ${order({ verb: "say", text: "Good." })}`);
        await waitForSearchAdmitted(h.host, env.workdir, s1, WAIT);
        await caughtUp(s1, "status1");
        await searches(s1, "p1");
        await caughtUp(s1, "status1b");
        facts.descriptors1 = (await h.host.liveSourceDescriptors()).filter((d) => d.class === "repository_documents").map((d) => d.identity.relative_path);
        appendRequests(name, "p1", h.mock.requests());
        await h.host.terminateHost();
        snapshot(name, "snap1", base);
        await h.host.restartHost();

        if (variant !== "keep") (file.source_capture as { enabled: boolean }).enabled = false;
        (file.project_docs as { files: string[] }).files = [...DOCS_AFTER];
        rmSync(join(env.workdir, "STRUCTURE.md"));
        lock(join(env.workdir, "docs/LOCKED.md"));
        await h.host.restartHost();
        await h.restart({ eidnaraConfig: file, modelContextLimit: 1_000_000 });
        h.mock.reset();
        install();
        const s2 = await h.createSession(env.workdir);
        await say(s2, "s2.first", `A second session behind the change. ${order({ verb: "say", text: "Hello." })}`);
        await waitForSearchAdmitted(h.host, env.workdir, s2, WAIT);
        await caughtUp(s2, "status2");
        await searches(s2, "p2");
        await caughtUp(s2, "status2b");
        facts.descriptors2 = (await h.host.liveSourceDescriptors()).filter((d) => d.class === "repository_documents").map((d) => d.identity.relative_path);
        appendRequests(name, "p2", h.mock.requests());
        await h.host.terminateHost();
        snapshot(name, "snap2", base);
        await h.host.restartHost();
        await awaitStore(h.host, env.workdir);

        await waitForSearchAdmitted(h.host, env.workdir, s2, WAIT);
        const before = (await caughtUp(s2, "status3-before")).progress.rebuilds;
        facts.rebuild = await h.host.contextRequest(
            { project_root: env.workdir, harness: "opencode", session: "h264-operator" },
            { method: "search.lifecycle.rebuild", session_id: "h264-operator", project_root: env.workdir },
            60_000,
        );
        const deadline = Date.now() + WAIT;
        let status: unknown;
        for (;;) {
            status = await searchLifecycleStatus(h.host.connectionFile, env.workdir, s2);
            const progress = (status as { progress?: { rebuilds?: { completed?: number }; lag_commits?: number | null }; record?: { state?: string } }) ?? {};
            if ((progress.progress?.rebuilds?.completed ?? 0) > before.completed && progress.record?.state === "current" && progress.progress?.lag_commits === 0) break;
            if (Date.now() > deadline) throw new Error(`the rebuild did not complete: ${JSON.stringify(status)}`);
            await Bun.sleep(500);
        }
        facts.status3 = status;
        await searches(s2, "p3");
        appendRequests(name, "p3", h.mock.requests());
        await h.host.terminateHost();
        snapshot(name, "snap3", base);
        facts.hostLogTail = h.host.hostLog().slice(-3_000);
    } finally {
        record(name, "steps.json", steps);
        record(name, "facts.json", facts);
        record(name, "texts.json", texts.map(({ body: _body, ...rest }) => rest));
        await h.dispose().catch((error) => record(name, "dispose-error.json", String(error)));
        if (existsSync(base) && process.env.H264_KEEP !== "1") rmSync(base, { recursive: true, force: true });
    }
    expect(steps.length).toBeGreaterThan(5);
}, 1_500_000);

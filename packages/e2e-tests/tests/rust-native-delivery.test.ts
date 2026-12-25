import { describe, expect, it } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { memoryId, occurrences, textOf } from "../src/pi-runner/rust-fixture";
import { parseRustPassLine, RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

const M0 = "<session-history></session-history>";
const PROJECT_MEMORY = "<project-memory>";
const MEMORY = { category: "PROJECT_RULES", text: "Serve every OpenCode message after m0 and m1." };

describe.skipIf(!prereqs.ok)("opencode knowledge delivery under native authority", () => {
    it("serves stored project memory once per request over three turns", async () => {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, openCodeConfigExtra: { compaction: { auto: true } } },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    daemonConfig: { memory: { auto_capture: false } },
                }),
        );
        try {
            const created = await runScriptedToolCall(h, await h.createSession(), {
                tool: "eidnara_memory",
                input: { action: "create", content: MEMORY.text, category: MEMORY.category },
                prompt: "Record this workspace convention as project memory.",
            });
            const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created.resultText)?.[1];
            if (!anchor) throw new Error(`memory create returned no object: ${created.resultText}`);
            const id = memoryId("opencode-delivery");
            const admitted = await h.host.memorySeed(anchor, id, MEMORY.category, MEMORY.text);
            expect([admitted.effectiveMaturity, admitted.visibility]).toEqual([
                "verified",
                "automatic",
            ]);
            const line = `${id}: ${MEMORY.text}`;

            h.resetMock();
            h.mock.setDefault({
                text: "ok",
                usage: { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 },
            });
            const sessionId = await h.createSession();
            for (const turn of [1, 2, 3]) {
                await h.sendPrompt(sessionId, `turn ${turn}`);
                const requests = h.mainRequests();
                expect(requests).toHaveLength(turn);
                const body = requests.at(-1)?.body ?? {};
                const messages = (body.messages ?? []) as unknown[];
                const first = textOf(messages[0]);
                expect(first).toContain("<session-history></session-history>");
                expect(occurrences(first, PROJECT_MEMORY)).toBe(1);
                expect(occurrences(JSON.stringify(messages), PROJECT_MEMORY)).toBe(1);
                expect(first).toContain(`\n${line}\n`);
                expect(occurrences(JSON.stringify(body), line)).toBe(1);
                expect(textOf(messages.at(-1))).toContain(`turn ${turn}`);
                for (let earlier = 1; earlier <= turn; earlier += 1)
                    expect(occurrences(JSON.stringify(messages), `turn ${earlier}`)).toBe(1);
            }
            const others = h.mock
                .requests()
                .filter((request) => !h.mainRequests().includes(request));
            for (const request of others)
                expect(JSON.stringify(request.body)).not.toContain(PROJECT_MEMORY);
            // OpenCode titles the new session once; every other provider request is a turn.
            expect(others.length).toBeLessThanOrEqual(1);
            expect(await h.host.historySummarizerLive()).toBe(false);
            expect((await h.host.backendCounters()).started).toBe(0);
        } finally {
            await h.dispose();
        }
    }, 600_000);

    it("keeps a small addition over the limit out of OpenCode's own summary, and holds it back between a refused request and the compaction that follows", async () => {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 80_000, openCodeConfigExtra: { compaction: { auto: true } } },
            async (env) => {
                // The addition makes the request longer than the one OpenCode has, also where the
                // daemon leaves out an older summary of OpenCode's, the third or a later message.
                writeFileSync(
                    join(env.workdir, "ARCHITECTURE.md"),
                    "The parser reads one line at a time.\n".repeat(200),
                );
                return HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    daemonConfig: { memory: { auto_capture: false } },
                });
            },
        );
        try {
            h.mock.setDefault({
                text: "ok",
                usage: { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 },
            });
            /** Whether each provider request so far held the block. */
            const blocks = () =>
                h.mock.requests().map((request) => JSON.stringify(request.body).includes(M0));
            /** The admission of each pass and, among them, where a hold begins and ends. */
            const log = () => {
                const lines = h.diagnosticLog().split("\n");
                return lines.flatMap((line) => {
                    if (line.includes("over the limit are held back")) return "held";
                    if (line.includes("over the limit are allowed again")) return "allowed";
                    return parseRustPassLine(line)?.admission ?? [];
                });
            };
            const logs = (...last: string[]) =>
                h.waitFor(() => Bun.deepEquals(log().slice(-last.length), last), {
                    label: `log ends in ${last.join(", ")}`,
                });
            const sessionId = await h.createSession();
            // 300,000 bytes in five messages: the limit is reached by about 200,000.
            const fill = async () => {
                for (let turn = 0; turn < 5; turn += 1)
                    await h.sendPrompt(sessionId, "word ".repeat(12_000));
            };

            await fill();
            await logs("small_growth");
            expect(blocks().at(-1)).toBe(true);
            // Nothing is held here, so the compacting hook alone tells the summary's array apart.
            const summarized = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, {
                method: "POST",
                headers: { "content-type": "application/json" },
                body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
            });
            expect(summarized.status).toBe(200);
            await logs("small_growth", "declined");
            expect(blocks().at(-1)).toBe(false);

            await fill();
            await logs("small_growth");
            const sent = blocks().length;
            h.mock.enqueue({
                error: {
                    status: 400,
                    type: "invalid_request_error",
                    message: "prompt is too long: 80100 tokens > 80000 maximum",
                },
            });
            const summary = "OC-COMPACTION-SUMMARY-3c1e";
            h.mock.enqueue({
                text: summary,
                usage: { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 },
            });
            await h.sendPrompt(sessionId, "a short question");
            // The refused request, OpenCode's summary, and the request again behind its compaction.
            expect(blocks().slice(sent)).toEqual([true, false, true]);
            // As in the Pi twin of this file, the request behind the compaction holds the summary once.
            const behind = JSON.stringify(h.mock.requests().at(-1)?.body.messages);
            expect(occurrences(behind, summary)).toBe(1);
            await logs("small_growth", "held", "declined", "allowed", "fits");
        } finally {
            await h.dispose();
        }
    }, 600_000);
});

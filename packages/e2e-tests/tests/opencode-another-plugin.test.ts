/**
 * Another plugin of OpenCode's can put its instructions ahead of the first prompt, in the messages that OpenCode hands
 * to each plugin ahead of a request. "Superpowers" does. Over OpenCode, both plugins and the daemon, in both orders of
 * the plugin list: the model gets these instructions once in each request, with the bytes and at the place of a request
 * without Eidnara, also once a summary stands for the first prompt, and neither Eidnara's summarizer nor its memory
 * takes them for words of the user's. Another can check what it is handed: with one behind Eidnara that takes out each
 * message without an id or a creation time, the summary reaches the model all the same.
 */
import { beforeAll, describe, expect, it } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pluginEntryPath } from "../src/opencode-runner/spawn";
import {
    type RustPassLine,
    RustTestHarness,
    type RustTestHarnessOptions,
} from "../src/rust-harness";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

const MARKER = "<INSTRUCTIONS-OF-ANOTHER-PLUGIN>";
const FIRST_PROMPT = "The release notes are written on Fridays.";

/** The hook of the plugin "Superpowers", with a text of the test's: ahead of the first part of the first prompt, once. */
const OTHER_PLUGIN = `
const TEXT = ${JSON.stringify(`${MARKER} Look for a skill ahead of each task.`)};
export const OtherPlugin = async () => ({
    "experimental.chat.messages.transform": async (_input, output) => {
        const firstUser = output.messages.find((m) => m.info.role === "user");
        if (!firstUser || !firstUser.parts.length) return;
        if (firstUser.parts.some((p) => p.type === "text" && p.text.startsWith(${JSON.stringify(MARKER)}))) return;
        const ref = firstUser.parts[0];
        firstUser.parts.unshift({ ...ref, type: "text", text: TEXT });
    },
});
`;

/**
 * A plugin that takes out each message without an id or a creation time, and writes to `record` what it took out in
 * each call, and whether it was handed a summary.
 */
const checkingPlugin = (record: string) => `
import { appendFileSync } from "node:fs";
const isWhole = ({ info }) => typeof info.id === "string" && typeof info.time?.created === "number";
export const CheckingPlugin = async () => ({
    "experimental.chat.messages.transform": async (_input, output) => {
        const taken = output.messages
            .filter((message) => !isWhole(message))
            .map(({ info, parts }) => ({ info, text: parts.map((part) => part.text ?? "").join("") }));
        const wasHandedSummary = JSON.stringify(output.messages).includes("Fixture-authored");
        appendFileSync(${JSON.stringify(record)}, JSON.stringify({ taken, wasHandedSummary }) + "\\n");
        output.messages.splice(0, Infinity, ...output.messages.filter(isWhole));
    },
});
`;

/**
 * A plugin that, listed behind Eidnara, keeps the daemon's messages, and listed ahead of it puts them back into the next
 * array with a text of its own in the first, and writes how many it put back in each call to `record`.
 */
const returningPlugin = (place: "ahead" | "behind", record: string) => `
import { appendFileSync } from "node:fs";
export const ReturningPlugin = async () => ({
    "experimental.chat.messages.transform": async (_input, { messages }) => {
        if (${JSON.stringify(place)} === "behind") {
            globalThis.keptOfEidnara = structuredClone(messages.filter(({ info }) => info.id?.startsWith("eidnara_")));
            return;
        }
        const [first, ...others] = globalThis.keptOfEidnara ?? [];
        if (first) messages.unshift({ ...first, parts: [...first.parts, { type: "text", text: "a reminder" }] });
        messages.push(...others);
        appendFileSync(${JSON.stringify(record)}, \`\${first ? 1 + others.length : 0}\\n\`);
    },
});
`;

/** A block with the other plugin's text: the message, the place in it, and its bytes. */
interface Found {
    message: number;
    block: number;
    bytes: string;
}

/** The blocks of a request to the provider that hold the other plugin's text, without the marks for its cache. */
function foundIn(messages: readonly { content?: unknown }[]): Found[] {
    return messages.flatMap(({ content }, message) =>
        (Array.isArray(content) ? content : [content]).flatMap((value, block) => {
            const bytes = JSON.stringify(value, (key, inner) =>
                key === "cache_control" ? undefined : inner,
            );
            return bytes?.includes(MARKER) ? [{ message, block, bytes }] : [];
        }),
    );
}

interface Sent {
    turn: number;
    /** A summary stands at the head of the request. */
    isFolded: boolean;
    /** The blocks with the other plugin's text in each request of the turn. */
    found: Found[][];
    /** How many bytes of the messages are those of the request before, from the first one on. */
    shared: number;
    bytes: number;
}

/** OpenCode with `plugins` alone, and a daemon that takes in what they offer to the memory. */
const start = (
    plugins: readonly string[],
    options: RustTestHarnessOptions = {},
    daemonEnv: Record<string, string> = {},
) =>
    RustTestHarness.createWithHost(
        { ...options, openCodeConfigExtra: { plugin: plugins } },
        async ({ dataDir }) =>
            HermeticHostStack.start({
                dataDir,
                fixtureBin: await buildDirectHostFixture(),
                daemonEnv,
                daemonConfig: {
                    history_summarizer: { module_model: "fixture/deterministic" },
                    memory: { auto_capture: true },
                },
            }),
    );

/** OpenCode with `plugins` alone, whose sessions Eidnara folds behind a few prompts. */
async function startFolding(plugins: readonly string[], daemonEnv: Record<string, string> = {}) {
    const h = await start(
        plugins,
        {
            modelContextLimit: 40_000,
            eidnaraConfig: {
                history_summarizer: { model: "fixture/deterministic" },
                execute_threshold_percentage: 40,
                memory: { auto_capture: true, auto_search: { enabled: false } },
            },
        },
        daemonEnv,
    );
    h.mock.addMatcher(({ system, tools, messages }) => {
        if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
        const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
        return {
            text: "ok",
            usage: { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 },
        };
    });
    return h;
}

describe.skipIf(!prereqs.ok)(
    "OpenCode with another plugin that writes into the first prompt",
    () => {
        /** What OpenCode sends of the other plugin's text where Eidnara is not in the list. */
        let alone: Found[] = [];

        beforeAll(async () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara-another-plugin-alone-"));
            const other = join(root, "other-plugin.js");
            writeFileSync(other, OTHER_PLUGIN);
            const h = await start([`file://${other}`]);
            try {
                await h.sendPrompt(await h.createSession(), FIRST_PROMPT);
                const requests = h.requests().map(({ body }) => body);
                expect(JSON.stringify(requests)).not.toContain("## Eidnara");
                alone =
                    requests
                        // OpenCode's request for a title has words of its own ahead of the prompt, and no tools.
                        .filter(({ tools }) => Array.isArray(tools) && tools.length > 0)
                        .map(({ messages }) => foundIn(messages as { content?: unknown }[]))
                        .find((found) => found.length > 0) ?? [];
                console.log(`[another plugin] without Eidnara | ${JSON.stringify(alone)}`);
            } finally {
                await h.dispose();
                rmSync(root, { recursive: true, force: true });
            }
        }, 300_000);

        for (const order of ["ahead of Eidnara", "behind Eidnara"] as const)
            it(`has that plugin's text in each request, listed ${order}`, async () => {
                const root = mkdtempSync(join(tmpdir(), "eidnara-another-plugin-"));
                const other = join(root, "other-plugin.js");
                const dump = join(root, "summarizer-calls.jsonl");
                writeFileSync(other, OTHER_PLUGIN);
                const list = [`file://${other}`, `file://${pluginEntryPath()}`];
                const h = await startFolding(order === "ahead of Eidnara" ? list : list.reverse(), {
                    EIDNARA_FIXTURE_SUMMARIZER_DUMP: dump,
                });
                try {
                    await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
                    const sessionId = await h.createSession();
                    const sent: Sent[] = [];
                    let before = "";
                    /** The offers to the memory, looked at behind each turn, since a source that was read lets go of its text. */
                    const offered = new Set<string>();
                    for (
                        let turn = 1;
                        turn <= 40 && sent.filter((row) => row.isFolded).length < 3;
                        turn += 1
                    ) {
                        const said = turn === 1 ? FIRST_PROMPT : `turn ${turn}:`;
                        const cursor = h.mainRequests().length;
                        await h.sendPrompt(sessionId, `${said} ${h.ballast(1_500)}`);
                        for (const { text } of captureJobs(h.env.dataDir)) offered.add(text);
                        const requests = h
                            .mainRequests()
                            .slice(cursor)
                            .map(({ body }) => body.messages as { content?: unknown }[]);
                        if (requests.length === 0) throw new Error(`turn ${turn} sent no request`);
                        const messages = (requests.at(-1) ?? []).map((message) =>
                            JSON.stringify(message),
                        );
                        const whole = messages.join("\n");
                        let shared = 0;
                        while (shared < before.length && before[shared] === whole[shared])
                            shared += 1;
                        before = whole;
                        sent.push({
                            turn,
                            isFolded: messages[0]?.includes("Fixture-authored") === true,
                            found: requests.map(foundIn),
                            shared,
                            bytes: whole.length,
                        });
                    }
                    // The control: a prompt that was typed is offered to the memory, by whichever turn it comes.
                    await h.waitFor(
                        () => {
                            for (const { text } of captureJobs(h.env.dataDir)) offered.add(text);
                            return [...offered].some((text) => text.includes(FIRST_PROMPT)) || null;
                        },
                        { timeoutMs: 30_000, label: "the first prompt's offer to the memory" },
                    );
                    const prompts = existsSync(dump)
                        ? readFileSync(dump, "utf8").split("\n").filter(Boolean)
                        : [];
                    const asked = prompts.filter((prompt) => prompt.includes(MARKER)).length;
                    const captured = [...offered].filter((text) => text.includes(MARKER)).length;
                    for (const { turn, isFolded, found, shared, bytes } of sent)
                        console.log(
                            `[another plugin] ${order} | turn ${turn} | ${isFolded ? "folded" : "whole"} | ${found.length} requests, its text at ${found.map((rows) => rows.map((row) => `${row.message}/${row.block}`).join(" ")).join(", ")} | ${shared} of ${bytes} bytes as before`,
                        );
                    console.log(
                        `[another plugin] ${order} | summarizer: its text in ${asked} of ${prompts.length} calls | memory: in ${captured} of ${offered.size} offers`,
                    );
                    for (const { raw } of await h.waitForRustPasses(sent.length))
                        console.log(`[another plugin] ${order} | ${raw}`);

                    expect(sent.filter(({ isFolded }) => isFolded)).toHaveLength(3);
                    expect(alone).toHaveLength(1);
                    expect(sent.map(({ turn, found }) => ({ turn, found }))).toEqual(
                        sent.map(({ turn, found }) => ({ turn, found: found.map(() => alone) })),
                    );
                    // The user's own words of the first prompt stand under the summary, and do not come along.
                    expect(before).not.toContain(FIRST_PROMPT);
                    expect({ asked, captured }).toEqual({ asked: 0, captured: 0 });
                    expect(prompts.some((prompt) => prompt.includes(FIRST_PROMPT))).toBe(true);
                } finally {
                    await h.dispose();
                    rmSync(root, { recursive: true, force: true });
                }
            }, 300_000);

        it("has one summary in each request with a plugin that puts the daemon's messages back", async () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara-another-plugin-returns-"));
            const record = join(root, "returned.txt");
            const [ahead, behind] = (["ahead", "behind"] as const).map((place) => {
                const file = join(root, `${place}.js`);
                writeFileSync(file, returningPlugin(place, record));
                return `file://${file}`;
            }) as [string, string];
            const h = await startFolding([ahead, `file://${pluginEntryPath()}`, behind]);
            try {
                await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
                const sessionId = await h.createSession();
                let passes: RustPassLine[] = [];
                // One more request behind the first that the daemon folded, so that a summary is put back as well.
                while (passes.slice(0, -1).every(({ reason }) => reason !== "coverage_fold")) {
                    if (passes.length >= 40) throw new Error("no fold in 40 turns");
                    await h.sendPrompt(sessionId, `turn ${passes.length}: ${h.ballast(1_500)}`);
                    passes = await h.waitForRustPasses(passes.length + 1);
                }
                const returned = readFileSync(record, "utf8")
                    .split("\n")
                    .filter(Boolean)
                    .map(Number);
                const sent = h.mainRequests().map(({ body }) => JSON.stringify(body.messages));
                const shown = sent.map((text) => text.split("<session-history>").length - 1);
                console.log(`[returning plugin] put back ${returned} | summaries ${shown}`);

                expect(passes.every(({ applied }) => applied)).toBe(true);
                // The daemon was shown OpenCode's own messages alone, and wrote each of its own once.
                expect(shown).toEqual(sent.map(() => 1));
                expect(sent.at(-1)).toContain("Fixture-authored");
                expect(sent.join()).not.toContain("a reminder");
                expect(returned.slice(1).every((count) => count >= 2)).toBe(true);
            } finally {
                await h.dispose();
                rmSync(root, { recursive: true, force: true });
            }
        }, 300_000);

        it("keeps the summary with a plugin behind Eidnara that takes out each message without an id or a creation time", async () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara-another-plugin-checks-"));
            const other = join(root, "other-plugin.js");
            const record = join(root, "taken.jsonl");
            writeFileSync(other, checkingPlugin(record));
            const h = await startFolding([`file://${pluginEntryPath()}`, `file://${other}`]);
            try {
                await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
                const sessionId = await h.createSession();
                /** The requests from the first one on that the daemon folded, by its own word in the line of the pass. */
                const folded: { role?: string; content?: unknown }[][] = [];
                let turn = 0;
                while (folded.length < 3 && turn < 40) {
                    turn += 1;
                    const said = turn === 1 ? FIRST_PROMPT : `turn ${turn}:`;
                    const cursor = h.mainRequests().length;
                    await h.sendPrompt(sessionId, `${said} ${h.ballast(1_500)}`);
                    const requests = h.mainRequests().slice(cursor);
                    if (requests.length === 0) throw new Error(`turn ${turn} sent no request`);
                    const passes = await h.waitForRustPasses(turn);
                    if (passes.some(({ reason }) => reason === "coverage_fold"))
                        for (const { body } of requests)
                            folded.push(body.messages as (typeof folded)[number]);
                }
                const calls = readFileSync(record, "utf8")
                    .split("\n")
                    .filter(Boolean)
                    .map(
                        (row) => JSON.parse(row) as { taken: unknown[]; wasHandedSummary: boolean },
                    );
                const taken = calls.flatMap((call) => call.taken);
                const sent = folded.map((messages) => ({
                    opensWith: messages[0]?.role,
                    hasSummary: JSON.stringify(messages).includes("Fixture-authored"),
                }));
                for (const { raw } of await h.waitForRustPasses(turn))
                    console.log(`[checking plugin] ${raw}`);
                for (const row of sent)
                    console.log(`[checking plugin] sent ${JSON.stringify(row)}`);
                for (const message of taken)
                    console.log(`[checking plugin] took out ${JSON.stringify(message)}`);

                expect(sent.length).toBeGreaterThanOrEqual(3);
                expect({ sent, taken: taken.length }).toEqual({
                    sent: sent.map(() => ({ opensWith: "user", hasSummary: true })),
                    taken: 0,
                });
                // The control: the plugin stood behind Eidnara, so it was handed the summary of each of these requests.
                const handed = calls.filter((call) => call.wasHandedSummary);
                expect(handed.length).toBeGreaterThanOrEqual(sent.length);
            } finally {
                await h.dispose();
                rmSync(root, { recursive: true, force: true });
            }
        }, 300_000);
    },
);

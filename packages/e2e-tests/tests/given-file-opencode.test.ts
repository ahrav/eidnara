/**
 * What a person gives with a message to the real OpenCode, while `retention.transient_tools` names `read` and `bash`: a
 * resource of an MCP server that she names with `@`, a file of her editor behind a slash command, what a shell line in a
 * command's text prints, in a subagent too, and a picture. Each holds a made-up line, or the model's answer to it does.
 * Behind a fold no file below Eidnara's data directory and no request of the summarizer holds that line or a digest of what
 * was given, and what was typed stands there. With an empty list they do hold it, which shows that the search sees it.
 */

import { afterEach, describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { filesWith } from "../src/files-with";
import { openCodeChildEnv } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const PLANTED = "amber lantern folds seven quiet maps";
const TYPED = "Always indent the ledger with tabs.";
const ANSWER = "The mock has answered.";
const USAGE = { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 };

/** Gives each message that the summarizer is shown back as a row of its own. */
const SUMMARIZER = `#!${process.execPath}
const { prompt } = JSON.parse(await Bun.stdin.text());
const body = prompt.split("<new_messages>")[1]?.split("</new_messages>")[0] ?? "";
let [rows, next] = ["", 0];
for (const [, start, end, text] of body.matchAll(/^\\[(\\d+)(?:-(\\d+))?\\] (.*)$/gm)) {
    next = Number(end ?? start) + 1;
    const told = text.replace(/[<>&"]/g, " ");
    rows += '<history_segment start="' + start + '" end="' + (end ?? start) + '" title="said" episode_type="feature" importance="50"><p1>' + told + "</p1><p2>" + told + "</p2><p3>" + told + "</p3><p4 /></history_segment>";
}
process.stdout.write("<output><history_segments>" + rows + "</history_segments><meta><unprocessed_from>" + next + "</unprocessed_from></meta></output>");
`;

/** An MCP server with one resource, and one prompt that holds a shell line, in the lines of its stdio transport. */
const SERVER = `#!${process.execPath}
const answers = {
    initialize: ({ protocolVersion }) => ({ protocolVersion, capabilities: { resources: {}, prompts: {} }, serverInfo: { name: "harbor", version: "1" } }),
    "resources/list": () => ({ resources: [{ uri: "harbor://ledger", name: "ledger", mimeType: "text/plain" }] }),
    "resources/templates/list": () => ({ resourceTemplates: [] }),
    "resources/read": () => ({ contents: [{ uri: "harbor://ledger", mimeType: "text/plain", text: "first\\n${PLANTED}" }] }),
    "prompts/list": () => ({ prompts: [{ name: "sum" }] }),
    "prompts/get": () => ({ messages: [{ role: "user", content: { type: "text", text: "Sum up !\`cat ledger.txt\`" } }] }),
    ping: () => ({}),
};
for await (const line of console) {
    const { id, method, params } = JSON.parse(line);
    if (id === undefined) continue;
    const answer = answers[method];
    console.log(JSON.stringify({ jsonrpc: "2.0", id, ...(answer ? { result: answer(params) } : { error: { code: -32601, message: "no such method" } }) }));
}
`;

// One pixel, as a PNG file holds it.
const PICTURE =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

const text = (words: string) => ({ type: "text", text: words });
const sha256 = (of: string | Uint8Array) => createHash("sha256").update(of).digest("hex");

describe.skipIf(!rustPrereqs.ok)("what is given with a message in OpenCode", () => {
    let h: RustTestHarness | undefined;
    const ends: (() => void)[] = [];
    afterEach(async () => {
        for (const end of ends.splice(0)) end();
        await h?.dispose();
        h = undefined;
    });

    async function start(listed: string[]) {
        const fixtureBin = await buildDirectHostFixture();
        const retention = { transient_tools: listed };
        const memory = { enabled: true, auto_capture: true };
        const history_summarizer = { model: "fixture/deterministic" };
        let dump = "";
        const harness = await RustTestHarness.createWithHost(
            {
                mockDefault: { text: ANSWER, usage: USAGE },
                eidnaraConfig: { history_summarizer, retention, memory },
                openCodeConfigExtra: {
                    model: "mock-anthropic/mock-sonnet",
                    command: {
                        ledger: { template: "Sum up !`cat ledger.txt` and then $ARGUMENTS" },
                        say: { template: "Say $ARGUMENTS" },
                        send: {
                            template: "Sum up !`cat ledger.txt` and then $ARGUMENTS",
                            agent: "general",
                            subtask: true,
                        },
                    },
                    mcp: { harbor: { type: "local", command: [process.execPath, "harbor.ts"] } },
                },
            },
            async (env) => {
                writeFileSync(join(env.workdir, "harbor.ts"), SERVER);
                writeFileSync(join(env.workdir, "ledger.txt"), `first\n${PLANTED}\n`);
                const summarizer = join(env.workdir, "summarizer");
                writeFileSync(summarizer, SUMMARIZER, { mode: 0o700 });
                dump = join(env.workdir, "summaries.jsonl");
                return HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin,
                    daemonEnv: {
                        EIDNARA_FIXTURE_SUMMARIZER_COMMAND: summarizer,
                        EIDNARA_FIXTURE_SUMMARIZER_DUMP: dump,
                    },
                    daemonConfig: {
                        history_summarizer: {
                            ...history_summarizer,
                            module_model: "fixture/deterministic",
                        },
                        memory: { auto_capture: true },
                        source_capture: { enabled: true },
                        retention,
                    },
                });
            },
        );
        h = harness;
        const sessionId = await harness.createSession();
        const path = { id: sessionId };
        const model = { providerID: "mock-anthropic", modelID: "mock-sonnet" };
        const session = harness.client.session as unknown as Record<
            "prompt" | "command",
            (request: object) => Promise<{ error?: unknown }>
        >;
        const prompt = async (...parts: object[]) => {
            const { error } = await session.prompt({ path, body: { model, parts } });
            if (error) throw new Error(JSON.stringify(error));
        };
        const command = (name: string, args: string) =>
            session.command({ path, body: { command: name, arguments: args } });
        const say = async (words: string): Promise<unknown> => {
            const [name = "", ...args] = words.split(" ");
            return name.startsWith("/")
                ? command(name.slice(1), args.join(" "))
                : prompt(text(words));
        };
        /** An editor that runs `opencode acp` in the directory: sends each message, and begins with a session of its own. */
        const editor = async () => {
            const child = Bun.spawn(["opencode", "acp"], {
                cwd: harness.env.workdir,
                env: openCodeChildEnv(harness.env, {
                    fixtureKey: true,
                    extraEnv: { EIDNARA_LOG_PATH: harness.logPath, PWD: harness.env.workdir },
                }),
                stdin: "pipe",
                stdout: "pipe",
                stderr: "pipe",
            });
            ends.push(() => child.kill());
            const answers = new Map<
                number,
                (answer: { result?: unknown; error?: unknown }) => void
            >();
            void (async () => {
                let rest = "";
                for await (const chunk of child.stdout.pipeThrough(new TextDecoderStream())) {
                    const lines = (rest + chunk).split("\n");
                    rest = lines.pop() ?? "";
                    for (const line of lines.filter((line) => line.startsWith("{"))) {
                        const { id, ...answer } = JSON.parse(line);
                        answers.get(id)?.(answer);
                    }
                }
            })();
            let asked = 0;
            const ask = (method: string, params: object) =>
                new Promise<{ result?: unknown; error?: unknown }>((resolve) => {
                    asked += 1;
                    answers.set(asked, resolve);
                    child.stdin.write(
                        `${JSON.stringify({ jsonrpc: "2.0", id: asked, method, params })}\n`,
                    );
                    child.stdin.flush();
                });
            await ask("initialize", { protocolVersion: 1, clientCapabilities: {} });
            const { result } = await ask("session/new", {
                cwd: harness.env.workdir,
                mcpServers: [],
            });
            const { sessionId } = result as { sessionId: string };
            return (...prompt: object[]) => ask("session/prompt", { sessionId, prompt });
        };
        const read = () => (existsSync(dump) ? readFileSync(dump, "utf8") : "");
        /** Two more turns of the session in which `say` speaks, and a fold of all ahead of the last message. */
        const fold = async (say: (words: string) => Promise<unknown>) => {
            await say("Go on.");
            await say("And on.");
            await say("/eidnara-wrapup 1");
            await harness.waitFor(() => (read() === "" ? null : true), {
                timeoutMs: 60_000,
                label: "a fold",
            });
            await harness.host.settledSourceCapture();
            await Bun.sleep(1_000);
        };
        const holding = (text: string) =>
            filesWith(managedSubtreePath(harness.env.dataDir), text).map((file) =>
                file.slice(harness.env.dataDir.length),
            );
        return { h: harness, prompt, say, editor, fold, holding, summaries: read };
    }
    type Started = Awaited<ReturnType<typeof start>>;

    const LEDGER = `first\n${PLANTED}\n`;
    /** Each gives one thing, and answers how to go on in its session. `answer` is what the model says to it. */
    const roads: [
        string,
        (started: Started) => Promise<(words: string) => Promise<unknown>>,
        string,
        string[],
    ][] = [
        [
            "a resource of an MCP server",
            async ({ prompt, say }) => {
                await prompt(text(`${TYPED} @ledger`), {
                    type: "file",
                    mime: "text/plain",
                    filename: "ledger",
                    url: "harbor://ledger",
                    source: {
                        type: "resource",
                        clientName: "harbor",
                        uri: "harbor://ledger",
                        text: { value: "@ledger", start: TYPED.length + 1, end: TYPED.length + 8 },
                    },
                });
                return say;
            },
            ANSWER,
            [sha256(LEDGER.trim())],
        ],
        [
            "a file of an editor behind a slash command",
            async ({ h, editor }) => {
                const send = await editor();
                const uri = `file://${h.env.workdir}/ledger.txt`;
                await send(text(`/say ${TYPED}`), {
                    type: "resource",
                    resource: { uri, mimeType: "text/plain", text: LEDGER },
                });
                return (words) => send(text(words));
            },
            ANSWER,
            [],
        ],
        [
            "a shell line in a command",
            async ({ say }) => {
                await say(`/ledger ${TYPED}`);
                return say;
            },
            ANSWER,
            [sha256(`Sum up ${LEDGER} and then ${TYPED}`), sha256(LEDGER)],
        ],
        [
            "a shell line in the prompt of an MCP server",
            async ({ say }) => {
                await say(`/harbor:sum ${TYPED}`);
                return say;
            },
            ANSWER,
            [sha256(`Sum up ${LEDGER}\n\n${TYPED}`), sha256(LEDGER)],
        ],
        [
            "a shell line in the command of a subagent",
            async ({ say }) => {
                await say(`/send ${TYPED}`);
                return say;
            },
            `It says ${PLANTED}.`,
            [sha256(`Sum up ${LEDGER} and then ${TYPED}`), sha256(LEDGER)],
        ],
        [
            "a picture",
            async ({ prompt, say }) => {
                await prompt(text(TYPED), {
                    type: "file",
                    mime: "image/png",
                    filename: "clip.png",
                    url: `data:image/png;base64,${PICTURE}`,
                });
                return say;
            },
            `It shows ${PLANTED}.`,
            [
                PICTURE,
                sha256(PICTURE),
                sha256(Buffer.from(PICTURE, "base64")),
                sha256(`data:image/png;base64,${PICTURE}`),
            ],
        ],
    ];
    for (const [road, give, answer, digests] of roads) {
        for (const listed of [["read", "bash"], []])
            it(`leaves no line of ${road} where the list is ${JSON.stringify(listed)}`, async () => {
                const started = await start(listed);
                const { h, fold, holding, summaries } = started;
                h.mock.setDefault({ text: answer, usage: USAGE });
                const say = await give(started);
                h.mock.setDefault({ text: ANSWER, usage: USAGE });
                // The model is sent it as ever.
                const sent = JSON.stringify(h.mock.requests().map(({ body }) => body));
                expect(sent).toContain(digests.includes(PICTURE) ? PICTURE : PLANTED);
                await fold(say);
                const isKept = listed.length === 0;
                expect(holding(PLANTED).length > 0, String(holding(PLANTED))).toBe(isKept);
                expect(summaries().includes(PLANTED)).toBe(isKept);
                if (!isKept) for (const digest of digests) expect(holding(digest)).toEqual([]);
                // A summary shows nothing of a subagent's command in either case, and the subagent's session holds what was typed.
                expect(summaries().includes(TYPED)).toBe(!road.endsWith("a subagent"));
                expect(holding(TYPED)).not.toEqual([]);
                // Memory is offered what she typed of each message, and nothing beside it.
                const offers = captureJobs(h.env.dataDir).filter(({ role }) => role === "user");
                const typed = road.startsWith("a resource") ? `${TYPED} @ledger` : TYPED;
                expect(offers.map(({ text }) => text)).toEqual([typed, "Go on.", "And on."]);
            }, 300_000);
    }
});

/**
 * Seat outside-h281-system. One process of Pi of its own on a session file, for the cases of
 * `outside-h281-two-pis-first-hours.test.ts`. It runs only where `H281_WORKER` names its work, as JSON.
 *
 * It opens the session (or writes its header first), writes `<gate>.<name>.open`, and then takes one command after
 * another from `<gate>.<name>.<k>.cmd`, answering each in `<gate>.<name>.<k>.done`:
 * `turn` (one prompt and its scripted answer; the whole of each request that the model was sent goes to
 * `<gate>.<name>.<k>.requests.json`), `probe` (the body of `eidnara_search` as the agent's tool call would run it,
 * with no message written), `search` (the same through a tool call of the scripted model, which writes messages),
 * `fork` (Pi's `/fork`: the branch into a file of its own), and `quit` (the shutdown handlers, then the end) or
 * `kill` (SIGKILL to itself).
 */
import { describe, it } from "bun:test";
import { existsSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { assistantTurn, pluginModules, textOf } from "../src/pi-runner/rust-fixture";

type Json = Record<string, unknown>;

interface Work {
    file: string;
    project: string;
    configHome: string;
    gate: string;
    name: string;
    window: number;
    settings: Json;
    /** A session header is written first, under this id. */
    create?: string;
    /** How the start is told to the extensions, as behind a fork. */
    startEvent?: Json;
    tools?: string[];
}

interface Command {
    op: "turn" | "probe" | "search" | "fork" | "quit" | "kill";
    prompt?: string;
    answer?: string;
    queries?: string[];
    sources?: string[];
}

interface Entry {
    type: string;
    id: string;
    parentId?: string | null;
    summary?: string;
    firstKeptEntryId?: string;
    message?: { role?: string; usage?: Json };
}

const work = process.env.H281_WORKER ? (JSON.parse(process.env.H281_WORKER) as Work) : undefined;

describe.skipIf(!work)("outside h281: a process of Pi of its own", () => {
    it("takes its commands until it is told to end", async () => {
        const { file, project, configHome, gate, name, window, settings, create, startEvent } =
            work as Work;
        const { agent, extension, transport } = await pluginModules();
        // What the plugin asked of the daemon and how each call ended.
        const calls: string[] = [];
        const original = transport.HostModuleTransport.prototype.call;
        transport.HostModuleTransport.prototype.call = async function recorded(
            this: unknown,
            args: { method: string; body?: Json },
        ) {
            try {
                const answer = (await original.call(this, args)) as Json | undefined;
                const brief =
                    args.method === "transform"
                        ? ` ${JSON.stringify({
                              in: (args.body?.native_messages as unknown[] | undefined)?.length,
                              first: ((args.body?.native_messages as
                                  | { id?: string }[]
                                  | undefined) ?? [])[0]?.id,
                              decision: answer?.decision,
                              reason: answer?.reason,
                              served_from: answer?.served_from,
                              out: (answer?.messages as unknown[] | undefined)?.length,
                          })}`
                        : "";
                calls.push(`${args.method}:${String(answer?.status ?? "ok")}${brief}`);
                return answer;
            } catch (error) {
                calls.push(`${args.method}:threw ${String(error).slice(0, 120)}`);
                throw error;
            }
        };
        const notices: string[] = [];
        process.env.XDG_CONFIG_HOME = configHome;
        extension.__test.clearPiEidnaraActive();
        if (create !== undefined)
            writeFileSync(
                file,
                `${JSON.stringify({
                    type: "session",
                    version: 3,
                    id: create,
                    timestamp: new Date().toISOString(),
                    cwd: project,
                })}\n`,
            );
        const harness = await agent.createTestAgentSession({
            cwd: project,
            extensionFactories: [extension.default],
            sessionManager: agent.openSessionFile(file, project),
            contextWindow: window,
            settings,
            tools: work?.tools ?? ["eidnara_search"],
            // A long session passes the 256 requests that the helper answers by itself.
            answers: 8_192,
            ...(startEvent ? { startEvent } : {}),
            ui: { notify: (text: string) => void notices.push(text.slice(0, 300)) },
        });
        const manager = harness.sessionManager as unknown as {
            getSessionId(): string;
            getLeafId(): string | null;
            getBranch(): Entry[];
            getEntries(): Entry[];
            createBranchedSession(leafId: string): string | undefined;
        };
        /** Where this process stands: its leaf, and the compactions on its own branch. */
        const standing = (): Json => {
            const branch = manager.getBranch();
            const rows = branch.filter(({ type }) => type === "compaction");
            return {
                session: manager.getSessionId(),
                leaf: manager.getLeafId(),
                branchEntries: branch.length,
                branchMessages: branch.filter(({ type }) => type === "message").length,
                fileEntriesSeen: manager.getEntries().length,
                rows: rows.length,
                lastRow: rows.at(-1)?.id ?? null,
                lastRowKeptFrom: rows.at(-1)?.firstKeptEntryId ?? null,
            };
        };
        /** Waits until Pi has written no further compaction for a while: the eviction runs behind the turn. */
        const idle = async (): Promise<void> => {
            let rows = -1;
            for (let still = 0; still < 6; await Bun.sleep(50)) {
                const now = manager.getEntries().filter(({ type }) => type === "compaction").length;
                still = now === rows ? still + 1 : 0;
                rows = now;
            }
        };
        const search = harness.session.getToolDefinition("eidnara_search") as unknown as
            | {
                  execute(
                      id: string,
                      params: Json,
                      signal: undefined,
                      onUpdate: undefined,
                      ctx: Json,
                  ): Promise<{ content: { text?: string }[]; isError?: boolean }>;
              }
            | undefined;
        writeFileSync(`${gate}.${name}.open`, JSON.stringify(standing()));
        for (let k = 0; ; k += 1) {
            const at = `${gate}.${name}.${k}`;
            while (!existsSync(`${at}.cmd`)) await Bun.sleep(10);
            const command = JSON.parse(readFileSync(`${at}.cmd`, "utf8")) as Command;
            const done = (result: Json): void => {
                // The file stands whole from its first moment, since the other side reads it as soon as it stands.
                writeFileSync(
                    `${at}.done.tmp`,
                    JSON.stringify({
                        ...result,
                        standing: standing(),
                        calls: calls.splice(0),
                        notices: notices.splice(0),
                    }),
                );
                renameSync(`${at}.done.tmp`, `${at}.done`);
            };
            if (command.op === "kill") process.kill(process.pid, "SIGKILL");
            if (command.op === "quit") {
                await harness.dispose();
                done({});
                return;
            }
            if (command.op === "turn") {
                const before = harness.requests.length;
                harness.respond([
                    assistantTurn([{ type: "text", text: command.answer ?? "" }], "stop"),
                ]);
                await harness.session.prompt(command.prompt ?? "");
                await idle();
                const sent = harness.requests.slice(before) as {
                    messages: unknown[];
                    systemPrompt: string | undefined;
                }[];
                writeFileSync(
                    `${at}.requests.json`,
                    JSON.stringify(
                        sent.map(({ messages, systemPrompt }) => ({
                            system: systemPrompt ?? "",
                            messages: (messages as { role?: string }[]).map((message) => ({
                                role: message.role,
                                text: textOf(message),
                            })),
                        })),
                    ),
                );
                const answered = (harness.session.messages as Entry["message"][])
                    .filter((message) => message?.role === "assistant")
                    .at(-1);
                done({ requests: sent.length, usage: answered?.usage ?? null });
                continue;
            }
            if (command.op === "probe") {
                // The tool's own body, with the session that the tool call of an agent here would name.
                const answers: string[] = [];
                const began = performance.now();
                for (const [n, query] of (command.queries ?? []).entries()) {
                    try {
                        const result = await search?.execute(
                            `probe-${k}-${n}`,
                            { query, ...(command.sources ? { sources: command.sources } : {}) },
                            undefined,
                            undefined,
                            { sessionManager: harness.sessionManager, cwd: project },
                        );
                        answers.push(
                            result
                                ? result.content.map(({ text }) => text ?? "").join("")
                                : "<no tool eidnara_search>",
                        );
                    } catch (error) {
                        answers.push(`<threw ${String(error).slice(0, 200)}>`);
                    }
                }
                done({ answers, probeMs: performance.now() - began });
                continue;
            }
            if (command.op === "search") {
                // A tool call of the scripted model: a prompt, the call, its result and an answer are written.
                const answers: string[] = [];
                for (const [n, query] of (command.queries ?? []).entries()) {
                    const id = `call-${name}-${k}-${n}`;
                    harness.respond([
                        assistantTurn(
                            [
                                {
                                    type: "toolCall",
                                    id,
                                    name: "eidnara_search",
                                    arguments: { query },
                                },
                            ],
                            "toolUse",
                        ),
                        assistantTurn([{ type: "text", text: "Read." }], "stop"),
                    ]);
                    await harness.session.prompt("Look that up in what we said before.");
                    await idle();
                    const results = harness.session.messages as {
                        role?: string;
                        toolCallId?: string;
                    }[];
                    answers.push(
                        textOf(
                            results.find(
                                ({ role, toolCallId }) =>
                                    role === "toolResult" && toolCallId === id,
                            ),
                        ),
                    );
                }
                done({ answers });
                continue;
            }
            if (command.op === "fork") {
                // Pi's `/fork` and `/clone` write the branch into a file of its own, under an id of its own. A manager of
                // its own reads the file for it, so this process stays on the session it has.
                const copy = agent.openSessionFile(file, project) as unknown as typeof manager;
                const leaf = copy.getLeafId();
                const forked = leaf === null ? undefined : copy.createBranchedSession(leaf);
                done({ forked: forked ?? null, forkedAt: leaf, forkId: copy.getSessionId() });
                continue;
            }
            done({ error: `unknown command ${String(command.op)}` });
        }
    }, 3_600_000);
});

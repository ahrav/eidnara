/**
 * One sentence over two roads (outside seat h699, explore, fields): two named people of one project in Pi on a daemon of
 * the built payload that this seat started, so that the gateway and the export read the same store between two phases.
 * `H699_CONNECTION` names the daemon's connection file, `H699_WORKDIR` the project, `H699_PHASE` the phase and
 * `H699_OUT` the file that takes what each reader was handed, whole. The model and the extractor are scripted.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { writeFileSync } from "node:fs";
import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import { disposeAll } from "../src/harness-primitives";
import { createdId } from "../src/memory-tool-results";
import { MockProvider } from "../src/mock-provider/server";
import {
    PiRpcClient,
    type PiRpcEvent,
    requireSuccessfulResponse,
} from "../src/pi-runner/rpc-client";
import { untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { dialDaemon } from "../src/rust-runner/dial";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import type { HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock } from "../src/standing-rules";
import { awaitCapture, captureConfig, conversation, ScriptedModel } from "../src/statement-roads";

const SAID = {
    typed: "Show me every diff in the pager cq01.",
    noted: "Open every report for me in the viewer cq02.",
    fact: "The nightly build writes every log below the directory cq03.",
    second: "Start every branch name with the prefix cq04.",
};
const TOKENS = ["cq01", "cq02", "cq03", "cq04", "cq05", "cq06"];
/** The third reader names nobody: a session of the project whose user file sets no `principal`. */
const PEOPLE = { first: { principal: "mirel" }, second: { principal: "tovik" }, nobody: {} };
type Person = keyof typeof PEOPLE;
const MODEL = "anthropic/claude-haiku-4-5";
const TURN = { timeoutMs: 180_000 };
const CONNECTION = process.env.H699_CONNECTION ?? "";
const WORKDIR = process.env.H699_WORKDIR ?? "";
const PHASE = process.env.H699_PHASE ?? "1";

/** The daemon behind `CONNECTION`, as the lane's readers of a host ask it. */
const stack = {
    connectionFile: CONNECTION,
    hostLog: () => "",
    async contextRequest(identity: BindIdentity, body: Record<string, unknown>) {
        const client = await dialDaemon({
            connectionFile: CONNECTION,
            identity,
            targetKind: "tool_provider",
        });
        try {
            const route = await client.routeOpen(
                { kind: "tool_provider", module_id: "context" },
                identity,
            );
            try {
                return ((await client.request(route, body)) ?? {}) as Record<string, unknown>;
            } finally {
                await client.closeRoute(route).catch(() => undefined);
            }
        } finally {
            await client.closeAsync().catch(() => undefined);
        }
    },
} as unknown as HermeticHostStack;

describe.skipIf(!detectPiPrereqs().ok || CONNECTION === "")(
    "one sentence over two roads, in Pi",
    () => {
        const roots: string[] = [];
        let rpc: PiRpcClient | undefined;
        let closing: Promise<void> | undefined;
        const mock = new MockProvider();
        const seen: Record<string, unknown> = {};

        beforeAll(async () => {
            const { plugin } = captureConfig(MODEL);
            const home = () => {
                const env = { ...createPiIsolatedEnv(), workdir: WORKDIR };
                roots.push(noteFixtureRoot(env.baseDir));
                return env;
            };
            const homes = { first: home(), second: home(), nobody: home() };
            const { baseURL } = await mock.start();
            const model = new ScriptedModel([SAID.typed, SAID.second]);
            model.install(mock);

            const begin = async (person: Person) => {
                closing = rpc?.shutdown();
                await closing;
                const pi = new PiRpcClient({
                    env: homes[person],
                    mockProviderURL: baseURL,
                    eidnaraConfig: {
                        ...plugin,
                        ...PEOPLE[person],
                        host: { connection_file: CONNECTION },
                    },
                });
                rpc = pi;
                await pi.start();
                const { data } = await pi.sendCommand<{ sessionId?: string }>("get_state");
                if (data?.sessionId === undefined) throw new Error("Pi began no session");
                const send = async (message: string, isEnd: (event: PiRpcEvent) => boolean) => {
                    const end = pi.waitForEvent(isEnd, { ...TURN, label: message });
                    end.catch(() => undefined);
                    requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                    return end;
                };
                const session = {
                    id: data.sessionId,
                    mock,
                    prompt: (text: string) => send(text, ({ type }) => type === "agent_end"),
                };
                const identity = {
                    project_root: WORKDIR,
                    harness: "pi",
                    session: session.id,
                    ...PEOPLE[person],
                };
                const before = mock.requests().length;
                const type = async (text: string) => {
                    await session.prompt(text);
                    await awaitCapture(model, stack, identity, session, text);
                };
                const tool = (name: string, input: Record<string, unknown>) =>
                    model.call(session, name, input);
                /** What this reader is handed: the list, the block of its first request, each search, the `get` of `ids`, the rows. */
                const handed = async (ids: string[]) => {
                    // Each page of the list that `H699_LIST_PAGES` names, the first alone where it names none.
                    const pages = (process.env.H699_LIST_PAGES ?? "1").split(",");
                    const lists: string[] = [];
                    for (const page of pages) {
                        const shown = await send(`/eidnara-memory-mark list ${page}`, (event) =>
                            String(event.message).startsWith("## Eidnara Memory"),
                        );
                        lists.push(String(shown.message));
                    }
                    await session.prompt("What is left to do here?");
                    const block = memoryBlock({ request: conversation(mock, before) });
                    const searches: Record<string, string> = {};
                    for (const query of TOKENS)
                        searches[query] = await tool("eidnara_search", { query });
                    const get =
                        ids.length === 0
                            ? ""
                            : untagged(
                                  await tool("eidnara_memory", { action: "get", objectIds: ids }),
                              );
                    const read = await stack.contextRequest(identity, {
                        method: "kernel.read",
                        session_id: identity.session,
                        project_root: identity.project_root,
                        surface: "explicit_search",
                        gated: false,
                    });
                    return {
                        sessionId: session.id,
                        block,
                        searches,
                        get,
                        list: lists.join("\n"),
                        read,
                    };
                };
                return { session, identity, type, tool, handed, pi };
            };

            if (PHASE === "1") {
                // The daemon of the payload runs no model work for a session here (no harness handed it credentials), so the
                // typed sentences of this project enter by the gateway's `capture` between the phases.
                const mirel = await begin("first");
                const notedId = createdId(
                    await mirel.tool("eidnara_memory", {
                        action: "create",
                        category: "PROJECT_RULES",
                        content: SAID.noted,
                    }),
                );
                const factId = createdId(
                    await mirel.tool("eidnara_memory", {
                        action: "create",
                        category: "PROJECT_RULES",
                        content: SAID.fact,
                        forProject: true,
                    }),
                );
                seen.ids = { notedId, factId };
                seen.mirel = await (await begin("first")).handed([notedId, factId]);
                seen.tovik = await (await begin("second")).handed([notedId, factId]);
            } else {
                const ids = (process.env.H699_IDS ?? "").split(",").filter(Boolean);
                /** Every question and notice that `line` shows within `ms`. */
                const shown = async (
                    pi: PiRpcClient,
                    line: string,
                    ms = 8_000,
                ): Promise<string[]> => {
                    const messages: string[] = [];
                    const all = pi.waitForEvent(
                        (event) => {
                            if (event.type === "extension_ui_request")
                                messages.push(`${event.method}: ${String(event.message)}`);
                            return false;
                        },
                        { timeoutMs: ms, label: line },
                    );
                    void pi.sendCommand("prompt", { message: line }).catch(() => undefined);
                    await all.catch(() => undefined);
                    return messages;
                };
                const mark = process.env.H699_MARK;
                if (mark) {
                    // tovik marks a memory of the project as stale, first without the word that confirms it and then with it.
                    const asking = await begin("second");
                    seen.tovik_asked = await shown(
                        asking.pi,
                        `/eidnara-memory-mark mark_stale ${mark}`,
                    );
                    const marking = await begin("second");
                    seen.tovik_told = await shown(
                        marking.pi,
                        `/eidnara-memory-mark mark_stale ${mark} --yes`,
                    );
                }
                const show = (process.env.H699_SHOW ?? "").split(",").filter(Boolean);
                if (show.length > 0) {
                    // What `/eidnara-memory-mark show` says of each memory's source, to each person. The session's first
                    // prompt brings the notices of its start, so one goes ahead.
                    const sources = async (person: Person) => {
                        const session = await begin(person);
                        await shown(session.pi, "/eidnara-memory-mark list 1", 6_000);
                        const said: Record<string, string[]> = {};
                        for (const id of show)
                            said[id] = await shown(
                                session.pi,
                                `/eidnara-memory-mark show ${id}`,
                                4_000,
                            );
                        return said;
                    };
                    seen.show = { mirel: await sources("first"), tovik: await sources("second") };
                }
                if (process.env.H699_DROP === "1") {
                    // mirel drops what waits of the project in Pi: every event that the command brings within five seconds.
                    const dropping = await begin("first");
                    await shown(dropping.pi, "/eidnara-memory-mark list 1", 6_000);
                    const events = async (line: string): Promise<string[]> => {
                        const seenEvents: string[] = [];
                        const all = dropping.pi.waitForEvent(
                            (event) => {
                                seenEvents.push(JSON.stringify(event).slice(0, 1_500));
                                return false;
                            },
                            { timeoutMs: 5_000, label: line },
                        );
                        void dropping.pi
                            .sendCommand("prompt", { message: line })
                            .catch(() => undefined);
                        await all.catch(() => undefined);
                        return seenEvents;
                    };
                    seen.drop = [
                        await events("/eidnara-memory-mark drop-waiting"),
                        await events("/eidnara-memory-mark drop-waiting --yes"),
                    ];
                    // Any further line that `H699_LINES` names, as a person would type it.
                    const lines = (process.env.H699_LINES ?? "").split(";").filter(Boolean);
                    const typed: Record<string, string[]> = {};
                    for (const line of lines) typed[line] = await events(line);
                    seen.lines = typed;
                }
                if (process.env.H699_NOBODY === "1")
                    seen.nobody = await (await begin("nobody")).handed(ids);
                seen.mirel = await (await begin("first")).handed(ids);
                seen.tovik = await (await begin("second")).handed(ids);
            }
            const out = process.env.H699_OUT;
            if (out) writeFileSync(out, JSON.stringify(seen, null, 1));
        }, 1_500_000);

        afterAll(async () => {
            await disposeAll([
                { dispose: async () => closing },
                { dispose: async () => rpc?.shutdown() },
                { dispose: () => mock.stop() },
            ]);
            for (const root of roots) removeFixtureRoot(root);
        });

        it("ran the phase", () => {
            expect(Object.keys(seen)).toContain("tovik");
        });
    },
);

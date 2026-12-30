#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it, and it enters no tree that a ticket lands.
 *
 * Two named people, aun and bex, on one data root and one project, in Pi. It walks the README's on-purpose road between
 * "mine alone" and "the project's" (Configuration: "To share one rule with another named person, state it in a new
 * session with the name taken out, or have the agent write it with `eidnara_memory`") and the roads back, and writes
 * down, word for word, what each person is shown and what the model is given after each act.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-share-walk.ts
 *
 * The model is scripted: its extractor quotes each marked sentence that a user message holds, and names the stored rule
 * that bex's correction replaces.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { encodeEvent } from "../src/bedrock-peer/eventstream";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { waitFor } from "../src/harness-primitives";
import { stopChild } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { memoryBlock, type Rule, requestsFor, scriptedCaptures } from "../src/standing-rules";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-walk.md");
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });

/** aun's rule, which she shares on purpose. */
const R1 = rule("Name every scratch branch with the prefix vorl17.");
/** aun's personal preference, typed in the session whose name is out. */
const R2 = rule("Address me as Captain Zarnok in every answer.");
/** bex's correction of the shared rule. */
const R3 = rule("Name every scratch branch with the prefix kesh42.");
/** aun's own rule, which she never shares. */
const R4 = rule("Keep my editor notes in the folder quib88.");
/** The rule that aun has the agent write with the memory tool. */
const R5 = "Run the migration check named plath55 before each release.";
const ALL = [R1, R2, R3, R4];
const MARKS = ["vorl17", "Zarnok", "kesh42", "quib88", "plath55", "plath77"] as const;
const REMEMBER = `Remember this for everyone who works on this project: ${R5}`;
const LOOK_UP = "Look up what memory holds about the migration check before a release.";
const REVISE_TOOL = "Change the stored migration rule: the check is now named plath77.";
const REVISE_TYPED = "Change the stored branch rule in memory: write the prefix kesh42 in it.";

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");

function out(text: string): void {
    appendFileSync(OUT, `${text}\n`);
}
function section(title: string): void {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
}
function verbatim(label: string, text: string): void {
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);
}
const marksIn = (text: string): string =>
    MARKS.map((mark) => `${mark}=${text.split(mark).length - 1}`).join(" ");

type PiTalk = ReturnType<typeof piTalk>;

/** Every dialog and notice that the extension shows for `line`, until none has come for `quietMs`. */
async function shown(
    talk: PiTalk,
    line: string,
    quietMs = 1_500,
    firstMs = 30_000,
): Promise<string> {
    const got: string[] = [];
    let last = 0;
    const stop = talk.client().onEvent((event) => {
        if (event.type !== "extension_ui_request") return;
        if (event.method !== "notify" && event.method !== "confirm" && event.method !== "select")
            return;
        got.push(`[${String(event.method)}] ${String(event.message ?? event.title ?? "")}`);
        last = Date.now();
    });
    const began = Date.now();
    // The command of a question that nobody answers ends with its session.
    void talk
        .client()
        .sendCommand("prompt", { message: line })
        .catch(() => undefined);
    while (Date.now() - began < firstMs) {
        await Bun.sleep(100);
        if (got.length > 0 && Date.now() - last > quietMs) break;
    }
    stop();
    return got.join("\n---\n") || "(nothing was shown)";
}

/** One Find over `memory` and a Read of each result, by the README's tool-mode launch, with `versions` and `principal` as given. */
async function byTools(
    dataDir: string,
    directory: string,
    versions: number[],
    principal: string,
    query: string,
): Promise<string> {
    const bind = {
        request_id: "launch",
        versions,
        workspace: "ws-1",
        principal,
        host_session: "tools-1",
        sources: ["memory"],
        operations: ["find", "read"],
        directory,
        existing_project: true,
    };
    const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
        env: { XDG_DATA_HOME: dataDir },
        stdio: ["pipe", "pipe", "pipe"],
        timeout: 60_000,
        killSignal: "SIGKILL",
    });
    let log = "";
    server.stderr.on("data", (chunk: Buffer) => {
        log = `${log}${chunk}`.slice(-4_000);
    });
    server.stdin.on("error", () => undefined);
    await once(server, "spawn");
    const lines: string[] = [`launch: gateway --tools '${JSON.stringify(bind)}'`];
    try {
        const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        let id = 0;
        const call = async (name: string, args: object) => {
            id += 1;
            const request = {
                jsonrpc: "2.0",
                id,
                method: "tools/call",
                params: { name, arguments: args },
            };
            server.stdin.write(`${JSON.stringify(request)}\n`);
            const { value: line } = await replies.next();
            const reply = line && JSON.parse(line);
            return (
                reply?.result?.structuredContent ?? { undecoded: String(line).slice(0, 400), log }
            );
        };
        const found = await call("memory_find", { query, sources: ["memory"], limit: 16 });
        lines.push(`memory_find ${JSON.stringify({ query })} -> ${JSON.stringify(found)}`);
        for (const { source, key, revision } of found.results ?? []) {
            const read = await call("memory_read", { source, key, revision });
            lines.push(`memory_read ${key}@${revision} -> ${JSON.stringify(read)}`);
        }
    } finally {
        await stopChild(server);
    }
    return lines.join("\n");
}

export interface ToolCall {
    readonly name: string;
    readonly input: unknown;
}

/**
 * Has the scripted model answer a typed line with one tool call, once, and records the tool's result as the model is
 * given it in the request that follows.
 */
export function scriptToolCalls(
    peer: object,
    calls: ReadonlyMap<string, ToolCall>,
    results: Map<string, string>,
): void {
    const patched = peer as {
        handle(
            transport: string,
            received: { body: Buffer },
        ): { reply: unknown; capture: CapturedBedrockRequest };
    };
    const original = patched.handle.bind(peer);
    let pending: string | undefined;
    patched.handle = (transport, received) => {
        const handled = original(transport, received);
        if (handled.capture.caller !== "conversation") return handled;
        let body: { messages?: { role: string; content: Record<string, unknown>[] }[] };
        try {
            body = JSON.parse(received.body.toString("utf8"));
        } catch {
            return handled;
        }
        const last = body.messages?.at(-1);
        const result = last?.content.find((block) => block.toolResult !== undefined);
        if (result !== undefined) {
            if (pending !== undefined) results.set(pending, JSON.stringify(result.toolResult));
            pending = undefined;
            return handled;
        }
        const text = last?.content.map((block) => String(block.text ?? "")).join("\n") ?? "";
        const typed = [...calls.keys()].find((line) => text.includes(line));
        if (typed === undefined || last?.role !== "user") return handled;
        const { name, input } = calls.get(typed) as ToolCall;
        pending = typed;
        const usage = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };
        handled.reply = {
            status: 200,
            headers: { "content-type": "application/vnd.amazon.eventstream" },
            body: Buffer.concat([
                encodeEvent("messageStart", { role: "assistant" }),
                encodeEvent("contentBlockStart", {
                    contentBlockIndex: 0,
                    start: {
                        toolUse: { toolUseId: `tooluse_h359_${calls.size}_${Date.now()}`, name },
                    },
                }),
                encodeEvent("contentBlockDelta", {
                    contentBlockIndex: 0,
                    delta: { toolUse: { input: JSON.stringify(input) } },
                }),
                encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                encodeEvent("messageStop", { stopReason: "tool_use" }),
                encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
            ]),
        };
        return handled;
    };
}

interface Person {
    readonly name: string;
    /** Her Pi with her name in the user file, and with the name taken out of it. */
    readonly named: PiTalk;
    readonly bare: PiTalk;
}

const QUERY = "prefix Captain folder migration";

async function main(): Promise<void> {
    writeFileSync(OUT, `# h359 walk, Pi, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    const { live } = product.peers;
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    const made = Bun.spawnSync(["git", "init", "--quiet", project], {
        env: { PATH: process.env.PATH },
    });
    if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    await awaitStore(host, project);
    out(`data root ${dataDir}\nproject ${project}\n`);

    const offered: string[] = [];
    live.says = (caller, { lastUser }) => {
        if (caller !== "memory_capture") return undefined;
        const answer = JSON.parse(captureAnswer(lastUser, scriptedCaptures(ALL)));
        const prompt = JSON.parse(lastUser.slice(lastUser.indexOf("{"))) as {
            messages: { role: string; text: string }[];
            existing_memories?: { id: string; content: string }[];
        };
        const existing = prompt.existing_memories ?? [];
        offered.push(
            `extraction of [${prompt.messages.map(({ role, text }) => `${role}: ${text.slice(0, 60)}`).join(" | ")}] was offered existing_memories ${JSON.stringify(existing)}`,
        );
        for (const memory of answer.decisions.flatMap(
            (d: { memories: object[] }) => d.memories,
        ) as {
            quote: string;
            replaces?: string;
        }[]) {
            if (memory.quote !== R3.quote) continue;
            memory.replaces = existing.find(({ content }) => content.includes("vorl17"))?.id;
        }
        return JSON.stringify(answer);
    };
    const toolResults = new Map<string, string>();
    /** What bex's agent sends to change the two shared rules; each id is set once the rule is there. */
    const reviseTool = {
        action: "revise",
        objectId: "",
        content: "Run the migration check named plath77 before each release.",
        category: "PROJECT_RULES",
    };
    const reviseTyped = {
        action: "revise",
        objectId: "",
        content: R3.typed,
        category: "PROJECT_RULES",
    };
    const editorNotes = "Look up what memory holds about editor notes.";
    const branches = "Look up what memory holds about the names of scratch branches.";
    scriptToolCalls(
        live,
        new Map<string, ToolCall>([
            [
                REMEMBER,
                {
                    name: "eidnara_memory",
                    input: { action: "create", content: R5, category: "PROJECT_RULES" },
                },
            ],
            [LOOK_UP, { name: "eidnara_search", input: { query: "migration check release" } }],
            [editorNotes, { name: "eidnara_search", input: { query: "editor notes folder" } }],
            [branches, { name: "eidnara_search", input: { query: "scratch branch prefix" } }],
            [REVISE_TOOL, { name: "eidnara_memory", input: reviseTool }],
            [REVISE_TYPED, { name: "eidnara_memory", input: reviseTyped }],
        ]),
        toolResults,
    );

    const person = (name: string): Person => {
        const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
        noteFixtureRoot(env.baseDir);
        const command = PI_CLI === null ? {} : { command: PI_CLI };
        return {
            name,
            named: piTalk(product.peers, env, host, { ...command, principal: name }),
            bare: piTalk(product.peers, env, host, command),
        };
    };
    const aun = person("aun");
    const bex = person("bex");

    /** Types each line in the open session and waits until each has been read for memory. */
    const type = async (
        talk: PiTalk,
        sessionId: string,
        lines: readonly string[],
    ): Promise<void> => {
        for (const line of lines) await talk.prompt(line);
        const identity = talk.identity(sessionId);
        await waitFor(
            "each line read for memory",
            async () => {
                const status = await host.contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: sessionId,
                });
                return status.pending === 0 && Number(status.completed) >= lines.length
                    ? status
                    : undefined;
            },
            180_000,
            talk.diagnostics,
        );
        await Bun.sleep(1_000);
    };
    const noticed = new Map<PiTalk, number>();
    const notices = (talk: PiTalk): void => {
        const from = noticed.get(talk) ?? 0;
        const fresh = talk.notices.slice(from);
        noticed.set(talk, talk.notices.length);
        verbatim(
            `notices of the session(s) since the last reading (${fresh.length})`,
            fresh.join("\n---\n") || "(none)",
        );
    };
    const offers = (): void => {
        verbatim(
            "what each extraction was offered of stored memory",
            offered.splice(0).join("\n") || "(no extraction)",
        );
    };

    interface Reading {
        readonly block: string;
        readonly list: string;
    }
    /** What a new session of `who`, under her name, is shown and given. */
    const readAs = async (who: Person, tag: string): Promise<Reading> => {
        section(`${tag}: read as ${who.name}`);
        const talk = who.named;
        await talk.open();
        verbatim("/eidnara-status", await shown(talk, "/eidnara-status"));
        const question = `What is left to do here? (${tag} ${who.name})`;
        await talk.prompt(question);
        const [request] = requestsFor(talk.peer, question);
        const block = request ? memoryBlock(request) : "";
        verbatim(
            `the <project-memory> block of the first request [${marksIn(block)}]`,
            block || "(no block)",
        );
        const list = await shown(talk, "/eidnara-memory-mark list");
        verbatim(`/eidnara-memory-mark list [${marksIn(list)}]`, list);
        for (const [, id] of list.matchAll(/^- (\S+)$/gm))
            verbatim(
                `/eidnara-memory-mark show ${id}`,
                await shown(talk, `/eidnara-memory-mark show ${id}`),
            );
        notices(talk);
        await talk.close();
        const tools = await byTools(dataDir, project, [1, 2], who.name, QUERY);
        verbatim(
            `tool mode, "versions":[1,2], "principal":"${who.name}" [${marksIn(tools)}]`,
            tools,
        );
        return { block, list };
    };
    /** The README's own launch, word for word but for the directory. */
    const readAsReadme = async (tag: string): Promise<void> => {
        section(`${tag}: the README's launch as it stands ("versions":[1], "principal":"me")`);
        const tools = await byTools(dataDir, project, [1], "me", QUERY);
        verbatim(`tool mode [${marksIn(tools)}]`, tools);
    };
    const readAll = async (tag: string): Promise<{ aun: Reading; bex: Reading }> => {
        const read = { aun: await readAs(aun, tag), bex: await readAs(bex, tag) };
        await readAsReadme(tag);
        return read;
    };

    try {
        section("act 0: aun, under her name, types R1 and R4");
        let id = await aun.named.open();
        await type(aun.named, id, [R1.typed, R4.typed]);
        notices(aun.named);
        await aun.named.close();
        offers();
        await readAll("t0");

        section(
            "act 1 (the README's first way): aun takes her name out, opens a new session, types R1 again, and R2",
        );
        id = await aun.bare.open();
        verbatim("/eidnara-status, the name out", await shown(aun.bare, "/eidnara-status"));
        await type(aun.bare, id, [R1.typed, R2.typed]);
        verbatim("/eidnara-status, behind the two lines", await shown(aun.bare, "/eidnara-status"));
        notices(aun.bare);
        await aun.bare.close();
        offers();
        const t1 = await readAll("t1");

        section(
            "act 2 (the README's second way): aun, under her name, has the agent write R5 with eidnara_memory",
        );
        await aun.named.open();
        await aun.named.prompt(REMEMBER);
        verbatim(
            "the tool's result, as the model is given it",
            toolResults.get(REMEMBER) ?? "(no tool result)",
        );
        await aun.named.prompt(editorNotes);
        verbatim(
            "aun's eidnara_search for her own R4",
            toolResults.get(editorNotes) ?? "(no tool result)",
        );
        toolResults.delete(editorNotes);
        await aun.named.prompt(branches);
        verbatim(
            "aun's eidnara_search for the branch rule, which she holds twice",
            toolResults.get(branches) ?? "(no tool result)",
        );
        toolResults.delete(branches);
        notices(aun.named);
        await aun.named.close();
        await bex.named.open();
        await bex.named.prompt(LOOK_UP);
        verbatim("bex's eidnara_search for R5", toolResults.get(LOOK_UP) ?? "(no tool result)");
        await bex.named.prompt(editorNotes);
        verbatim(
            "bex's eidnara_search for aun's R4",
            toolResults.get(editorNotes) ?? "(no tool result)",
        );
        await bex.named.prompt(branches);
        verbatim(
            "bex's eidnara_search for the branch rule",
            toolResults.get(branches) ?? "(no tool result)",
        );
        notices(bex.named);
        await bex.named.close();
        await readAll("t2");

        section("act 2b: bex's agent is asked to change the two shared rules with eidnara_memory");
        reviseTool.objectId =
            /"objectId\\?":\\?"(mem_[0-9a-f]{32})/.exec(toolResults.get(REMEMBER) ?? "")?.[1] ?? "";
        reviseTyped.objectId =
            /^- (\S+)\n {2}[^\n]*the project's[^\n]*vorl17/m.exec(t1.bex.list)?.[1] ?? "";
        out(
            `the tool-written rule: ${reviseTool.objectId}; the typed rule of the project: ${reviseTyped.objectId}\n`,
        );
        await bex.named.open();
        await bex.named.prompt(REVISE_TOOL);
        verbatim(
            "revise of the rule that the memory tool wrote in aun's session",
            toolResults.get(REVISE_TOOL) ?? "(no tool result)",
        );
        await bex.named.prompt(REVISE_TYPED);
        verbatim(
            "revise of the rule that aun typed with the name out",
            toolResults.get(REVISE_TYPED) ?? "(no tool result)",
        );
        notices(bex.named);
        await bex.named.close();
        await readAll("t2b");

        section("act 3: bex, under his name, corrects the shared rule with R3");
        id = await bex.named.open();
        await type(bex.named, id, [R3.typed]);
        notices(bex.named);
        await bex.named.close();
        offers();
        const t3 = await readAll("t3");

        section(
            "act 4 (the way back): aun marks the project's R2 stale and states it again under her name",
        );
        const [, zarnok] = /^- (\S+)\n {2}[^\n]*the project's[^\n]*Zarnok/m.exec(t3.aun.list) ?? [];
        out(`the id of the project's R2 in aun's list: ${zarnok ?? "(not found)"}\n`);
        if (zarnok !== undefined) {
            await aun.named.open();
            verbatim(
                `/eidnara-memory-mark mark_stale ${zarnok}`,
                await shown(aun.named, `/eidnara-memory-mark mark_stale ${zarnok}`),
            );
            await aun.named.open();
            verbatim(
                `/eidnara-memory-mark mark_stale ${zarnok} --yes`,
                await shown(aun.named, `/eidnara-memory-mark mark_stale ${zarnok} --yes`),
            );
            notices(aun.named);
            id = await aun.named.open();
            await type(aun.named, id, [R2.typed]);
            notices(aun.named);
            await aun.named.close();
            offers();
        }
        await readAll("t4");
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        for (const talk of [aun.named, aun.bare, bex.named, bex.bare])
            await talk.close().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

if (import.meta.main) {
    await main();
    process.exit(0);
}

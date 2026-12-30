#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The README's first way to share a rule, and a correction by the other person, in OpenCode: two
 * named people, aun and bex, each with a home and a user file of their own, one daemon, one project.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-share-walk-opencode.ts
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import { waitFor } from "../src/harness-primitives";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    openCodeChildEnv,
    spawnOpencode,
    stopChild,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import {
    memoryBlock,
    type Rule,
    requestsFor,
    scriptedCaptures,
    storedRows,
    type Talk,
} from "../src/standing-rules";
import { scriptToolCalls, type ToolCall } from "./outside-h359-share-walk";
import { isolate } from "./pair-memory";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-walk-opencode.md");
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const R1 = rule("Name every scratch branch with the prefix vorl17.");
const R2 = rule("Address me as Captain Zarnok in every answer.");
const R3 = rule("Name every scratch branch with the prefix kesh42.");
const R4 = rule("Keep my editor notes in the folder quib88.");
const ALL = [R1, R2, R3, R4];
const R5 = "Run the migration check named plath55 before each release.";
const REMEMBER = `Remember this for everyone who works on this project: ${R5}`;
const LOOK_UP = "Look up what memory holds about the migration check before a release.";
const MARKS = ["vorl17", "Zarnok", "kesh42", "quib88", "plath55"] as const;
const QUERY = "prefix Captain folder migration";
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);
const marksIn = (text: string): string =>
    MARKS.map((mark) => `${mark}=${text.split(mark).length - 1}`).join(" ");

/** One Find over `memory` and a Read of each result, by the README's tool-mode launch. */
async function byTools(
    dataDir: string,
    directory: string,
    versions: number[],
    principal: string,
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
    server.stdin.on("error", () => undefined);
    server.stderr.resume();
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
            return (
                (line && JSON.parse(line))?.result?.structuredContent ?? {
                    undecoded: String(line).slice(0, 400),
                }
            );
        };
        const found = await call("memory_find", { query: QUERY, sources: ["memory"], limit: 16 });
        lines.push(`memory_find ${JSON.stringify({ query: QUERY })} -> ${JSON.stringify(found)}`);
        for (const { source, key, revision } of found.results ?? []) {
            const read = await call("memory_read", { source, key, revision });
            lines.push(`memory_read ${key}@${revision} -> ${JSON.stringify(read)}`);
        }
    } finally {
        await stopChild(server);
    }
    return lines.join("\n");
}

async function main(): Promise<void> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "ow-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    ensurePiInstall();
    isolate(own);
    // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
    delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    writeFileSync(OUT, `# h359 walk, OpenCode, ${new Date().toISOString()}\n`);

    const product = await startBedrockProduct();
    const { live, sentinel } = product.peers;
    const hostRoot = join(own, "d");
    mkdirSync(hostRoot);
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    const made = Bun.spawnSync(["git", "init", "--quiet", project], {
        env: { PATH: process.env.PATH },
    });
    if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
    const host = await product.startHost(dataDir, resolve(await buildDirectHostFixture()));
    await awaitStore(host, project);
    out(`data root ${dataDir}\nproject ${project}\n`);

    const toolResults = new Map<string, string>();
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
        ]),
        toolResults,
    );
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

    interface Person {
        readonly name: string;
        readonly env: IsolatedEnv;
    }
    const person = (name: string): Person => ({
        name,
        env: { ...createIsolatedEnv(), workdir: project },
    });
    const aun = person("aun");
    const bex = person("bex");
    const childEnv = (who: Person): Record<string, string> => {
        const home = dirname(who.env.dataDir);
        return {
            ...AWS_ENV,
            PWD: project,
            HOME: home,
            OPENCODE_TEST_HOME: home,
            XDG_STATE_HOME: join(home, "state"),
        };
    };
    interface Open {
        readonly talk: Talk;
        end(): Promise<void>;
    }
    /** Starts OpenCode's server for `who`, with her name in the user file or with the name out. */
    /** Every server that was started, so that one left open by an error is stopped at the end. */
    const servers: (() => Promise<void>)[] = [];
    const serve = async (who: Person, named: boolean): Promise<Open> => {
        const opencode = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: who.env,
            userHostConnectionFile: host.connectionFile,
            bedrock: {
                baseURL: live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: sentinel.http1Url,
            },
            eidnaraConfig: {
                ...(named ? { principal: who.name } : {}),
                history_summarizer: { model: MODEL_REF },
                memory: { auto_capture: true, auto_search: { enabled: false } },
            },
            extraEnv: childEnv(who),
        });
        const talk = await opencodeTalk(product.peers, opencode.env, host, opencode).catch(
            async (error) => {
                await opencode.kill();
                throw error;
            },
        );
        servers.push(opencode.kill);
        return { talk, end: opencode.kill };
    };
    /** One `opencode run --command` of `who`, with the user file as the last start of her server left it. */
    const command = async (who: Person, ...words: string[]): Promise<string> => {
        const child = spawn("opencode", ["run", "--command", ...words], {
            cwd: project,
            env: openCodeChildEnv(who.env, { fixtureKey: true, extraEnv: childEnv(who) }),
            stdio: ["ignore", "pipe", "pipe"],
        });
        let text = "";
        for (const name of ["stdout", "stderr"] as const)
            child[name].on("data", (chunk) => (text += String(chunk)));
        const exited = new Promise<boolean>((done) => {
            child.once("exit", () => done(true));
            child.once("error", () => done(false));
        });
        const ended = await Promise.race([exited, Bun.sleep(90_000).then(() => false)]);
        const status = child.exitCode;
        await stopChild(child);
        await Bun.sleep(100);
        return `$ opencode run --command ${words.join(" ")}\n(ended by itself: ${ended}, status ${status})\n${Bun.stripANSI(text)}`;
    };
    /** Types each line in a new session and waits until each has been read for memory. */
    const type = async (
        open: Open,
        who: Person,
        named: boolean,
        lines: readonly string[],
    ): Promise<void> => {
        const sessionId = await open.talk.open();
        for (const line of lines) await open.talk.prompt(line);
        const identity = {
            ...open.talk.identity(sessionId),
            ...(named ? { principal: who.name } : {}),
        };
        // Each line stored, as a route of this person reads the store. The queue can still hold a message of an earlier
        // session, such as one with a tool's call in it, so the queue is written down and not waited for.
        let queue = "";
        await waitFor(
            "each line read for memory",
            async () => {
                queue = JSON.stringify(
                    await host.contextRequest(identity, {
                        method: "memory.capture.status",
                        session_id: sessionId,
                    }),
                );
                const rows = await storedRows(host, identity).catch(() => []);
                return (
                    lines.every((line) => rows.some(({ summary }) => summary.includes(line))) ||
                    undefined
                );
            },
            180_000,
            () => `the queue: ${queue}\n${open.talk.diagnostics()}`,
        );
        out(`the queue of ${who.name}${named ? "" : " (name out)"} behind the lines: ${queue}\n`);
        await Bun.sleep(1_000);
    };
    const offers = (): void =>
        verbatim(
            "what each extraction was offered of stored memory",
            offered.splice(0).join("\n") || "(no extraction)",
        );

    /** What a new session of `who`, under her name, is given, and what her commands print. */
    const readAs = async (who: Person, tag: string): Promise<void> => {
        section(`${tag}: read as ${who.name}`);
        const open = await serve(who, true);
        try {
            await open.talk.open();
            const question = `What is left to do here? (${tag} ${who.name})`;
            await open.talk.prompt(question);
            const [request] = requestsFor(open.talk.peer, question);
            const block = request ? memoryBlock(request) : "";
            verbatim(
                `the <project-memory> block of the first request [${marksIn(block)}]`,
                block || "(no block)",
            );
        } finally {
            await open.end();
        }
        verbatim("eidnara-status", await command(who, "eidnara-status"));
        const list = await command(who, "eidnara-memory-mark", "--", "list");
        verbatim(`eidnara-memory-mark list [${marksIn(list)}]`, list);
        for (const [, id] of list.matchAll(/^- (\S+)$/gm))
            verbatim(
                `eidnara-memory-mark show ${id}`,
                await command(who, "eidnara-memory-mark", "--", "show", id as string),
            );
        const tools = await byTools(dataDir, project, [1, 2], who.name);
        verbatim(
            `tool mode, "versions":[1,2], "principal":"${who.name}" [${marksIn(tools)}]`,
            tools,
        );
    };
    const readAll = async (tag: string): Promise<void> => {
        await readAs(aun, tag);
        await readAs(bex, tag);
    };

    try {
        section("act 0: aun, under her name, types R1 and R4");
        let open = await serve(aun, true);
        await type(open, aun, true, [R1.typed, R4.typed]);
        await open.end();
        offers();
        await readAll("t0");

        section(
            "act 1 (the README's first way): aun takes her name out, restarts the server, types R1 again, and R2",
        );
        open = await serve(aun, false);
        await type(open, aun, false, [R1.typed, R2.typed]);
        await open.end();
        verbatim("eidnara-status, the name out", await command(aun, "eidnara-status"));
        verbatim(
            "eidnara-memory-mark list, the name out",
            await command(aun, "eidnara-memory-mark", "--", "list"),
        );
        offers();
        await readAll("t1");

        section(
            "act 2 (the README's second way): aun, under her name, has the agent write R5 with eidnara_memory",
        );
        open = await serve(aun, true);
        await open.talk.open();
        await open.talk.prompt(REMEMBER);
        verbatim(
            "the tool's result, as the model is given it",
            toolResults.get(REMEMBER) ?? "(no tool result)",
        );
        await open.end();
        open = await serve(bex, true);
        await open.talk.open();
        await open.talk.prompt(LOOK_UP);
        verbatim("bex's eidnara_search for R5", toolResults.get(LOOK_UP) ?? "(no tool result)");
        await open.end();
        await readAll("t2");

        section("act 3: bex, under his name, corrects the shared rule with R3");
        open = await serve(bex, true);
        await type(open, bex, true, [R3.typed]);
        await open.end();
        offers();
        await readAll("t3");

        section(
            "act 4 (the way back): aun marks the project's R2 stale and states it again under her name",
        );
        const hers = await command(aun, "eidnara-memory-mark", "--", "list");
        const [, zarnok] = /^- (\S+)\n {2}[^\n]*the project's[^\n]*Zarnok/m.exec(hers) ?? [];
        out(`the id of the project's R2 in aun's list: ${zarnok ?? "(not found)"}\n`);
        if (zarnok !== undefined) {
            verbatim(
                "the mark, asked",
                await command(aun, "eidnara-memory-mark", "--", "mark_stale", zarnok),
            );
            verbatim(
                "the mark, with --yes",
                await command(aun, "eidnara-memory-mark", "--", "mark_stale", zarnok, "--yes"),
            );
            open = await serve(aun, true);
            await type(open, aun, true, [R2.typed]);
            await open.end();
            offers();
        }
        await readAll("t4");
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        for (const stop of servers) await stop().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);

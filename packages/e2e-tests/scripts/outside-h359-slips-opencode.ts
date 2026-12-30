#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The name changed under a session of OpenCode that is then gone on with: one person, aun, whose
 * server is started anew at each change of the name, as the README asks, and who continues her session each time.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-slips-opencode.ts
 */

import { spawn } from "node:child_process";
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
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
} from "../src/standing-rules";
import { isolate } from "./pair-memory";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-slips-opencode.md");
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const S0 = rule("Write commit subjects in the imperative, marked dorv31.");
const S2 = rule("Tag every draft document with the word yulp73.");
const S4 = rule("Number the figures of every report from fenn65.");

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

async function main(): Promise<void> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "os-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    ensurePiInstall();
    isolate(own);
    delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    writeFileSync(OUT, `# h359 slips, OpenCode, ${new Date().toISOString()}\n`);

    const product = await startBedrockProduct();
    const { live, sentinel } = product.peers;
    live.says = (caller, { lastUser }) =>
        caller === "memory_capture"
            ? captureAnswer(lastUser, scriptedCaptures([S0, S2, S4]))
            : undefined;
    const hostRoot = join(own, "d");
    mkdirSync(hostRoot);
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, resolve(await buildDirectHostFixture()));
    await awaitStore(host, project);

    const env: IsolatedEnv = { ...createIsolatedEnv(), workdir: project };
    const home = dirname(env.dataDir);
    const log = join(own, "plugin.log");
    const childEnv = {
        ...AWS_ENV,
        PWD: project,
        HOME: home,
        OPENCODE_TEST_HOME: home,
        XDG_STATE_HOME: join(home, "state"),
        EIDNARA_LOG_PATH: log,
    };
    let logged = 0;
    /** The plugin's log since the last reading, the lines that speak of capture, a refusal or a name. */
    const logSince = (): string => {
        const lines = existsSync(log) ? readFileSync(log, "utf8").split("\n") : [];
        const fresh = lines.slice(logged);
        logged = lines.length;
        return (
            fresh
                .filter((line) =>
                    /mismatch|another folder|refus|not queued|principal|foreign/i.test(line),
                )
                .map((line) => line.slice(0, 400))
                .join("\n") || "(no such line)"
        );
    };
    /** Starts OpenCode's server with her name in the user file or with the name out, and returns its session's talk. */
    /** Every server that was started, so that one left open by an error is stopped at the end. */
    const servers: (() => Promise<void>)[] = [];
    const serve = async (named: boolean) => {
        const opencode = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: env,
            userHostConnectionFile: host.connectionFile,
            bedrock: {
                baseURL: live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: sentinel.http1Url,
            },
            eidnaraConfig: {
                ...(named ? { principal: "aun" } : {}),
                history_summarizer: { model: MODEL_REF },
                memory: { auto_capture: true, auto_search: { enabled: false } },
            },
            extraEnv: childEnv,
        });
        const talk = await opencodeTalk(product.peers, opencode.env, host, opencode).catch(
            async (error) => {
                await opencode.kill();
                throw error;
            },
        );
        const { createOpencodeClient } = await import("@opencode-ai/sdk");
        const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as {
            session: { prompt(args: unknown): Promise<{ error?: unknown }> };
        };
        /** Types `text` in the session `id`, which can be one of an earlier server. */
        const say = async (id: string, text: string): Promise<string> => {
            const { error } = await client.session.prompt({
                path: { id },
                signal: AbortSignal.timeout(180_000),
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                },
            });
            const [request] = requestsFor(live, text).slice(-1);
            return `${error ? `prompt failed: ${JSON.stringify(error).slice(0, 600)}\n` : ""}block of its request: ${request ? memoryBlock(request) || "(no block)" : "(no request)"}`;
        };
        servers.push(opencode.kill);
        return { talk, say, end: opencode.kill };
    };
    /** One `opencode run` in the project, with the user file as the last start of the server left it. */
    const run = async (...words: string[]): Promise<string> => {
        const child = spawn("opencode", ["run", ...words], {
            cwd: project,
            env: openCodeChildEnv(env, { fixtureKey: true, extraEnv: childEnv }),
            stdio: ["ignore", "pipe", "pipe"],
        });
        let text = "";
        for (const name of ["stdout", "stderr"] as const)
            child[name].on("data", (chunk) => {
                text += String(chunk);
            });
        const exited = new Promise<boolean>((done) => {
            child.once("exit", () => done(true));
            child.once("error", () => done(false));
        });
        const ended = await Promise.race([exited, Bun.sleep(90_000).then(() => false)]);
        const status = child.exitCode;
        await stopChild(child);
        await Bun.sleep(100);
        return `$ opencode run ${words.join(" ")}\n(ended by itself: ${ended}, status ${status})\n${Bun.stripANSI(text).slice(0, 6_000)}`;
    };
    /** The queue of the session as each name reads it, and the rows that a route of each name reads. */
    const state = async (id: string): Promise<string> => {
        await Bun.sleep(6_000);
        const lines: string[] = [];
        for (const principal of ["aun", undefined]) {
            const identity = {
                project_root: project,
                harness: "opencode",
                session: id,
                ...(principal ? { principal } : {}),
            };
            const queue = await host
                .contextRequest(identity, { method: "memory.capture.status", session_id: id })
                .catch((error) => ({ error: String(error).slice(0, 200) }));
            const rows = await storedRows(host, {
                ...identity,
                session: `probe-${principal ?? "none"}`,
            }).catch((error) => [
                { id: "", summary: `(refused: ${String(error).slice(0, 120)})`, visibility: "" },
            ]);
            lines.push(
                `as ${principal ?? "no name"}: queue of the session ${JSON.stringify(queue)}; rows: ${rows.map(({ summary }) => summary).join(" | ") || "(nothing)"}`,
            );
        }
        return lines.join("\n");
    };

    try {
        section("1: aun, under her name, opens a session and types S0");
        let open = await serve(true);
        const id = await open.talk.open();
        verbatim("typed S0", await open.say(id, S0.typed));
        verbatim("state", await state(id));
        await open.end();
        verbatim("the plugin's log", logSince());

        section("2: the name out, the server started anew, the same session gone on with: S2");
        open = await serve(false);
        verbatim("typed S2 in the session", await open.say(id, S2.typed));
        verbatim("state", await state(id));
        await open.end();
        verbatim("the plugin's log", logSince());
        verbatim(
            "eidnara-status of that session",
            await run("--command", "eidnara-status", "-s", id),
        );
        verbatim("the plugin's log", logSince());

        section(
            "3: the same, by `opencode run -s`: S4 typed into the session from a script, the name still out",
        );
        verbatim("opencode run", await run("-s", id, S4.typed));
        verbatim("state", await state(id));
        verbatim("the plugin's log", logSince());

        section("4: the name back, the server started anew, the same session gone on with");
        open = await serve(true);
        verbatim(
            "a question in the session",
            await open.say(id, "What is left to do here? (4, name back)"),
        );
        verbatim("state", await state(id));
        await open.end();
        verbatim("the plugin's log", logSince());
        verbatim(
            "eidnara-status of that session",
            await run("--command", "eidnara-status", "-s", id),
        );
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
